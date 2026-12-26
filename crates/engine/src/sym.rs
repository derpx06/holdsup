//! Runs a VIR function once, for every input at the same time.
//!
//! Every point in the program has a *path*: the condition under which execution gets there. Branches run one after the
//! other and their variables are merged. Leaving a block early (`return`, `break`, `continue`) sets the variables aside
//! with their path, and they are merged where control comes together again.

use num_bigint::BigInt;
use smt::{F64Range, Pool, Range, T};
use vir::{Domain, Expr, ExprKind, FailKind, Function, Module, Op, Stmt, StmtKind, Type};
use std::collections::HashMap;
use vir_interp::{HiddenChoice, Turn, Value, Way, hidden_choice, place};

/// A value whose scalars are terms.
#[derive(Clone, Debug)]
pub enum V {
    S(T),
    Unit,
    Record(Vec<V>),
    /// Elements at or past `len` are junk.
    Array { len: T, elems: Vec<V> },
    /// The value is junk when absent.
    Option(T, Box<V>),
    /// The variant's index, then a value for every variant. All but one are junk.
    Union(T, Vec<V>),
}

pub struct Failure {
    pub when: T,
    pub kind: FailKind,
    pub msg: String,
    pub file: String,
    pub line: u32,
}

/// An execution that the model can't follow.
#[derive(Clone)]
pub struct Gap {
    pub when: T,
    pub why: String,
    pub file: String,
    pub line: u32,
}

pub struct Sym<'a> {
    pub m: &'a Module,
    pub pool: Pool,
    pub path: T,
    pub failures: Vec<Failure>,
    /// Conditions under which a loop or an array outgrew the model.
    pub limits: Vec<T>,
    /// How long the lists can get that something is added to, and the texts.
    pub longest: std::collections::BTreeSet<(bool, usize)>,
    pub gaps: Vec<Gap>,
    unroll: usize,
    /// How many more rounds there may be of loops that are certain to go on, as over the 24 hours of a day. They need no choice, so they are cheap.
    certain: usize,
    file: String,
    line: u32,
    /// The conditions for going one way at each place where the program can go two ways.
    pub turns: HashMap<Turn, Vec<T>>,
    /// Also note choices inside of expressions, not only where the program branches.
    pub closely: bool,
    /// The expression or statement that is being looked at, for the places of failures.
    at: usize,
    /// Set when the formula got too large to be worth finishing.
    pub too_big: bool,
}

type Env = Vec<V>;

struct Loop {
    breaks: Vec<(T, Env)>,
    continues: Vec<(T, Env)>,
}

struct Frame<'f> {
    func: &'f Function,
    env: Env,
    loops: Vec<Loop>,
    returns: Vec<(T, V)>,
}

const MAX_TERMS: usize = 400_000;

impl<'a> Sym<'a> {
    pub fn new(m: &'a Module, unroll: usize) -> Self {
        let mut pool = Pool::new();
        let path = pool.bool(true);
        Self { m, pool, path, failures: vec![], limits: vec![], longest: std::collections::BTreeSet::new(), gaps: vec![], turns: HashMap::new(), closely: false, at: 0, unroll, certain: 1000, file: String::new(), line: 0, too_big: false }
    }

    /// Runs `f` from the current path. Afterwards the path is the condition for `f` to have returned.
    pub fn call(&mut self, f: usize, args: Vec<V>) -> V {
        let func = &self.m.functions[f];
        let mut env = args;
        for (_, ty) in &func.slots[env.len()..] {
            let junk = self.junk(ty);
            env.push(junk);
        }
        let outer = (std::mem::replace(&mut self.file, func.file.clone()), std::mem::replace(&mut self.line, func.line));
        let mut fr = Frame { func, env, loops: vec![], returns: vec![] };
        self.block(&mut fr, &func.body);
        fr.returns.push((self.path, if func.result == Type::Unit { V::Unit } else { self.junk(&func.result) }));
        (self.file, self.line) = outer;
        let (path, v) = self.gather(fr.returns);
        self.path = path;
        v
    }

