//! Runs VIR on concrete values. This is the plain reading of `docs/VIR.md`, kept free of cleverness because the symbolic
//! engine is tested against it.

use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive, Zero};
use vir::{Domain, Expr, ExprKind, FailKind, Function, Module, Op, Stmt, StmtKind, Type, bv_value, mask};

#[derive(Clone, Debug)]
pub enum Value {
    Bool(bool),
    Int(BigInt),
    F64(f64),
    Bv(u64),
    Unit,
    Record(Vec<Value>),
    Array(Vec<Value>),
    Option(Option<Box<Value>>),
    Union(usize, Box<Value>),
}

/// The same VIR value: every NaN is one value, and `-0` differs from `0`.
impl PartialEq for Value {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Int(a), Value::Int(b)) => a == b,
            (Value::F64(a), Value::F64(b)) => same(*a, *b),
            (Value::Bv(a), Value::Bv(b)) => a == b,
            (Value::Unit, Value::Unit) => true,
            (Value::Record(a), Value::Record(b)) | (Value::Array(a), Value::Array(b)) => a == b,
            (Value::Option(a), Value::Option(b)) => a == b,
            (Value::Union(i, a), Value::Union(j, b)) => i == j && a == b,
            _ => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    Return(Value),
    Fail { kind: FailKind, msg: String, file: String, line: u32 },
    /// A limit of the model: loop iterations, array capacity, the size of a number, or a gap.
    Limit,
}

/// Longer integers than this many bits are no longer worked out. `x = x * x` gets there in 20 rounds, and to the end of all memory soon after.
pub const MAX_BITS: u64 = 1 << 20;

enum Stop {
    Fail(FailKind, String),
    Limit,
}

enum Flow {
    Next,
    Break,
    Continue,
    Return(Value),
}

pub fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

/// `max_loop` is for all loops together, so that a loop in a loop can't take a million times a million rounds.
pub fn run(m: &Module, f: usize, args: Vec<Value>, max_loop: usize) -> Outcome {
    run_noting(m, f, args, max_loop, &mut Turns::default())
}

/// A place where the program can go different ways, and which one. The place is an address inside the module.
pub type Turn = (usize, Way);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Way {
    No,
    Yes,
    /// The expression or statement itself fails.
    Fails,
}
impl From<bool> for Way {
    fn from(b: bool) -> Self {
        if b { Way::Yes } else { Way::No }
    }
}

/// The question that a choice inside of arithmetic depends on: `max(0, x)` is a branch, too.
pub fn hidden_choice(op: Op) -> Option<HiddenChoice> {
    match op {
        Op::F64JsMin | Op::F64JsMax => Some(HiddenChoice::Less),
        Op::F64Abs => Some(HiddenChoice::Negative),
        _ => None,
    }
}
pub enum HiddenChoice {
    /// Whether the first operand is less than the second.
    Less,
    /// Whether the operand is below zero.
    Negative,
}
pub type Turns = std::collections::HashSet<Turn>;

pub fn place<T>(x: &T) -> usize {
    std::ptr::from_ref(x) as usize
}

/// The same, and notes which way it went everywhere.
pub fn run_noting(m: &Module, f: usize, args: Vec<Value>, max_loop: usize, turns: &mut Turns) -> Outcome {
    let mut it = Interp { m, left: max_loop, func: f, line: m.functions[f].line, turns, failed: false };
    match it.call(f, args) {
        Ok(v) => Outcome::Return(v),
        Err(Stop::Fail(kind, msg)) => Outcome::Fail { kind, msg, file: m.functions[it.func].file.clone(), line: it.line },
        Err(Stop::Limit) => Outcome::Limit,
    }
}

struct Interp<'a> {
    m: &'a Module,
    /// How many more rounds of loops may run.
    left: usize,
    /// Where execution is, for the place of a failure.
    func: usize,
    line: u32,
    turns: &'a mut Turns,
    /// Whether the place that failed is already noted. Everything around it fails with it.
    failed: bool,
}

type R<T> = Result<T, Stop>;

fn fail<T>(kind: FailKind, msg: &str) -> R<T> {
    Err(Stop::Fail(kind, msg.to_owned()))
}

