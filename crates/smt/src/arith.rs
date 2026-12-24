//! Integers and reals.
//!
//! A double becomes three flags (NaN, +infinity, -infinity), a flag for `-0`, and a value that is an `Int` where every
//! finite value is whole and a `Real` otherwise. Every operator is exact except rounding. A rounded result `r` of an exact
//! value `e` is a fresh number constrained by facts that hold for rounding to nearest:
//!
//! * `|r - e| <= 2^-53 |e| + 2^-1075`
//! * `e <= y` implies `r <= y`, and `e >= y` implies `r >= y`, for every double `y`
//! * `|e| >= 2^1024 - 2^970` exactly when the result is infinite
//!
//! So `unsat` is a proof, and `sat` is only a candidate.
//!
//! A fixed-width integer becomes its mathematical value, wrapped where the ranges can't rule out overflow.

use crate::range::{F64Range, Range, SAFE, bv_bounds, int_op};
use crate::{Node, Pool, Read, Script, T};
use num_bigint::BigInt;
use num_traits::{One, Signed, ToPrimitive, Zero};
use std::collections::{BTreeSet, HashMap};
use std::fmt::Write;
use vir::{Op, Type, bv_value};

#[derive(Clone)]
struct Fl {
    nan: String,
    pinf: String,
    ninf: String,
    /// Is `-0`. Only meaningful, and only true, for finite values equal to 0.
    nz: String,
    v: String,
    /// `v` is an `Int`.
    whole: bool,
}

#[derive(Clone)]
enum L {
    /// Bool, Int, or a fixed-width integer's value.
    One(String),
    Fl(Fl),
}

struct Lower<'a> {
    pool: &'a Pool,
    out: String,
    map: HashMap<T, L>,
    /// Rounded results: the term, the exact value, and when rounding took place.
    rounded: Vec<(T, String, String)>,
}

fn yes() -> String {
    "true".into()
}
fn no() -> String {
    "false".into()
}
fn not(a: &str) -> String {
    match a {
        "true" => no(),
        "false" => yes(),
        _ => format!("(not {a})"),
    }
}
fn join(xs: &[&str], word: &str, unit: &str, zero: &str) -> String {
    if xs.contains(&zero) {
        return zero.into();
    }
    let xs: Vec<&str> = xs.iter().copied().filter(|x| *x != unit).collect();
    match xs.as_slice() {
        [] => unit.into(),
        [x] => (*x).into(),
        _ => format!("({word} {})", xs.join(" ")),
    }
}
fn and(xs: &[&str]) -> String {
    join(xs, "and", "true", "false")
}
fn or(xs: &[&str]) -> String {
    join(xs, "or", "false", "true")
}
fn ite(c: &str, a: &str, b: &str) -> String {
    match c {
        "true" => a.into(),
        "false" => b.into(),
        _ if a == b => a.into(),
        _ => format!("(ite {c} {a} {b})"),
    }
}
/// `ite` for conditions.
fn choose(c: &str, a: &str, b: &str) -> String {
    match (a, b) {
        ("true", "false") => c.into(),
        ("false", "true") => not(c),
        ("false", _) => and(&[&not(c), b]),
        (_, "false") => and(&[c, a]),
        _ => ite(c, a, b),
    }
}

pub(crate) fn int_lit(i: &BigInt) -> String {
    if i.is_negative() { format!("(- {})", -i) } else { i.to_string() }
}
/// The exact value of a finite double.
fn real_lit(x: f64) -> String {
    let bits = x.abs().to_bits();
    let (exp, frac) = ((bits >> 52) as i32, bits & ((1 << 52) - 1));
    let (m, e) = if exp == 0 { (frac, -1074) } else { (frac | 1 << 52, exp - 1075) };
    let zeros = if m == 0 { 0 } else { m.trailing_zeros() as i32 };
    let (m, e) = (BigInt::from(m >> zeros), if m == 0 { 0 } else { e + zeros });
    let body = if e >= 0 { format!("{}.0", m << e) } else { format!("(/ {m}.0 {}.0)", BigInt::one() << -e) };
    if x < 0.0 { format!("(- {body})") } else { body }
}
fn whole_lit(x: f64) -> String {
    int_lit(&num_traits::FromPrimitive::from_f64(x).expect("finite"))
}
fn wrap(e: &str, bits: u32, signed: bool) -> String {
    let m: BigInt = BigInt::one() << bits;
    if signed {
        let h: BigInt = BigInt::one() << (bits - 1);
        format!("(- (mod (+ {e} {h}) {m}) {h})")
    } else {
        format!("(mod {e} {m})")
    }
}

impl Fl {
    fn finite(&self) -> String {
        and(&[&not(&self.nan), &not(&self.pinf), &not(&self.ninf)])
    }
    fn real(&self) -> String {
        if self.whole { format!("(to_real {})", self.v) } else { self.v.clone() }
    }
    fn num(&self, as_whole: bool) -> String {
        if as_whole { self.v.clone() } else { self.real() }
    }
    fn zero(&self) -> &'static str {
        if self.whole { "0" } else { "0.0" }
    }
    fn is_zero(&self) -> String {
        and(&[&self.finite(), &format!("(= {} {})", self.v, self.zero())])
    }
    /// The sign bit, for anything but NaN.
    fn neg(&self) -> String {
        or(&[&self.ninf, &self.nz, &and(&[&self.finite(), &format!("(< {} {})", self.v, self.zero())])])
    }
}