    fn dead(&self) -> bool {
        self.pool.as_bool(self.path) == Some(false)
    }
    fn stop(&mut self) {
        self.path = self.pool.bool(false);
    }

    fn fail_if(&mut self, bad: T, kind: FailKind, msg: &str) {
        let when = self.pool.and(&[self.path, bad]);
        if self.pool.as_bool(when) != Some(false) {
            if self.closely {
                self.turns.entry((self.at, Way::Fails)).or_default().push(when);
            }
            self.failures.push(Failure { when, kind, msg: msg.to_owned(), file: self.file.clone(), line: self.line });
        }
        let ok = self.pool.not(bad);
        self.path = self.pool.and(&[self.path, ok]);
    }

    fn gap(&mut self, why: &str) {
        self.gaps.push(Gap { when: self.path, why: why.to_owned(), file: self.file.clone(), line: self.line });
        self.stop();
    }

    fn block(&mut self, fr: &mut Frame, body: &[Stmt]) {
        for s in body {
            if self.dead() {
                return;
            }
            if self.pool.len() > MAX_TERMS {
                self.too_big = true;
                self.stop();
                return;
            }
            self.line = s.line;
            self.stmt(fr, s);
        }
    }

    fn stmt(&mut self, fr: &mut Frame, s: &Stmt) {
        match &s.kind {
            StmtKind::Set(x, e) => fr.env[*x] = self.eval(e, &mut fr.env),
            StmtKind::SetIndex(x, i, e) => {
                let i = self.scalar(i, &mut fr.env);
                let v = self.eval(e, &mut fr.env);
                let V::Array { len, elems } = fr.env[*x].clone() else { unreachable!("type-checked") };
                self.at = place(s);
                self.in_bounds(i, len);
                let elems = elems
                    .into_iter()
                    .enumerate()
                    .map(|(k, old)| {
                        let here = self.is_int(i, k);
                        self.merge(here, &v, &old)
                    })
                    .collect();
                fr.env[*x] = V::Array { len, elems };
            }
            StmtKind::Push(x, e) => {
                let v = self.eval(e, &mut fr.env);
                let Type::Array { elem, max } = &fr.func.slots[*x].1 else { unreachable!("type-checked") };
                // No other list of a frontend has this type.
                let (text, max) = (**elem == Type::Int && *max == 128, *max);
                let V::Array { len, mut elems } = fr.env[*x].clone() else { unreachable!("type-checked") };
                let cap = self.pool.int(max);
                let room = self.pool.op(Op::IntLt, &[len, cap], &Type::Bool);
                let full = self.pool.not(room);
                let over = self.pool.and(&[self.path, full]);
                self.limits.push(over);
                if self.pool.as_bool(over) != Some(false) {
                    self.longest.insert((text, max));
                }
                self.path = self.pool.and(&[self.path, room]);
                let Range::Int(_, Some(hi)) = self.pool.range(len).clone() else { unreachable!("lengths are bounded") };
                // One past the longest it can be now.
                let need = usize::try_from(hi).unwrap_or(max).saturating_add(1).min(max);
                while elems.len() < need {
                    elems.push(self.junk_like(&v));
                }
                for (k, slot) in elems.iter_mut().enumerate() {
                    let here = self.is_int(len, k);
                    *slot = self.merge(here, &v, slot);
                }
                let one = self.pool.int(1);
                let grown = self.pool.op(Op::IntAdd, &[len, one], &Type::Int);
                // Only reached with room to spare, so the length never passes the maximum.
                let len = self.clamp_len(grown, max);
                fr.env[*x] = V::Array { len, elems };
            }
            StmtKind::SetField(x, i, e) => {
                let v = self.eval(e, &mut fr.env);
                let V::Record(fs) = &mut fr.env[*x] else { unreachable!("type-checked") };
                fs[*i] = v;
            }
            StmtKind::If(c, a, b) => {
                let (c, nc) = self.turn(c, &mut fr.env);
                let start = self.path;
                let (then, other) = (self.pool.and(&[start, c]), self.pool.and(&[start, nc]));
                let before = fr.env.clone();
                self.path = then;
                self.block(fr, a);
                let (p1, env1) = (self.path, std::mem::replace(&mut fr.env, before));
                self.path = other;
                self.block(fr, b);
                let p2 = self.path;
                if self.dead() {
                    fr.env = env1;
                } else if self.pool.as_bool(p1) != Some(false) {
                    fr.env = self.merge_env(c, &env1, &fr.env.clone());
                }
                // Neither side left early, so the branch is over and its condition no longer matters.
                self.path = if (p1, p2) == (then, other) { start } else { self.pool.or(&[p1, p2]) };
            }
            StmtKind::While { cond, body, step } => self.run_loop(fr, s.line, cond, body, step),
            StmtKind::Break | StmtKind::Continue => {
                let at = (self.path, fr.env.clone());
                let l = fr.loops.last_mut().expect("checked by the parser");
                if matches!(s.kind, StmtKind::Break) { l.breaks.push(at) } else { l.continues.push(at) }
                self.stop();
            }
            StmtKind::Return(e) => {
                let v = self.eval(e, &mut fr.env);
                fr.returns.push((self.path, v));
                self.stop();
            }
            StmtKind::Assert(e, msg) => {
                let ok = self.scalar(e, &mut fr.env);
                let bad = self.pool.not(ok);
                self.at = place(s);
                self.fail_if(bad, FailKind::Assert, msg);
            }
            StmtKind::Fail(k, msg) => {
                let always = self.pool.bool(true);
                self.at = place(s);
                self.fail_if(always, *k, msg);
            }
            StmtKind::Gap(why) => self.gap(why),
            StmtKind::Eval(e) => {
                self.eval(e, &mut fr.env);
            }
        }
    }