impl Interp<'_> {
    /// The value of the condition `e`, which decides where the program goes on.
    fn turn(&mut self, e: &Expr, env: &mut Vec<Value>) -> R<bool> {
        let b = truth(self.eval(e, env)?);
        self.turns.insert((place(e), b.into()));
        Ok(b)
    }

    fn note_failure<T>(&mut self, at: usize, r: R<T>) -> R<T> {
        if matches!(r, Err(Stop::Fail(..))) && !std::mem::replace(&mut self.failed, true) {
            self.turns.insert((at, Way::Fails));
        }
        r
    }

    fn call(&mut self, f: usize, args: Vec<Value>) -> R<Value> {
        let func: &Function = &self.m.functions[f];
        let mut env: Vec<Value> = args;
        env.resize(func.slots.len(), Value::Unit);
        match self.block(func, &func.body, &mut env)? {
            Flow::Return(v) => Ok(v),
            _ => Ok(Value::Unit),
        }
    }

    fn block(&mut self, f: &Function, body: &[Stmt], env: &mut Vec<Value>) -> R<Flow> {
        for s in body {
            self.line = s.line;
            let r = self.stmt(f, s, env);
            match self.note_failure(place(s), r)? {
                Flow::Next => {}
                other => return Ok(other),
            }
        }
        Ok(Flow::Next)
    }

    fn stmt(&mut self, f: &Function, s: &Stmt, env: &mut Vec<Value>) -> R<Flow> {
        match &s.kind {
            StmtKind::Set(x, e) => env[*x] = self.eval(e, env)?,
            StmtKind::SetIndex(x, i, e) => {
                let i = int(self.eval(i, env)?);
                let v = self.eval(e, env)?;
                let Value::Array(xs) = &mut env[*x] else { unreachable!() };
                match i.to_usize().filter(|&i| i < xs.len()) {
                    Some(i) => xs[i] = v,
                    None => return fail(FailKind::Index, "index out of range"),
                }
            }
            StmtKind::Push(x, e) => {
                let v = self.eval(e, env)?;
                let Type::Array { max, .. } = f.slots[*x].1 else { unreachable!() };
                let Value::Array(xs) = &mut env[*x] else { unreachable!() };
                if xs.len() >= max {
                    return Err(Stop::Limit);
                }
                xs.push(v);
            }
            StmtKind::SetField(x, i, e) => {
                let v = self.eval(e, env)?;
                let Value::Record(fs) = &mut env[*x] else { unreachable!() };
                fs[*i] = v;
            }
            StmtKind::If(c, a, b) => {
                let c = self.turn(c, env)?;
                return self.block(f, if c { a } else { b }, env);
            }
            StmtKind::While { cond, body, step } => {
                loop {
                    self.line = s.line;
                    if !self.turn(cond, env)? {
                        break;
                    }
                    self.left = self.left.checked_sub(1).ok_or(Stop::Limit)?;
                    match self.block(f, body, env)? {
                        Flow::Break => break,
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        Flow::Next | Flow::Continue => {}
                    }
                    if let Flow::Return(v) = self.block(f, step, env)? {
                        return Ok(Flow::Return(v));
                    }
                }
            }
            StmtKind::Break => return Ok(Flow::Break),
            StmtKind::Continue => return Ok(Flow::Continue),
            StmtKind::Return(e) => return Ok(Flow::Return(self.eval(e, env)?)),
            StmtKind::Assert(e, msg) => {
                if !truth(self.eval(e, env)?) {
                    return fail(FailKind::Assert, msg);
                }
            }
            StmtKind::Fail(k, msg) => return fail(*k, msg),
            StmtKind::Gap(_) => return Err(Stop::Limit),
            StmtKind::Eval(e) => {
                self.eval(e, env)?;
            }
        }
        Ok(Flow::Next)
    }

    fn eval(&mut self, e: &Expr, env: &mut Vec<Value>) -> R<Value> {
        let r = self.value(e, env);
        self.note_failure(place(e), r)
    }

    fn value(&mut self, e: &Expr, env: &mut Vec<Value>) -> R<Value> {
        Ok(match &e.kind {
            ExprKind::Bool(b) => Value::Bool(*b),
            ExprKind::Int(i) => Value::Int(i.clone()),
            ExprKind::F64(b) => Value::F64(f64::from_bits(*b)),
            ExprKind::Bv(b) => Value::Bv(*b),
            ExprKind::Unit => Value::Unit,
            ExprKind::Var(x) => env[*x].clone(),
            ExprKind::Op(op, args) => {
                let mut vals = Vec::with_capacity(args.len());
                for a in args {
                    vals.push(self.eval(a, env)?);
                }
                if too_long(*op, &vals) {
                    return Err(Stop::Limit);
                }
                let choice = hidden_choice(*op).map(|c| match (c, &vals[..]) {
                    (HiddenChoice::Less, [Value::F64(a), Value::F64(b)]) => a < b,
                    (HiddenChoice::Negative, [Value::F64(a)]) => *a < 0.0,
                    _ => unreachable!("type-checked"),
                });
                let v = apply(*op, &args[0].ty, &e.ty, vals)?;
                if let Some(b) = choice.or(if let Value::Bool(b) = v { Some(b) } else { None }) {
                    self.turns.insert((place(e), b.into()));
                }
                v
            }
            ExprKind::And(a, b) => Value::Bool(self.turn(a, env)? && truth(self.eval(b, env)?)),
            ExprKind::Or(a, b) => Value::Bool(self.turn(a, env)? || truth(self.eval(b, env)?)),
            ExprKind::Cond(c, a, b) => {
                if self.turn(c, env)? {
                    self.eval(a, env)?
                } else {
                    self.eval(b, env)?
                }
            }
            ExprKind::Call(f, args) => {
                let mut vals = Vec::with_capacity(args.len());
                for a in args {
                    vals.push(self.eval(a, env)?);
                }
                let (func, line) = (std::mem::replace(&mut self.func, *f), self.line);
                let v = self.call(*f, vals)?;
                (self.func, self.line) = (func, line);
                v
            }
            ExprKind::Record(xs) => {
                let mut vals = Vec::with_capacity(xs.len());
                for x in xs {
                    vals.push(self.eval(x, env)?);
                }
                Value::Record(vals)
            }
            ExprKind::Field(i, of) => {
                let Value::Record(mut fs) = self.eval(of, env)? else { unreachable!() };
                fs.swap_remove(*i)
            }
            ExprKind::Array(xs) => {
                let mut vals = Vec::with_capacity(xs.len());
                for x in xs {
                    vals.push(self.eval(x, env)?);
                }
                Value::Array(vals)
            }
            ExprKind::Index(of, i) => {
                let Value::Array(mut xs) = self.eval(of, env)? else { unreachable!() };
                let i = int(self.eval(i, env)?);
                match i.to_usize().filter(|&i| i < xs.len()) {
                    Some(i) => xs.swap_remove(i),
                    None => return fail(FailKind::Index, "index out of range"),
                }
            }
            ExprKind::Len(of) => {
                let Value::Array(xs) = self.eval(of, env)? else { unreachable!() };
                Value::Int(xs.len().into())
            }
            ExprKind::None => Value::Option(None),
            ExprKind::Some(x) => Value::Option(Some(Box::new(self.eval(x, env)?))),
            ExprKind::IsSome(x) => {
                let Value::Option(o) = self.eval(x, env)? else { unreachable!() };
                Value::Bool(o.is_some())
            }
            ExprKind::Unwrap(x) => {
                let Value::Option(o) = self.eval(x, env)? else { unreachable!() };
                match o {
                    Some(v) => *v,
                    None => return fail(FailKind::Absent, "value is absent"),
                }
            }
            ExprKind::Variant(i, x) => Value::Union(*i, Box::new(self.eval(x, env)?)),
            ExprKind::Is(i, x) => {
                let Value::Union(j, _) = self.eval(x, env)? else { unreachable!() };
                Value::Bool(*i == j)
            }
            ExprKind::As(i, x) => {
                let Value::Union(j, v) = self.eval(x, env)? else { unreachable!() };
                if *i != j {
                    return fail(FailKind::Variant, "wrong variant");
                }
                *v
            }
            ExprKind::Let(x, e, body) => {
                env[*x] = self.eval(e, env)?;
                self.eval(body, env)?
            }
            ExprKind::Gap(_) => return Err(Stop::Limit),
        })
    }
}