/// `None` if some term has no exact reading here.
pub fn script(pool: &Pool, assertion: T) -> Option<Script> {
    let mut lw = Lower { pool, out: String::new(), map: HashMap::new(), rounded: vec![] };
    let mut reads = Vec::new();
    let terms = pool.reachable(&[assertion]);
    for &t in &terms {
        lw.term(t, &mut reads)?;
    }
    lw.anchor(&terms);
    let L::One(goal) = &lw.map[&assertion] else { unreachable!("a condition") };
    let mut text = String::from("(set-option :pp.decimal true)\n(set-option :pp.decimal_precision 40)\n");
    text.push_str(&lw.out);
    let _ = writeln!(text, "(assert {goal})");
    Some(Script { text, reads })
}

impl Lower<'_> {
    fn name(&self, t: T, part: &str) -> String {
        format!("t{}{part}", t.0)
    }
    fn define(&mut self, t: T, part: &str, sort: &str, body: String) -> String {
        // Short bodies are cheaper to repeat than to name.
        if body.len() <= 12 || !body.starts_with('(') {
            return body;
        }
        let n = self.name(t, part);
        let _ = writeln!(self.out, "(define-fun {n} () {sort} {body})");
        n
    }
    fn assert(&mut self, body: &str) {
        if body != "true" {
            let _ = writeln!(self.out, "(assert {body})");
        }
    }
    fn one(&self, t: T) -> &str {
        let L::One(s) = &self.map[&t] else { unreachable!("not a double") };
        s
    }
    fn fl(&self, t: T) -> &Fl {
        let L::Fl(f) = &self.map[&t] else { unreachable!("a double") };
        f
    }
    fn frange(&self, t: T) -> F64Range {
        let Range::F64(r) = self.pool.range(t) else { unreachable!("a double") };
        *r
    }

    fn named(&mut self, t: T, f: Fl) -> L {
        let sort = if f.whole { "Int" } else { "Real" };
        let r = self.frange(t);
        // What the ranges rule out needs no term.
        let nan = if r.nan { f.nan } else { no() };
        let pinf = if r.hi == f64::INFINITY { f.pinf } else { no() };
        let ninf = if r.lo == f64::NEG_INFINITY { f.ninf } else { no() };
        let nz = if r.neg_zero { f.nz } else { no() };
        L::Fl(Fl {
            nan: self.define(t, "n", "Bool", nan),
            pinf: self.define(t, "p", "Bool", pinf),
            ninf: self.define(t, "m", "Bool", ninf),
            nz: self.define(t, "z", "Bool", nz),
            v: self.define(t, "v", sort, f.v),
            whole: f.whole,
        })
    }

    fn term(&mut self, t: T, reads: &mut Vec<(String, Read, Vec<String>)>) -> Option<()> {
        let ty = self.pool.ty(t).clone();
        let low = match self.pool.node(t).clone() {
            Node::Bool(b) => L::One(b.to_string()),
            Node::Int(i) => L::One(int_lit(&i)),
            Node::Bv(b) => {
                let Type::Bv { bits, signed } = ty else { unreachable!() };
                L::One(int_lit(&bv_value(b, bits, signed).into()))
            }
            Node::F64(b) => {
                let x = f64::from_bits(b);
                let whole = x.is_finite() && x.fract() == 0.0;
                L::Fl(Fl {
                    nan: x.is_nan().to_string(),
                    pinf: (x == f64::INFINITY).to_string(),
                    ninf: (x == f64::NEG_INFINITY).to_string(),
                    nz: (x == 0.0 && x.is_sign_negative()).to_string(),
                    v: if whole { whole_lit(x) } else if x.is_finite() { real_lit(x) } else { "0.0".into() },
                    whole,
                })
            }
            Node::Sym(name) => self.symbol(&name, t, &ty, reads),
            Node::Not(a) => L::One(not(self.one(a))),
            Node::And(xs) => {
                let body = and(&xs.iter().map(|&x| self.one(x)).collect::<Vec<_>>());
                L::One(self.define(t, "", "Bool", body))
            }
            Node::Or(xs) => {
                let body = or(&xs.iter().map(|&x| self.one(x)).collect::<Vec<_>>());
                L::One(self.define(t, "", "Bool", body))
            }
            Node::Ite(c, a, b) => {
                let c = self.one(c).to_owned();
                if ty == Type::F64 {
                    let (a, b) = (self.fl(a).clone(), self.fl(b).clone());
                    let whole = a.whole && b.whole;
                    let f = Fl {
                        nan: choose(&c, &a.nan, &b.nan),
                        pinf: choose(&c, &a.pinf, &b.pinf),
                        ninf: choose(&c, &a.ninf, &b.ninf),
                        nz: choose(&c, &a.nz, &b.nz),
                        v: ite(&c, &a.num(whole), &b.num(whole)),
                        whole,
                    };
                    self.named(t, f)
                } else {
                    let body = ite(&c, self.one(a), self.one(b));
                    L::One(self.define(t, "", "Int", body))
                }
            }
            Node::Same(a, b) => {
                let body = if *self.pool.ty(a) == Type::F64 {
                    let (a, b) = (self.fl(a), self.fl(b));
                    let flag = |x: &str, y: &str| match (x, y) {
                        ("false", o) | (o, "false") => not(o),
                        _ => format!("(= {x} {y})"),
                    };
                    let whole = a.whole && b.whole;
                    let equal = or(&[&not(&a.finite()), &format!("(= {} {})", a.num(whole), b.num(whole))]);
                    and(&[&flag(&a.nan, &b.nan), &flag(&a.pinf, &b.pinf), &flag(&a.ninf, &b.ninf), &flag(&a.nz, &b.nz), &equal])
                } else {
                    format!("(= {} {})", self.one(a), self.one(b))
                };
                L::One(self.define(t, "", "Bool", body))
            }
            Node::Op(op, xs) => self.op(t, op, &xs, &ty)?,
        };
        self.map.insert(t, low);
        Some(())
    }

    fn symbol(&mut self, name: &str, t: T, ty: &Type, reads: &mut Vec<(String, Read, Vec<String>)>) -> L {
        let n = self.name(t, "");
        match ty {
            Type::Bool => {
                let _ = writeln!(self.out, "(declare-const {n} Bool)");
                reads.push((name.into(), Read::Bool, vec![n.clone()]));
                L::One(n)
            }
            Type::F64 => {
                let r = self.frange(t);
                let sort = if r.whole { "Int" } else { "Real" };
                let _ = writeln!(self.out, "(declare-const {n} {sort})");
                let mut flag = |part: &str, on: bool| {
                    if !on {
                        return no();
                    }
                    let _ = writeln!(self.out, "(declare-const {n}{part} Bool)");
                    format!("{n}{part}")
                };
                let f = Fl {
                    nan: flag("n", r.nan),
                    pinf: flag("p", r.hi == f64::INFINITY),
                    ninf: flag("m", r.lo == f64::NEG_INFINITY),
                    nz: flag("z", r.neg_zero),
                    v: n.clone(),
                    whole: r.whole,
                };
                // At most one flag holds, and `-0` is a zero.
                self.assert(&not(&and(&[&f.nan, &or(&[&f.pinf, &f.ninf])])));
                self.assert(&not(&and(&[&f.pinf, &f.ninf])));
                self.assert(&or(&[&not(&f.nz), &f.is_zero()]));
                self.bounds(&n, &f.finite(), &r);
                let parts = [&f.nan, &f.pinf, &f.ninf, &f.nz, &f.v].map(String::clone);
                reads.push((name.into(), Read::Real, parts.to_vec()));
                L::Fl(f)
            }
            _ => {
                let _ = writeln!(self.out, "(declare-const {n} Int)");
                let Range::Int(lo, hi) = self.pool.range(t) else { unreachable!() };
                let mut body = Vec::new();
                body.extend(lo.as_ref().map(|lo| format!("(<= {} {n})", int_lit(lo))));
                body.extend(hi.as_ref().map(|hi| format!("(<= {n} {})", int_lit(hi))));
                for b in body {
                    self.assert(&b);
                }
                let read = if let Type::Bv { bits, .. } = ty { Read::BvAsInt(*bits) } else { Read::Int };
                reads.push((name.into(), read, vec![n.clone()]));
                L::One(n)
            }
        }
    }

    /// A symbol's value lies within its range when it is finite. An infinite end is replaced by the largest double.
    fn bounds(&mut self, n: &str, finite: &str, r: &F64Range) {
        let (lo, hi) = (r.lo.max(f64::MIN), r.hi.min(f64::MAX));
        if lo > hi || lo.is_infinite() || hi.is_infinite() {
            // The range holds nothing finite.
            self.assert(&not(finite));
            return;
        }
        let lit = |x: f64| if r.whole { whole_lit(x) } else { real_lit(x) };
        let within = format!("(<= {} {n} {})", lit(lo), lit(hi));
        self.assert(&or(&[&not(finite), &within]));
    }

    /// The double nearest to the exact `e`, given `when` it is a finite calculation at all. Returns the value and the
    /// conditions for overflow in each direction.
    fn round(&mut self, t: T, e: String, e_whole: bool, when: &str, may_underflow: bool) -> (String, bool, String, String) {
        let r = self.frange(t);
        // Strictly inside: 2^53 + 1 is not a double, and rounds to 2^53.
        if e_whole && r.whole && r.lo > -SAFE && r.hi < SAFE {
            return (e, true, no(), no());
        }
        let e = if e_whole { format!("(to_real {e})") } else { e };
        let en = self.name(t, "e");
        let _ = writeln!(self.out, "(define-fun {en} () Real {e})");
        // A sum or product of whole doubles is whole however it rounds.
        let sort = if r.whole { "Int" } else { "Real" };
        let rn = self.name(t, "r");
        let _ = writeln!(self.out, "(declare-const {rn} {sort})");
        let rv = if r.whole { format!("(to_real {rn})") } else { rn.clone() };
        let limit: BigInt = (BigInt::one() << 1024) - (BigInt::one() << 970);
        let over = |on: bool, s: String| if on { s } else { no() };
        let pinf = over(r.hi == f64::INFINITY, format!("(>= {en} {limit}.0)"));
        let ninf = over(r.lo == f64::NEG_INFINITY, format!("(<= {en} (- {limit}.0))"));
        let live = and(&[when, &not(&pinf), &not(&ninf)]);
        let u: BigInt = BigInt::one() << 53;
        let eta = if may_underflow { format!(" (/ 1.0 {}.0)", BigInt::one() << 1075) } else { String::new() };
        let slack = |abs: &str| if may_underflow { format!("(+ (/ {abs} {u}.0){eta})") } else { format!("(/ {abs} {u}.0)") };
        let near = format!(
            "(ite (>= {en} 0.0) (and (>= {rv} 0.0) (<= (- {rv} {en}) {p}) (<= (- {en} {rv}) {p})) (and (<= {rv} 0.0) (<= (- {rv} {en}) {m}) (<= (- {en} {rv}) {m})))",
            p = slack(&en),
            m = slack(&format!("(- {en})")),
        );
        self.assert(&or(&[&not(&live), &near]));
        // Ranges only hold where the program can get to. Elsewhere `e` may be outside, and a bare bound on `rn` would
        // contradict the lines above and make every query unsatisfiable. In this form the fact is always true.
        let (lo, hi) = (real_lit(r.lo.clamp(f64::MIN, f64::MAX)), real_lit(r.hi.clamp(f64::MIN, f64::MAX)));
        self.assert(&format!("(=> (<= {lo} {en} {hi}) (<= {lo} {rv} {hi}))"));
        self.rounded.push((t, en, live));
        (rn, r.whole, pinf, ninf)
    }

    /// Rounding never crosses a double. State that for the doubles each rounded result is compared with.
    fn anchor(&mut self, terms: &[T]) {
        let mut pairs: BTreeSet<(T, T)> = BTreeSet::new();
        let leaves = |t: T| {
            let (mut out, mut todo, mut seen) = (vec![], vec![t], BTreeSet::new());
            while let Some(t) = todo.pop() {
                if !seen.insert(t) {
                    continue;
                }
                match self.pool.node(t) {
                    Node::Ite(_, a, b) => todo.extend([*a, *b]),
                    Node::Op(Op::F64JsMin | Op::F64JsMax, xs) => todo.extend(xs),
                    _ => out.push(t),
                }
            }
            out
        };
        let is_rounded: BTreeSet<T> = self.rounded.iter().map(|r| r.0).collect();
        let meet = |a: T, b: T, pairs: &mut BTreeSet<(T, T)>| {
            let (xs, ys) = (leaves(a), leaves(b));
            for &x in &xs {
                for &y in &ys {
                    for (p, q) in [(x, y), (y, x)] {
                        if p != q && is_rounded.contains(&p) && pairs.len() < 400 {
                            pairs.insert((p, q));
                        }
                    }
                }
            }
        };
        for &t in terms {
            match self.pool.node(t) {
                Node::Op(Op::F64Lt | Op::F64Le | Op::F64Eq, xs) => meet(xs[0], xs[1], &mut pairs),
                Node::Same(a, b) if *self.pool.ty(*a) == Type::F64 => meet(*a, *b, &mut pairs),
                // `x - y` is compared with 0 or `x` far more often than not, which turns into comparing `y` with `x`.
                Node::Op(Op::F64Sub | Op::F64Div, xs) => meet(xs[0], xs[1], &mut pairs),
                _ => {}
            }
        }
        for &(p, q) in &pairs {
            // Rounding keeps the order of any two exact results, and gives equal ones the same double.
            let find = |t: T| self.rounded.iter().find(|x| x.0 == t).cloned();
            if p < q && let (Some((_, e, el)), Some((_, f, fl))) = (find(p), find(q)) {
                let (x, y) = (self.fl(p).real(), self.fl(q).real());
                self.assert(&or(&[&not(&and(&[&el, &fl])), &format!("(and (=> (<= {e} {f}) (<= {x} {y})) (=> (>= {e} {f}) (>= {x} {y})))")]));
            }
        }
        for (r, y) in pairs {
            let Some((_, e, live)) = self.rounded.iter().find(|x| x.0 == r).cloned() else { continue };
            let (rf, yf) = (self.fl(r).clone(), self.fl(y).clone());
            let (rv, yv) = (rf.real(), yf.real());
            let when = and(&[&live, &yf.finite()]);
            self.assert(&or(&[&not(&when), &format!("(and (=> (<= {e} {yv}) (<= {rv} {yv})) (=> (>= {e} {yv}) (>= {rv} {yv})))")]));
        }
    }

    fn op(&mut self, t: T, op: Op, xs: &[T], ty: &Type) -> Option<L> {
        use Op::*;
        let operand = self.pool.ty(xs[0]).clone();
        if operand == Type::F64 {
            return self.f64_op(t, op, xs, ty);
        }
        let a = self.one(xs[0]).to_owned();
        let b = xs.get(1).map(|&x| self.one(x).to_owned()).unwrap_or_default();
        let ends = |t: T| match self.pool.range(t) {
            Range::Int(lo, hi) => (lo.clone(), hi.clone()),
            _ => (None, None),
        };
        let (ra, rb) = (ends(xs[0]), xs.get(1).map(|&x| ends(x)));
        let nonneg = |r: &(Option<BigInt>, Option<BigInt>)| r.0.as_ref().is_some_and(|l| !l.is_negative());
        let positive = |r: &(Option<BigInt>, Option<BigInt>)| r.0.as_ref().is_some_and(|l| l.is_positive());
        let abs = |x: &str, known: bool| if known { x.to_owned() } else { format!("(ite (>= {x} 0) {x} (- {x}))") };
        let body = match op {
            IntAdd | BvAdd => format!("(+ {a} {b})"),
            IntSub | BvSub => format!("(- {a} {b})"),
            IntMul | BvMul => format!("(* {a} {b})"),
            IntNeg | BvNeg => format!("(- {a})"),
            IntLt | BvLt => format!("(< {a} {b})"),
            IntLe | BvLe => format!("(<= {a} {b})"),
            // SMT's `div` rounds down for a positive divisor and up for a negative one, and `mod` is never negative.
            IntFloorDiv | IntFloorMod => {
                let rb = rb.as_ref()?;
                match (op, positive(rb)) {
                    (IntFloorDiv, true) => format!("(div {a} {b})"),
                    (IntFloorDiv, false) => format!("(ite (> {b} 0) (div {a} {b}) (div (- {a}) (- {b})))"),
                    (_, true) => format!("(mod {a} {b})"),
                    (_, false) => format!("(ite (> {b} 0) (mod {a} {b}) (- (mod (- {a}) (- {b}))))"),
                }
            }
            IntTruncDiv | BvDiv | IntTruncMod | BvRem => {
                let rb = rb.as_ref()?;
                let (pa, pb) = (nonneg(&ra), nonneg(rb));
                let (ua, ub) = (abs(&a, pa), abs(&b, pb));
                if matches!(op, IntTruncDiv | BvDiv) {
                    let q = format!("(div {ua} {ub})");
                    if pa && pb { q } else { format!("(ite (= (>= {a} 0) (>= {b} 0)) {q} (- {q}))") }
                } else {
                    let m = format!("(mod {ua} {ub})");
                    if pa { m } else { format!("(ite (>= {a} 0) {m} (- {m}))") }
                }
            }
            BvNot => {
                let Type::Bv { bits, signed } = *ty else { unreachable!() };
                if signed { format!("(- (- {a}) 1)") } else { format!("(- {} {a})", bv_bounds(bits, signed).1) }
            }
            BvAnd => {
                // Only a mask of low bits is plain arithmetic.
                let (x, m) = match (self.pool.as_const(xs[0]), self.pool.as_const(xs[1])) {
                    (_, Some(vir_interp::Value::Bv(m))) => (a.clone(), m),
                    (Some(vir_interp::Value::Bv(m)), _) => (b.clone(), m),
                    _ => return None,
                };
                let Type::Bv { bits, .. } = *ty else { unreachable!() };
                if m == vir::mask(u64::MAX, bits) {
                    x
                } else if m & (m + 1) == 0 {
                    format!("(mod {x} {})", BigInt::from(m) + 1)
                } else {
                    return None;
                }
            }
            BvShl | BvShr => {
                let vir_interp::Value::Bv(k) = self.pool.as_const(xs[1])? else { unreachable!() };
                let Type::Bv { bits, .. } = *ty else { unreachable!() };
                let p: BigInt = BigInt::one() << k.min(bits as u64);
                if op == BvShl { format!("(* {a} {p})") } else { format!("(div {a} {p})") }
            }
            BvOr | BvXor => return None,
            BvToInt | BvCast => a.clone(),
            IntToF64 | BvToF64 => {
                let (v, whole, pinf, ninf) = self.round(t, a, true, "true", false);
                return Some(self.named(t, Fl { nan: no(), pinf, ninf, nz: no(), v, whole }));
            }
            _ => unreachable!("{op:?}"),
        };
        let (sort, body) = match ty {
            Type::Bool => ("Bool", body),
            Type::Bv { bits, signed } => {
                let (min, max) = bv_bounds(*bits, *signed);
                let exact = match op {
                    BvCast => ra,
                    BvAnd | BvNot | BvShr => (Some(min.clone()), Some(max.clone())),
                    BvShl => (None, None),
                    _ => int_op(op, &ra, rb.as_ref()),
                };
                let fits = matches!(&exact, (Some(l), Some(h)) if *l >= min && *h <= max);
                // `~x`, a mask of an unsigned value and a right shift can't leave the type. A mask of a signed value
                // is taken modulo a power of two, which is in range too.
                ("Int", if fits { body } else { wrap(&body, *bits, *signed) })
            }
            _ => ("Int", body),
        };
        Some(L::One(self.define(t, "", sort, body)))
    }

    fn f64_op(&mut self, t: T, op: Op, xs: &[T], ty: &Type) -> Option<L> {
        use Op::*;
        let a = self.fl(xs[0]).clone();
        if let Some(&y) = xs.get(1) {
            let b = self.fl(y).clone();
            return Some(self.f64_pair(t, op, a, b, ty));
        }
        let ra = self.frange(xs[0]);
        // The whole part of a quotient of whole numbers. Rounding the quotient first can't carry it to another whole
        // number, because the distance to the next one, at least 1/|b|, is more than the rounding error.
        if matches!(op, F64Floor | F64Ceil | F64Trunc)
            && let Node::Op(F64Div, ds) = self.pool.node(xs[0])
        {
            let (rn, rd) = (self.frange(ds[0]), self.frange(ds[1]));
            if rn.safe() && rd.safe() && !rd.has_zero() && rn.magnitude() + rd.magnitude() <= SAFE / 2.0 {
                let (n, d) = (self.fl(ds[0]).v.clone(), self.fl(ds[1]).v.clone());
                let floor = |n: &str| if rd.lo > 0.0 { format!("(div {n} {d})") } else { format!("(ite (> {d} 0) (div {n} {d}) (div (- {n}) (- {d})))") };
                let up = format!("(- {})", floor(&format!("(- {n})")));
                let v = match op {
                    F64Floor => floor(&n),
                    F64Ceil => up,
                    _ => ite(&format!("(>= {} {})", a.v, a.zero()), &floor(&n), &up),
                };
                let nz = self.zero_sign(op, &a, &v);
                return Some(self.named(t, Fl { nan: no(), pinf: no(), ninf: no(), nz, v, whole: true }));
            }
        }
        let bool_ = |s: String| Some(L::One(s));
        match op {
            F64Neg => {
                let nz = and(&[&a.is_zero(), &not(&a.nz)]);
                Some(self.named(t, Fl { nan: a.nan, pinf: a.ninf, ninf: a.pinf, nz, v: format!("(- {})", a.v), whole: a.whole }))
            }
            F64Abs => {
                let v = format!("(ite (>= {v} {z}) {v} (- {v}))", v = a.v, z = a.zero());
                Some(self.named(t, Fl { nan: a.nan, pinf: or(&[&a.pinf, &a.ninf]), ninf: no(), nz: no(), v, whole: a.whole }))
            }
            F64Sqrt => {
                let s = self.name(t, "s");
                let _ = writeln!(self.out, "(declare-const {s} Real)");
                let below = and(&[&a.finite(), &format!("(< {} {})", a.v, a.zero())]);
                let when = and(&[&a.finite(), &not(&below)]);
                self.assert(&or(&[&not(&when), &format!("(and (>= {s} 0.0) (= (* {s} {s}) {}))", a.real())]));
                // The root of the smallest double is far from the smallest double.
                let (v, whole, _, _) = self.round(t, s, false, &when, false);
                let nan = or(&[&a.nan, &a.ninf, &below]);
                Some(self.named(t, Fl { nan, pinf: a.pinf, ninf: no(), nz: a.nz, v, whole }))
            }
            F64Floor | F64Ceil | F64Trunc | F64JsRound => {
                if a.whole {
                    return Some(L::Fl(a));
                }
                let v = match op {
                    F64Floor => format!("(to_int {})", a.v),
                    F64Ceil => format!("(- (to_int (- {})))", a.v),
                    F64Trunc => format!("(ite (>= {v} 0.0) (to_int {v}) (- (to_int (- {v}))))", v = a.v),
                    _ => format!("(to_int (+ {} 0.5))", a.v),
                };
                let nz = self.zero_sign(op, &a, &v);
                Some(self.named(t, Fl { nan: a.nan, pinf: a.pinf, ninf: a.ninf, nz, v, whole: true }))
            }
            F64IsNan => bool_(a.nan),
            F64IsFinite => bool_(a.finite()),
            F64IsWhole => {
                let whole = if a.whole { yes() } else { format!("(is_int {})", a.v) };
                bool_(and(&[&a.finite(), &whole]))
            }
            F64ToInt => bool_(if a.whole { a.v } else { format!("(to_int {})", a.v) }),
            F64ToInt32 | F64ToUint32 => {
                let v = if a.whole { a.v.clone() } else { format!("(ite (>= {v} 0.0) (to_int {v}) (- (to_int (- {v}))))", v = a.v) };
                let signed = op == F64ToInt32;
                let limit = if signed { 2147483647.0 } else { 4294967295.0 };
                let floor = if signed { -2147483648.0 } else { 0.0 };
                let fits = ra.lo >= floor && ra.hi <= limit;
                let body = ite(&a.finite(), &if fits { v } else { wrap(&v, 32, signed) }, "0");
                Some(L::One(self.define(t, "", "Int", body)))
            }
            _ => unreachable!("{op:?}"),
        }
    }

    /// When rounding `a` to the whole number `v` gives `-0`.
    fn zero_sign(&self, op: Op, a: &Fl, v: &str) -> String {
        if op == Op::F64Floor {
            return a.nz.clone();
        }
        and(&[&a.finite(), &a.neg(), &format!("(= {v} 0)")])
    }

    fn f64_pair(&mut self, t: T, op: Op, a: Fl, b: Fl, _ty: &Type) -> L {
        use Op::*;
        let whole = a.whole && b.whole;
        let (av, bv) = (a.num(whole), b.num(whole));
        let zero = if whole { "0" } else { "0.0" };
        let both = and(&[&a.finite(), &b.finite()]);
        let nan = or(&[&a.nan, &b.nan]);
        let differ = |x: &str, y: &str| match (x, y) {
            ("false", o) | (o, "false") => o.to_owned(),
            _ => format!("(xor {x} {y})"),
        };
        let less = |a: &Fl, b: &Fl, strict: bool| {
            let cmp = format!("({} {} {})", if strict { "<" } else { "<=" }, a.num(whole), b.num(whole));
            let mut cases = vec![and(&[&a.finite(), &b.finite(), &cmp])];
            let ok = |x: &Fl| not(&x.nan);
            // -inf is below everything but itself, and +inf above everything but itself.
            if strict {
                cases.push(and(&[&a.ninf, &ok(b), &not(&b.ninf)]));
                cases.push(and(&[&b.pinf, &ok(a), &not(&a.pinf)]));
            } else {
                cases.push(and(&[&a.ninf, &ok(b)]));
                cases.push(and(&[&b.pinf, &ok(a)]));
            }
            or(&cases.iter().map(String::as_str).collect::<Vec<_>>())
        };
        match op {
            F64Lt | F64Le => {
                let body = less(&a, &b, op == F64Lt);
                L::One(self.define(t, "", "Bool", body))
            }
            F64Eq => {
                let body = or(&[&and(&[&both, &format!("(= {av} {bv})")]), &and(&[&a.pinf, &b.pinf]), &and(&[&a.ninf, &b.ninf])]);
                L::One(self.define(t, "", "Bool", body))
            }
            F64Add | F64Sub => {
                let (bp, bm, sign) = if op == F64Add { (&b.pinf, &b.ninf, "+") } else { (&b.ninf, &b.pinf, "-") };
                let nan = or(&[&nan, &and(&[&a.pinf, bm]), &and(&[&a.ninf, bp])]);
                // The exact sum of two doubles never needs more precision than the smallest double has.
                let (v, w, over, under) = self.round(t, format!("({sign} {av} {bv})"), whole, &both, false);
                let nz = if op == F64Add { and(&[&a.nz, &b.nz]) } else { and(&[&a.nz, &b.is_zero(), &not(&b.nz)]) };
                let ok = not(&nan);
                let f = Fl {
                    pinf: and(&[&ok, &or(&[&a.pinf, bp, &and(&[&both, &over])])]),
                    ninf: and(&[&ok, &or(&[&a.ninf, bm, &and(&[&both, &under])])]),
                    nan,
                    nz,
                    v,
                    whole: w,
                };
                self.named(t, f)
            }
            F64Mul | F64Div => {
                let mul = op == F64Mul;
                let negative = differ(&a.neg(), &b.neg());
                let inf = |x: &Fl| or(&[&x.pinf, &x.ninf]);
                let (ai, bi, az, bz) = (inf(&a), inf(&b), a.is_zero(), b.is_zero());
                let rb = match self.pool.node(t) {
                    Node::Op(_, xs) => self.frange(xs[1]),
                    _ => unreachable!(),
                };
                // Also if the range has no 0: it only holds where the program can get to, and x/0 can be anything for the solver.
                let nan = if mul {
                    or(&[&nan, &and(&[&ai, &bz]), &and(&[&az, &bi])])
                } else {
                    or(&[&nan, &and(&[&ai, &bi]), &and(&[&az, &bz])])
                };
                let (exact, when, infinite) = if mul {
                    (format!("(* {av} {bv})"), both.clone(), or(&[&ai, &bi]))
                } else {
                    (format!("(/ {} {})", a.real(), b.real()), and(&[&both, &not(&bz)]), or(&[&ai, &bz]))
                };
                // Whole operands stay away from the smallest doubles, unless the divisor is above 2^1022: 1/1.65e308 has fewer digits
                // than other doubles.
                let normal = whole && (mul || rb.lo.abs().max(rb.hi.abs()) <= f64::MIN_POSITIVE.recip());
                let (v, w, over, under) = self.round(t, exact, mul && whole, &when, !normal);
                if let Some((_, e, live)) = self.rounded.last().filter(|r| r.0 == t).cloned() {
                    // All of this follows from the lines above and from how doubles round: 0, 1 and -1 are doubles, and rounding
                    // never crosses one. The solver takes very long to find it out by itself.
                    let r = if w { format!("(to_real {v})") } else { v.clone() };
                    let exactly = |x: &str| format!("(and (= {e} {x}) (= {r} {x}))");
                    let mut facts = Vec::new();
                    if mul {
                        facts.push((or(&[&az, &bz]), exactly("0.0")));
                    } else {
                        let (x, y) = (a.real(), b.real());
                        facts.push((az.clone(), exactly("0.0")));
                        facts.push((format!("(= {x} {y})"), exactly("1.0")));
                        let within = format!("(ite (>= {y} 0.0) (<= (- {y}) {x} {y}) (<= {y} {x} (- {y})))");
                        facts.push((within, format!("(and (<= (- 1.0) {e} 1.0) (<= (- 1.0) {r} 1.0))")));
                    }
                    for (c, fact) in facts {
                        self.assert(&or(&[&not(&and(&[&live, &c])), &fact]));
                    }
                }
                // Dividing by an infinity gives a zero that no rounding produced.
                let v = if mul { v } else { ite(&bi, "0.0", &v) };
                let ok = not(&nan);
                let z = if w { "0" } else { "0.0" };
                let vn = self.define(t, "w", if w { "Int" } else { "Real" }, v);
                let f = Fl {
                    pinf: and(&[&ok, &or(&[&and(&[&infinite, &not(&negative)]), &and(&[&when, &over])])]),
                    ninf: and(&[&ok, &or(&[&and(&[&infinite, &negative]), &and(&[&when, &under])])]),
                    nz: and(&[&ok, &not(&infinite), &not(&and(&[&when, &or(&[&over, &under])])), &negative, &format!("(= {vn} {z})")]),
                    nan,
                    v: vn,
                    whole: w,
                };
                self.named(t, f)
            }
            F64Rem => {
                let abs = |x: &str| format!("(ite (>= {x} {zero}) {x} (- {x}))");
                let (ua, ub) = (abs(&av), abs(&bv));
                let m = if whole { format!("(mod {ua} {ub})") } else { format!("(- {ua} (* {ub} (to_real (to_int (/ {ua} {ub})))))") };
                let r = format!("(ite (>= {av} {zero}) {m} (- {m}))");
                let b_inf = or(&[&b.pinf, &b.ninf]);
                let v = ite(&b_inf, &av, &r);
                let vn = self.define(t, "w", if whole { "Int" } else { "Real" }, v);
                let f = Fl {
                    nan: or(&[&nan, &a.pinf, &a.ninf, &b.is_zero()]),
                    pinf: no(),
                    ninf: no(),
                    nz: and(&[&a.finite(), &a.neg(), &not(&b.nan), &not(&b.is_zero()), &format!("(= {vn} {zero})")]),
                    v: vn,
                    whole,
                };
                self.named(t, f)
            }
            F64JsMin | F64JsMax => {
                let first = if op == F64JsMin {
                    or(&[&less(&a, &b, true), &a.nz])
                } else {
                    or(&[&less(&b, &a, true), &b.nz])
                };
                // With `-0` against another zero the flag decides; against anything else the comparison does.
                let zeros = and(&[&a.is_zero(), &b.is_zero()]);
                let strictly = if op == F64JsMin { less(&a, &b, true) } else { less(&b, &a, true) };
                let pick_a = choose(&zeros, &first, &strictly);
                let pick = self.define(t, "c", "Bool", pick_a);
                let ok = not(&nan);
                let f = Fl {
                    pinf: and(&[&ok, &choose(&pick, &a.pinf, &b.pinf)]),
                    ninf: and(&[&ok, &choose(&pick, &a.ninf, &b.ninf)]),
                    nz: and(&[&ok, &choose(&pick, &a.nz, &b.nz)]),
                    v: ite(&pick, &av, &bv),
                    nan,
                    whole,
                };
                self.named(t, f)
            }
            _ => unreachable!("{op:?}"),
        }
    }
}