    /// The value of the condition `e`, and the opposite. Going either way is noted.
    fn turn(&mut self, e: &Expr, env: &mut Env) -> (T, T) {
        let c = self.scalar(e, env);
        (c, self.note(place(e), c))
    }

    /// Notes that the program can go either way at this place. Returns the opposite of `c`.
    fn note(&mut self, at: usize, c: T) -> T {
        let nc = self.pool.not(c);
        for (way, t) in [(Way::Yes, c), (Way::No, nc)] {
            let when = self.pool.and(&[self.path, t]);
            if self.pool.as_bool(when) != Some(false) {
                self.turns.entry((at, way)).or_default().push(when);
            }
        }
        nc
    }

    fn run_loop(&mut self, fr: &mut Frame, line: u32, cond: &Expr, body: &[Stmt], step: &[Stmt]) {
        let mut exits: Vec<(T, Env)> = Vec::new();
        for turn in 0.. {
            self.line = line;
            let (c, nc) = self.turn(cond, &mut fr.env);
            let out = self.pool.and(&[self.path, nc]);
            exits.push((out, fr.env.clone()));
            self.path = self.pool.and(&[self.path, c]);
            if self.dead() {
                break;
            }
            // `while true` is certain to go on as well, but nothing in it says for how long.
            let counted = self.pool.as_bool(c) == Some(true) && !matches!(cond.kind, ExprKind::Bool(_));
            let more = turn >= self.unroll && counted && self.certain > 0;
            self.certain -= usize::from(more);
            if turn >= self.unroll && !more || self.too_big {
                self.limits.push(self.path);
                self.stop();
                break;
            }
            fr.loops.push(Loop { breaks: vec![], continues: vec![] });
            self.block(fr, body);
            let l = fr.loops.pop().expect("just pushed");
            exits.extend(l.breaks);
            let mut ends = l.continues;
            ends.push((self.path, std::mem::take(&mut fr.env)));
            (self.path, fr.env) = self.gather_env(ends);
            self.block(fr, step);
        }
        (self.path, fr.env) = self.gather_env(exits);
    }