fn truth(v: Value) -> bool {
    let Value::Bool(b) = v else { unreachable!("type-checked") };
    b
}
fn int(v: Value) -> BigInt {
    let Value::Int(i) = v else { unreachable!("type-checked") };
    i
}

pub fn js_round(x: f64) -> f64 {
    if !x.is_finite() || x.fract() == 0.0 {
        return x;
    }
    // `floor(x + 0.5)` would be wrong for 0.49999999999999994, so compare the exact distance instead.
    let down = x.floor();
    let r = if x - down >= 0.5 { down + 1.0 } else { down };
    if r == 0.0 && x < 0.0 { -0.0 } else { r }
}
pub fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a == b {
        if a.is_sign_negative() { a } else { b }
    } else if a < b {
        a
    } else {
        b
    }
}
pub fn js_max(a: f64, b: f64) -> f64 {
    -js_min(-a, -b)
}
/// ECMAScript ToUint32. ToInt32 has the same bits.
pub fn to_uint32(x: f64) -> u32 {
    if !x.is_finite() {
        return 0;
    }
    let m = x.trunc() % 4294967296.0;
    (if m < 0.0 { m + 4294967296.0 } else { m }) as u32
}
/// The nearest double, ties to even. `None` if it would be infinite.
pub fn big_to_f64(i: &BigInt) -> Option<f64> {
    // Rust parses decimal text with correct rounding.
    let x: f64 = i.to_string().parse().expect("a decimal integer");
    x.is_finite().then_some(x)
}