/// Reads a solver number such as `(- 5)`, `(/ 1.0 3.0)` or `1.4142?`.
pub(crate) fn parse_number(s: &str) -> Option<(BigInt, BigInt)> {
    let s = s.trim();
    if let Some(inner) = s.strip_prefix('(').and_then(|s| s.strip_suffix(')')) {
        let (op, rest) = inner.trim().split_once(char::is_whitespace)?;
        let parts = split(rest);
        return match (op, parts.as_slice()) {
            ("-", [x]) => parse_number(x).map(|(n, d)| (-n, d)),
            ("/", [x, y]) => {
                let ((a, b), (c, d)) = (parse_number(x)?, parse_number(y)?);
                (!c.is_zero()).then(|| (a * d, b * c))
            }
            ("to_real", [x]) => parse_number(x),
            _ => None,
        };
    }
    let s = s.trim_end_matches('?');
    let (whole, frac) = s.split_once('.').unwrap_or((s, ""));
    let n: BigInt = format!("{whole}{frac}").parse().ok()?;
    Some((n, BigInt::from(10).pow(frac.len() as u32)))
}

/// Splits text at top-level spaces.
pub(crate) fn split(s: &str) -> Vec<String> {
    let (mut out, mut depth, mut cur) = (vec![], 0i32, String::new());
    for c in s.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        if c.is_whitespace() && depth == 0 {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push(c);
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// A double near `n / d`. It is only a candidate, so the last digit doesn't matter.
pub(crate) fn ratio_to_f64(n: &BigInt, d: &BigInt) -> f64 {
    if (n % d).is_zero() {
        return (n / d).to_f64().unwrap_or(0.0);
    }
    // Scale so that the integer quotient carries more than 53 bits.
    let shift = 64 + d.bits() as i64 - n.bits() as i64;
    let q = if shift >= 0 { (n << shift as usize) / d } else { n / (d << (-shift) as usize) };
    q.to_f64().unwrap_or(0.0) * 2f64.powi(-(shift.clamp(-1100, 1070) as i32))
}