    /// Merges alternatives whose conditions exclude each other.
    fn gather_env(&mut self, alts: Vec<(T, Env)>) -> (T, Env) {
        let path = self.pool.or(&alts.iter().map(|a| a.0).collect::<Vec<_>>());
        let mut out: Option<Env> = None;
        let mut fallback = Vec::new();
        for (p, env) in alts.into_iter().rev() {
            if self.pool.as_bool(p) == Some(false) {
                fallback = env;
                continue;
            }
            out = Some(match out {
                None => env,
                Some(acc) => self.merge_env(p, &env, &acc),
            });
        }
        (path, out.unwrap_or(fallback))
    }
    fn gather(&mut self, alts: Vec<(T, V)>) -> (T, V) {
        let (path, mut env) = self.gather_env(alts.into_iter().map(|(p, v)| (p, vec![v])).collect());
        (path, env.pop().expect("one value"))
    }

    fn merge_env(&mut self, c: T, a: &[V], b: &[V]) -> Env {
        a.iter().zip(b).map(|(x, y)| self.merge(c, x, y)).collect()
    }

    /// `a` if `c`, otherwise `b`.
    fn merge(&mut self, c: T, a: &V, b: &V) -> V {
        let zip = |s: &mut Self, xs: &[V], ys: &[V]| xs.iter().zip(ys).map(|(x, y)| s.merge(c, x, y)).collect::<Vec<_>>();
        match (a, b) {
            (V::S(x), V::S(y)) => V::S(self.pool.ite(c, *x, *y)),
            (V::Unit, V::Unit) => V::Unit,
            (V::Record(xs), V::Record(ys)) => V::Record(zip(self, xs, ys)),
            (V::Array { len: l1, elems: xs }, V::Array { len: l2, elems: ys }) => {
                let len = self.pool.ite(c, *l1, *l2);
                let mut elems = zip(self, xs, ys);
                // Past the end of the shorter one, only the longer one's elements can be read.
                elems.extend_from_slice(&if xs.len() > ys.len() { xs } else { ys }[elems.len()..]);
                V::Array { len, elems }
            }
            (V::Option(p, x), V::Option(q, y)) => V::Option(self.pool.ite(c, *p, *q), Box::new(self.merge(c, x, y))),
            (V::Union(i, xs), V::Union(j, ys)) => V::Union(self.pool.ite(c, *i, *j), zip(self, xs, ys)),
            _ => unreachable!("type-checked"),
        }
    }

    /// Any value of the type. It is never observed.
    fn junk(&mut self, ty: &Type) -> V {
        match ty {
            Type::Bool => V::S(self.pool.bool(false)),
            Type::Int => V::S(self.pool.int(0)),
            Type::F64 => V::S(self.pool.f64(0.0)),
            Type::Bv { bits, signed } => V::S(self.pool.bv(0, *bits, *signed)),
            Type::Unit => V::Unit,
            Type::Record(fs) => V::Record(fs.iter().map(|f| self.junk(&f.1)).collect()),
            Type::Array { .. } => V::Array { len: self.pool.int(0), elems: vec![] },
            Type::Option(t) => V::Option(self.pool.bool(false), Box::new(self.junk(t))),
            Type::Union(vs) => V::Union(self.pool.int(0), vs.iter().map(|v| self.junk(&v.1)).collect()),
        }
    }
    fn junk_like(&mut self, v: &V) -> V {
        match v {
            V::S(t) => {
                let ty = self.pool.ty(*t).clone();
                self.junk(&ty)
            }
            V::Unit => V::Unit,
            V::Record(xs) => V::Record(xs.iter().map(|x| self.junk_like(x)).collect()),
            V::Array { .. } => V::Array { len: self.pool.int(0), elems: vec![] },
            V::Option(_, x) => V::Option(self.pool.bool(false), Box::new(self.junk_like(x))),
            V::Union(_, xs) => V::Union(self.pool.int(0), xs.iter().map(|x| self.junk_like(x)).collect()),
        }
    }