/// Applies an operator to values. `operand` is the type of the first operand.
pub fn apply_op(op: Op, operand: &Type, result: &Type, vals: Vec<Value>) -> Result<Value, FailKind> {
    apply(op, operand, result, vals).map_err(|s| match s {
        Stop::Fail(k, _) => k,
        _ => unreachable!("operators only fail"),
    })
}

/// Whether the product would have more than `MAX_BITS`.
pub fn too_long(op: Op, vals: &[Value]) -> bool {
    matches!((op, vals), (Op::IntMul, [Value::Int(a), Value::Int(b)]) if a.bits() + b.bits() > MAX_BITS)
}

fn apply(op: Op, operand: &Type, result: &Type, vals: Vec<Value>) -> R<Value> {
    use Op::*;
    use Value as V;
    let mut it = vals.into_iter();
    let (a, b) = (it.next().expect("an operand"), it.next());
    Ok(match (a, b) {
        (V::Bool(a), None) => V::Bool(!a),
        (V::Bool(a), Some(V::Bool(b))) => V::Bool(a == b),
        (V::Int(a), None) => match op {
            IntNeg => V::Int(-a),
            IntToF64 => match big_to_f64(&a) {
                Some(x) => V::F64(x),
                None => return fail(FailKind::Overflow, "integer too large to convert to float"),
            },
            _ => unreachable!(),
        },
        (V::Int(a), Some(V::Int(b))) => {
            if matches!(op, IntFloorDiv | IntFloorMod | IntTruncDiv | IntTruncMod) && b.is_zero() {
                return fail(FailKind::DivideByZero, "division by zero");
            }
            match op {
                IntAdd => V::Int(a + b),
                IntSub => V::Int(a - b),
                IntMul => V::Int(a * b),
                IntEq => V::Bool(a == b),
                IntLt => V::Bool(a < b),
                IntLe => V::Bool(a <= b),
                IntTruncDiv => V::Int(a / b),
                IntTruncMod => V::Int(a % b),
                IntFloorDiv | IntFloorMod => {
                    let (mut q, mut r) = (&a / &b, &a % &b);
                    if !r.is_zero() && r.is_negative() != b.is_negative() {
                        q -= 1;
                        r += &b;
                    }
                    V::Int(if op == IntFloorDiv { q } else { r })
                }
                _ => unreachable!(),
            }
        }
        (V::F64(a), None) => match op {
            F64Neg => V::F64(-a),
            F64Abs => V::F64(a.abs()),
            F64Sqrt => V::F64(a.sqrt()),
            F64Floor => V::F64(a.floor()),
            F64Ceil => V::F64(a.ceil()),
            F64Trunc => V::F64(a.trunc()),
            F64JsRound => V::F64(js_round(a)),
            F64IsNan => V::Bool(a.is_nan()),
            F64IsFinite => V::Bool(a.is_finite()),
            F64IsWhole => V::Bool(a.is_finite() && a.fract() == 0.0),
            F64ToInt => {
                if !a.is_finite() || a.fract() != 0.0 {
                    return fail(FailKind::NotWhole, "not a whole number");
                }
                V::Int(num_bigint::BigInt::from_f64_exact(a))
            }
            F64ToInt32 | F64ToUint32 => V::Bv(to_uint32(a) as u64),
            _ => unreachable!(),
        },
        (V::F64(a), Some(V::F64(b))) => match op {
            F64Add => V::F64(a + b),
            F64Sub => V::F64(a - b),
            F64Mul => V::F64(a * b),
            F64Div => V::F64(a / b),
            F64Rem => V::F64(a % b),
            F64Eq => V::Bool(a == b),
            F64Lt => V::Bool(a < b),
            F64Le => V::Bool(a <= b),
            F64Same => V::Bool(same(a, b)),
            F64JsMin => V::F64(js_min(a, b)),
            F64JsMax => V::F64(js_max(a, b)),
            _ => unreachable!(),
        },
        (V::Bv(a), b) => {
            let Type::Bv { bits, signed } = *operand else { unreachable!() };
            let num = |v: u64| bv_value(v, bits, signed);
            let keep = |v: u64| V::Bv(mask(v, bits));
            let Some(b) = b else {
                return Ok(match op {
                    BvNeg => keep(a.wrapping_neg()),
                    BvNot => keep(!a),
                    BvToInt => V::Int(num(a).into()),
                    BvToF64 => V::F64(num(a) as f64),
                    BvCast => {
                        let Type::Bv { bits: to, .. } = *result else { unreachable!() };
                        V::Bv(mask(num(a) as u64, to))
                    }
                    _ => unreachable!(),
                });
            };
            let V::Bv(b) = b else { unreachable!() };
            if matches!(op, BvDiv | BvRem) && b == 0 {
                return fail(FailKind::DivideByZero, "division by zero");
            }
            match op {
                BvAdd => keep(a.wrapping_add(b)),
                BvSub => keep(a.wrapping_sub(b)),
                BvMul => keep(a.wrapping_mul(b)),
                BvDiv => keep((num(a) / num(b)) as u64),
                BvRem => keep((num(a) % num(b)) as u64),
                BvAnd => V::Bv(a & b),
                BvOr => V::Bv(a | b),
                BvXor => V::Bv(a ^ b),
                BvShl => keep(if b >= bits as u64 { 0 } else { a << b }),
                // An arithmetic shift for signed values, since `num` carries the sign.
                BvShr => keep((num(a) >> b.min(127)) as u64),
                BvEq => V::Bool(a == b),
                BvLt => V::Bool(num(a) < num(b)),
                BvLe => V::Bool(num(a) <= num(b)),
                _ => unreachable!(),
            }
        }
        _ => unreachable!("type-checked"),
    })
}