    fn is_int(&mut self, i: T, k: usize) -> T {
        let k = self.pool.int(k);
        self.pool.same(i, k)
    }
    /// Lets the ranges know that a length stays within its maximum.
    fn clamp_len(&mut self, len: T, max: usize) -> T {
        match self.pool.range(len) {
            Range::Int(_, Some(hi)) if *hi <= BigInt::from(max) => len,
            _ => {
                // Spelled out per length, so that the ranges of the choices bound the whole.
                let mut out = self.pool.int(max);
                for k in (0..max).rev() {
                    let here = self.is_int(len, k);
                    let k = self.pool.int(k);
                    out = self.pool.ite(here, k, out);
                }
                out
            }
        }
    }
    fn in_bounds(&mut self, i: T, len: T) {
        let zero = self.pool.int(0);
        let (low, high) = (self.pool.op(Op::IntLe, &[zero, i], &Type::Bool), self.pool.op(Op::IntLt, &[i, len], &Type::Bool));
        let ok = self.pool.and(&[low, high]);
        let bad = self.pool.not(ok);
        self.fail_if(bad, FailKind::Index, "index out of range");
    }

    fn scalar(&mut self, e: &Expr, env: &mut Env) -> T {
        match self.eval(e, env) {
            V::S(t) => t,
            _ => unreachable!("type-checked"),
        }
    }

    fn eval(&mut self, e: &Expr, env: &mut Env) -> V {
        match &e.kind {
            ExprKind::Bool(b) => V::S(self.pool.bool(*b)),
            ExprKind::Int(i) => V::S(self.pool.int(i.clone())),
            ExprKind::F64(b) => V::S(self.pool.f64(f64::from_bits(*b))),
            ExprKind::Bv(b) => {
                let Type::Bv { bits, signed } = e.ty else { unreachable!() };
                V::S(self.pool.bv(*b, bits, signed))
            }
            ExprKind::Unit => V::Unit,
            ExprKind::Var(x) => env[*x].clone(),
            ExprKind::Op(op, args) => {
                let ts: Vec<T> = args.iter().map(|a| self.scalar(a, env)).collect();
                self.at = place(e);
                self.guard(*op, &ts);
                let v = self.pool.op(*op, &ts, &e.ty);
                if self.closely {
                    let choice = match hidden_choice(*op) {
                        Some(HiddenChoice::Less) => Some(self.pool.op(Op::F64Lt, &ts, &Type::Bool)),
                        Some(HiddenChoice::Negative) => {
                            let zero = self.pool.f64(0.0);
                            Some(self.pool.op(Op::F64Lt, &[ts[0], zero], &Type::Bool))
                        }
                        None => (e.ty == Type::Bool).then_some(v),
                    };
                    if let Some(c) = choice {
                        self.note(place(e), c);
                    }
                }
                V::S(v)
            }
            ExprKind::And(a, b) | ExprKind::Or(a, b) => {
                let is_and = matches!(e.kind, ExprKind::And(..));
                let (a, na) = self.turn(a, env);
                let (go, skip) = if is_and { (a, na) } else { (na, a) };
                let b = self.lazily(go, skip, |s| s.scalar(b, env));
                V::S(if is_and { self.pool.and(&[a, b]) } else { self.pool.or(&[a, b]) })
            }
            ExprKind::Cond(c, a, b) => {
                let (c, nc) = self.turn(c, env);
                let start = self.path;
                let (then, other) = (self.pool.and(&[start, c]), self.pool.and(&[start, nc]));
                self.path = then;
                let x = self.eval(a, env);
                let p1 = std::mem::replace(&mut self.path, other);
                let y = self.eval(b, env);
                self.path = if (p1, self.path) == (then, other) { start } else { self.pool.or(&[p1, self.path]) };
                self.merge(c, &x, &y)
            }
            ExprKind::Call(f, args) => {
                let vals: Vec<V> = args.iter().map(|a| self.eval(a, env)).collect();
                self.call(*f, vals)
            }
            ExprKind::Record(xs) => V::Record(xs.iter().map(|x| self.eval(x, env)).collect()),
            ExprKind::Field(i, of) => {
                let V::Record(mut fs) = self.eval(of, env) else { unreachable!("type-checked") };
                fs.swap_remove(*i)
            }
            ExprKind::Array(xs) => {
                let elems: Vec<V> = xs.iter().map(|x| self.eval(x, env)).collect();
                V::Array { len: self.pool.int(elems.len()), elems }
            }
            ExprKind::Index(of, i) => {
                let V::Array { len, elems } = self.eval(of, env) else { unreachable!("type-checked") };
                let i = self.scalar(i, env);
                self.at = place(e);
                self.in_bounds(i, len);
                let mut out: Option<V> = None;
                for (k, v) in elems.iter().enumerate().rev() {
                    out = Some(match out {
                        None => v.clone(),
                        Some(acc) => {
                            let here = self.is_int(i, k);
                            self.merge(here, v, &acc)
                        }
                    });
                }
                out.unwrap_or_else(|| self.junk(&e.ty))
            }
            ExprKind::Len(of) => {
                let V::Array { len, .. } = self.eval(of, env) else { unreachable!("type-checked") };
                V::S(len)
            }
            ExprKind::None => self.junk(&e.ty),
            ExprKind::Some(x) => {
                let v = self.eval(x, env);
                V::Option(self.pool.bool(true), Box::new(v))
            }
            ExprKind::IsSome(x) => {
                let V::Option(p, _) = self.eval(x, env) else { unreachable!("type-checked") };
                V::S(p)
            }
            ExprKind::Unwrap(x) => {
                let V::Option(p, v) = self.eval(x, env) else { unreachable!("type-checked") };
                let bad = self.pool.not(p);
                self.at = place(e);
                self.fail_if(bad, FailKind::Absent, "value is absent");
                *v
            }
            ExprKind::Variant(i, x) => {
                let v = self.eval(x, env);
                let Type::Union(vs) = &e.ty else { unreachable!() };
                let mut vals: Vec<V> = vs.iter().map(|t| self.junk(&t.1)).collect();
                vals[*i] = v;
                V::Union(self.pool.int(*i), vals)
            }
            ExprKind::Is(i, x) => {
                let V::Union(tag, _) = self.eval(x, env) else { unreachable!("type-checked") };
                V::S(self.is_int(tag, *i))
            }
            ExprKind::As(i, x) => {
                let V::Union(tag, mut vals) = self.eval(x, env) else { unreachable!("type-checked") };
                let ok = self.is_int(tag, *i);
                let bad = self.pool.not(ok);
                self.at = place(e);
                self.fail_if(bad, FailKind::Variant, "wrong variant");
                vals.swap_remove(*i)
            }
            ExprKind::Let(x, e, body) => {
                env[*x] = self.eval(e, env);
                self.eval(body, env)
            }
            ExprKind::Gap(why) => {
                if !self.dead() {
                    self.gap(why);
                }
                self.junk(&e.ty)
            }
        }
    }

    /// Evaluates something that only runs when `go` holds. `skip` is the opposite.
    fn lazily<X>(&mut self, go: T, skip: T, f: impl FnOnce(&mut Self) -> X) -> X {
        let start = self.path;
        let taken = self.pool.and(&[start, go]);
        self.path = taken;
        let x = f(self);
        self.path = if self.path == taken {
            start
        } else {
            let skipped = self.pool.and(&[start, skip]);
            self.pool.or(&[self.path, skipped])
        };
        x
    }