trait FromF64Exact {
    fn from_f64_exact(x: f64) -> BigInt;
}
impl FromF64Exact for BigInt {
    fn from_f64_exact(x: f64) -> BigInt {
        num_traits::FromPrimitive::from_f64(x).expect("finite")
    }
}

/// Whether `v` lies in the input range `d`.
pub fn in_domain(d: &Domain, v: &Value) -> bool {
    match (d, v) {
        (Domain::F64Whole(lo, hi), Value::F64(x)) => {
            x.is_finite() && x.fract() == 0.0 && !same(*x, -0.0) && {
                let i = BigInt::from_f64_exact(*x);
                *lo <= i && i <= *hi
            }
        }
        (Domain::F64Range(lo, hi), Value::F64(x)) => lo <= x && x <= hi,
        (Domain::F64Any, Value::F64(_)) | (Domain::BoolAny, Value::Bool(_)) | (Domain::Unit, Value::Unit) => true,
        (Domain::IntRange(lo, hi), Value::Int(i)) => {
            lo.as_ref().is_none_or(|lo| lo <= i) && hi.as_ref().is_none_or(|hi| i <= hi)
        }
        (Domain::BvRange { lo, hi, bits, signed }, Value::Bv(b)) => {
            let n = BigInt::from(bv_value(*b, *bits, *signed));
            // A value of a wider type has bits here that would otherwise go unnoticed.
            mask(*b, *bits) == *b && *lo <= n && n <= *hi
        }
        (Domain::Array { elem, min, max, .. }, Value::Array(xs)) => {
            (*min..=*max).contains(&xs.len()) && xs.iter().all(|x| in_domain(elem, x))
        }
        (Domain::Record(ds), Value::Record(xs)) => ds.len() == xs.len() && ds.iter().zip(xs).all(|((_, d), x)| in_domain(d, x)),
        (Domain::Option(d, _), Value::Option(x)) => x.as_ref().is_none_or(|x| in_domain(d, x)),
        (Domain::Union(ds), Value::Union(i, x)) => ds.get(*i).is_some_and(|d| in_domain(&d.1, x)),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn javascript_rounding() {
        for (x, want) in [(0.5, 1.0), (-0.5, -0.0), (2.5, 3.0), (-2.5, -2.0), (0.49999999999999994, 0.0), (-0.2, -0.0), (4503599627370495.5, 4503599627370496.0)] {
            assert!(same(js_round(x), want), "{x}");
        }
        assert!(same(js_min(0.0, -0.0), -0.0) && same(js_max(-0.0, 0.0), 0.0));
        assert_eq!(to_uint32(-1.0), u32::MAX);
        assert_eq!(to_uint32(4294967297.9), 1);
    }

    #[test]
    fn a_record_with_too_few_fields_is_not_in_the_range() {
        let digit = || Domain::IntRange(Some(0.into()), Some(9.into()));
        let two = Domain::Record(vec![("x".into(), digit()), ("y".into(), digit())]);
        let record = |n: usize| Value::Record(vec![Value::Int(1.into()); n]);
        assert_eq!([1, 2, 3].map(|n| in_domain(&two, &record(n))), [false, true, false]);
    }

    #[test]
    fn division_signs() {
        let int = |op, a: i32, b: i32| apply_op(op, &Type::Int, &Type::Int, vec![Value::Int(a.into()), Value::Int(b.into())]);
        for (a, b, fd, fm, td, tm) in [(7, -2, -4, -1, -3, 1), (-7, 2, -4, 1, -3, -1), (-7, -2, 3, -1, 3, -1), (6, 3, 2, 0, 2, 0)] {
            assert_eq!(int(Op::IntFloorDiv, a, b), Ok(Value::Int(fd.into())));
            assert_eq!(int(Op::IntFloorMod, a, b), Ok(Value::Int(fm.into())));
            assert_eq!(int(Op::IntTruncDiv, a, b), Ok(Value::Int(td.into())));
            assert_eq!(int(Op::IntTruncMod, a, b), Ok(Value::Int(tm.into())));
        }
        assert_eq!(int(Op::IntFloorDiv, 1, 0), Err(FailKind::DivideByZero));
    }

    #[test]
    fn fixed_width_edges() {
        let i8_ = Type::Bv { bits: 8, signed: true };
        let u8_ = Type::Bv { bits: 8, signed: false };
        let go = |op, t: &Type, a: u64, b: u64| apply_op(op, t, t, vec![Value::Bv(a), Value::Bv(b)]);
        assert_eq!(go(Op::BvDiv, &i8_, 0x80, 0xff), Ok(Value::Bv(0x80)));
        assert_eq!(go(Op::BvShr, &i8_, 0x80, 200), Ok(Value::Bv(0xff)));
        assert_eq!(go(Op::BvShr, &u8_, 0x80, 200), Ok(Value::Bv(0)));
        assert_eq!(go(Op::BvAdd, &u8_, 200, 100), Ok(Value::Bv(44)));
    }
}