    /// Records the inputs for which an operator fails.
    fn guard(&mut self, op: Op, xs: &[T]) {
        use Op::*;
        match op {
            IntFloorDiv | IntFloorMod | IntTruncDiv | IntTruncMod | BvDiv | BvRem => {
                let zero = match self.pool.ty(xs[1]).clone() {
                    Type::Bv { bits, signed } => self.pool.bv(0, bits, signed),
                    _ => self.pool.int(0),
                };
                let bad = self.pool.same(xs[1], zero);
                self.fail_if(bad, FailKind::DivideByZero, "division by zero");
            }
            F64ToInt => {
                let ok = self.pool.op(F64IsWhole, xs, &Type::Bool);
                let bad = self.pool.not(ok);
                self.fail_if(bad, FailKind::NotWhole, "not a whole number");
            }
            IntToF64 => {
                // 2^1024 - 2^970 is halfway between the largest double and the next step, and ties go up.
                let limit: BigInt = (BigInt::from(1) << 1024) - (BigInt::from(1) << 970);
                let (hi, lo) = (self.pool.int(limit.clone()), self.pool.int(-limit));
                let (a, b) = (self.pool.op(IntLe, &[hi, xs[0]], &Type::Bool), self.pool.op(IntLe, &[xs[0], lo], &Type::Bool));
                let bad = self.pool.or(&[a, b]);
                self.fail_if(bad, FailKind::Overflow, "integer too large to convert to float");
            }
            _ => {}
        }
    }

    /// An unknown value from an input range. Its scalars are named after `name`, and each of them has another name.
    pub fn input(&mut self, name: &str, d: &Domain) -> V {
        let int = |lo: &BigInt, hi: &BigInt| Range::Int(Some(lo.clone()), Some(hi.clone()));
        match d {
            Domain::F64Whole(lo, hi) => {
                let f = |i: &BigInt| vir_interp::big_to_f64(i).expect("within 2^53");
                let r = F64Range { lo: f(lo), hi: f(hi), nan: false, whole: true, neg_zero: false };
                V::S(self.pool.sym(name, Type::F64, Range::F64(r)))
            }
            Domain::F64Range(lo, hi) => {
                let neg_zero = *lo <= 0.0 && *hi >= 0.0;
                let r = F64Range { lo: lo + 0.0, hi: hi + 0.0, nan: false, whole: false, neg_zero };
                V::S(self.pool.sym(name, Type::F64, Range::F64(r)))
            }
            Domain::F64Any => V::S(self.pool.sym(name, Type::F64, Range::F64(F64Range::ANY))),
            Domain::IntRange(lo, hi) => V::S(self.pool.sym(name, Type::Int, Range::Int(lo.clone(), hi.clone()))),
            Domain::BvRange { lo, hi, bits, signed } => V::S(self.pool.sym(name, Type::Bv { bits: *bits, signed: *signed }, int(lo, hi))),
            Domain::BoolAny => V::S(self.pool.sym(name, Type::Bool, Range::Bool)),
            Domain::Unit => V::Unit,
            Domain::Array { elem, min, max, .. } => {
                let r = int(&(*min).into(), &(*max).into());
                let len = if min == max { self.pool.int(*min) } else { self.pool.sym(&format!("{name}.length"), Type::Int, r) };
                V::Array { len, elems: (0..*max).map(|i| self.input(&format!("{name}[{i}]"), elem)).collect() }
            }
            Domain::Record(fs) => V::Record(fs.iter().enumerate().map(|(i, (n, d))| self.input(&part(name, i, n), d)).collect()),
            Domain::Option(d, _) => {
                let p = self.pool.sym(&format!("{name}?"), Type::Bool, Range::Bool);
                V::Option(p, Box::new(self.input(&format!("{name}!"), d)))
            }
            Domain::Union(vs) => {
                let tag = self.pool.sym(&format!("{name}#"), Type::Int, int(&0.into(), &(vs.len() - 1).into()));
                V::Union(tag, vs.iter().enumerate().map(|(i, (n, d))| self.input(&part(name, i, n), d)).collect())
            }
        }
    }
}

/// The name of a field or variant. Its number keeps it apart from every other part, because `n` can be any text, also `a.b`.
fn part(name: &str, i: usize, n: &str) -> String {
    format!("{name}.{i}:{n}")
}

/// The concrete input that a solver model stands for. Parts the model doesn't mention don't matter.
pub fn concrete(name: &str, d: &Domain, model: &smt::Model) -> Value {
    let find = |n: &str| model.iter().find(|(m, _)| m == n).map(|(_, v)| v.clone());
    match d {
        Domain::Array { elem, min, .. } => {
            let len = match find(&format!("{name}.length")) {
                Some(Value::Int(i)) => usize::try_from(i).unwrap_or(*min),
                _ => *min,
            };
            Value::Array((0..len).map(|i| concrete(&format!("{name}[{i}]"), elem, model)).collect())
        }
        Domain::Record(fs) => Value::Record(fs.iter().enumerate().map(|(i, (n, d))| concrete(&part(name, i, n), d, model)).collect()),
        Domain::Option(d, _) => match find(&format!("{name}?")) {
            Some(Value::Bool(true)) => Value::Option(Some(Box::new(concrete(&format!("{name}!"), d, model)))),
            _ => Value::Option(None),
        },
        Domain::Union(vs) => {
            let i = match find(&format!("{name}#")) {
                Some(Value::Int(i)) => usize::try_from(i).unwrap_or(0).min(vs.len() - 1),
                _ => 0,
            };
            Value::Union(i, Box::new(concrete(&part(name, i, &vs[i].0), &vs[i].1, model)))
        }
        _ => find(name).unwrap_or_else(|| crate::inputs::simplest(d)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two parts with one name would be one unknown for the solver, which would then never see them differ.
    #[test]
    fn every_part_of_an_input_is_its_own_unknown() {
        let int = || Domain::IntRange(None, None);
        let d = |fs: Vec<(&str, Domain)>| Domain::Record(fs.into_iter().map(|(n, d)| (n.to_owned(), d)).collect());
        let list = |min| Domain::Array { elem: Box::new(int()), min, max: 2, text: None };
        let maybe = |d| Domain::Option(Box::new(d), None);
        let all = d(vec![
            ("a", d(vec![("b", int()), ("0:b", int())])),
            ("a.b", int()),
            ("a.0:b", int()),
            ("xs", list(0)),
            ("xs[0]", int()),
            ("xs.length", int()),
            ("m", maybe(maybe(Domain::BoolAny))),
            ("m?", Domain::BoolAny),
            ("u", Domain::Union(vec![("x".into(), int()), ("x.y".into(), int())])),
            ("u#", int()),
            ("a|b\\", int()),
        ]);
        fn count(v: &V, seen: &mut Vec<T>) {
            match v {
                V::S(t) => seen.push(*t),
                V::Unit => {}
                V::Array { len, elems } => {
                    seen.push(*len);
                    elems.iter().for_each(|e| count(e, seen));
                }
                V::Record(fs) => fs.iter().for_each(|f| count(f, seen)),
                V::Option(p, d) => {
                    seen.push(*p);
                    count(d, seen);
                }
                V::Union(t, vs) => {
                    seen.push(*t);
                    vs.iter().for_each(|v| count(v, seen));
                }
            }
        }
        let module = vir::parse_module(&serde_json::json!({"vir": 1, "language": "", "frontend": "", "refusals": [], "functions": [], "contracts": []})).unwrap();
        let mut seen = Vec::new();
        count(&Sym::new(&module, 1).input("x", &all), &mut seen);
        let n = seen.len();
        seen.sort();
        seen.dedup();
        assert_eq!((n, seen.len()), (18, 18));
    }
}
