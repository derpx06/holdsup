//! Every operator, in both encodings, against the interpreter.
//!
//! For operands `a`, `b` with true result `r`:
//! * "`x = a`, `y = b` and `x op y` is `r`" must be satisfiable in both encodings. If it isn't, that encoding can prove
//!   something false.
//! * "... and `x op y` is not `r`" must be unsatisfiable in the exact encoding, or its counterexamples aren't real.

use num_bigint::BigInt;
use smt::{F64Range, Pool, Range, T, arith, bits};
use std::io::Write;
use std::process::{Command, Stdio};
use vir::{Op, Type, bv_value};
use vir_interp::{Value, apply_op, same};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn pick<'a, V>(&mut self, xs: &'a [V]) -> &'a V {
        &xs[self.next() as usize % xs.len()]
    }
}

fn z3() -> String {
    std::env::var("HOLDSUP_Z3").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../.tools/bin/z3").into())
}

const FLOATS: &[f64] = &[
    0.0, -0.0, 1.0, -1.0, 0.5, -0.5, 1.5, 2.5, -2.5, 3.0, -7.0, 100.0, 0.1, 0.49999999999999994, -0.2, 1e16, 9007199254740991.0, 9007199254740992.0,
    -9007199254740994.0, 4503599627370497.5, 4294967296.5, -2147483649.0, 4294967295.0, 1e300, -1e300, f64::MAX, 1.6546173026501096e308, -1.1234567890123457e308, f64::MIN_POSITIVE, 5e-324, -5e-324,
    f64::NAN, f64::INFINITY, f64::NEG_INFINITY,
];
const INTS: &[i64] = &[0, 1, -1, 2, -2, 3, 7, -7, 10, 100, -128, 127, 255, 65536, 2147483647, -2147483648, 9007199254740993, -9007199254740993];

/// A range that holds `x` and, half of the time, not much more.
fn float_range(rng: &mut Rng, x: f64) -> F64Range {
    if x.is_nan() || rng.next().is_multiple_of(3) {
        return F64Range::ANY;
    }
    let other = *rng.pick(FLOATS);
    let other = if other.is_nan() { x } else { other };
    let whole = |v: f64| v.is_finite() && v.fract() == 0.0;
    F64Range {
        lo: x.min(other) + 0.0,
        hi: x.max(other) + 0.0,
        nan: rng.next().is_multiple_of(4),
        whole: whole(x) && whole(other) && rng.next().is_multiple_of(2),
        neg_zero: same(x, -0.0),
    }
}

fn symbol(p: &mut Pool, rng: &mut Rng, name: &str, v: &Value, ty: &Type) -> T {
    let r = match (v, ty) {
        (Value::F64(x), _) => Range::F64(float_range(rng, *x)),
        (Value::Int(i), _) => {
            let o = BigInt::from(*rng.pick(INTS));
            Range::Int(Some(i.min(&o).clone()), Some(i.max(&o).clone()))
        }
        (Value::Bv(b), Type::Bv { bits, signed }) => {
            let i = BigInt::from(bv_value(*b, *bits, *signed));
            let o = BigInt::from(bv_value(rng.next(), *bits, *signed));
            Range::Int(Some(i.clone().min(o.clone())), Some(i.max(o)))
        }
        _ => Range::Bool,
    };
    p.sym(name, ty.clone(), r)
}

struct Case {
    label: String,
    want_sat: bool,
    script: String,
}

/// One case where the operands are unknowns, and one each where only one of them is and the other is written in the program.
#[allow(clippy::too_many_arguments)]
fn cases(op: Op, operand: &Type, second: Option<&Type>, result: &Type, a: Value, b: Option<Value>, rng: &mut Rng, out: &mut Vec<Case>) {
    for known in if b.is_some() { 0..3 } else { 0..1 } {
        case(op, operand, second, result, a.clone(), b.clone(), known, rng, out);
    }
}

#[allow(clippy::too_many_arguments)]
fn case(op: Op, operand: &Type, second: Option<&Type>, result: &Type, a: Value, b: Option<Value>, known: usize, rng: &mut Rng, out: &mut Vec<Case>) {
    let vals: Vec<Value> = std::iter::once(a.clone()).chain(b.clone()).collect();
    let Ok(want) = apply_op(op, operand, result, vals.clone()) else { return };
    // The exact encoding keeps integers in 62 bits, so its answers there are compared only when it applies.
    let mut p = Pool::new();
    let mut args = vec![if known == 1 { p.constant(&a, operand) } else { symbol(&mut p, rng, "x", &a, operand) }];
    if let (Some(b), Some(ty)) = (&b, second) {
        args.push(if known == 2 { p.constant(b, ty) } else { symbol(&mut p, rng, "y", b, ty) });
    }
    let mut facts = Vec::new();
    for (&t, v) in args.iter().zip(&vals) {
        let ty = p.ty(t).clone();
        let c = p.constant(v, &ty);
        facts.push(p.same(t, c));
    }
    let r = p.op(op, &args, result);
    let w = p.constant(&want, result);
    let equal = p.same(r, w);
    let differs = p.not(equal);
    let label = format!("{op:?} {vals:?} = {want:?}, ranges {:?}", args.iter().map(|&a| p.range(a).clone()).collect::<Vec<_>>());
    for (fact, want_sat) in [(equal, true), (differs, false)] {
        let mut all = facts.clone();
        all.push(fact);
        let goal = p.and(&all);
        if let Some(b) = p.as_bool(goal) {
            assert_eq!(b, want_sat, "folded wrongly: {label}");
            continue;
        }
        if want_sat && let Some(s) = arith::script(&p, goal) {
            out.push(Case { label: format!("arith {label}"), want_sat, script: s.text });
        }
        if let Some(s) = bits::script(&p, goal) {
            out.push(Case { label: format!("bits {label}"), want_sat, script: s.text });
        }
    }
}

fn run(cases: &[Case]) -> (usize, Vec<String>) {
    let mut text = String::from("(set-option :timeout 1500)\n(set-option :pp.decimal true)\n(set-option :pp.decimal_precision 40)\n");
    for c in cases {
        text.push_str("(push 1)\n");
        text.extend(c.script.lines().filter(|l| !l.starts_with("(set-option")).flat_map(|l| [l, "\n"]));
        text.push_str("(check-sat)\n(pop 1)\n");
    }
    let mut child = Command::new(z3()).args(["-in", "-smt2", "-memory:1500"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("z3");
    let mut stdin = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || stdin.write_all(text.as_bytes()));
    let out = child.wait_with_output().unwrap();
    let _ = writer.join();
    let out = String::from_utf8_lossy(&out.stdout).into_owned();
    let answers: Vec<&str> = out.lines().collect();
    assert_eq!(answers.len(), cases.len(), "unexpected solver output:\n{}", answers.iter().filter(|a| a.contains("error")).take(5).cloned().collect::<Vec<_>>().join("\n"));
    let mut unknown = 0;
    let mut wrong = Vec::new();
    for (a, c) in answers.iter().zip(cases) {
        match *a {
            "unknown" | "timeout" => unknown += 1,
            a if (a == "sat") == c.want_sat => {}
            a => wrong.push(format!("{a}: {}", c.label)),
        }
    }
    (unknown, wrong)
}

/// Runs the batches a few at a time and reports what was undecided as well as what was wrong.
fn verdict(cases: Vec<Case>) {
    let n = cases.len();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let chunks: Vec<&[Case]> = cases.chunks(150).collect();
    let results = std::sync::Mutex::new((0, Vec::new()));
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                while let Some(c) = chunks.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    let (u, w) = run(c);
                    let mut r = results.lock().unwrap();
                    r.0 += u;
                    r.1.extend(w);
                }
            });
        }
    });
    let (unknown, wrong) = results.into_inner().unwrap();
    println!("{n} checks, {unknown} undecided, {} wrong", wrong.len());
    assert!(wrong.is_empty(), "{} wrong of {n}:\n{}", wrong.len(), wrong.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
    assert!(unknown * 5 < n, "{unknown} of {n} undecided");
}

fn rounds() -> usize {
    std::env::var("HOLDSUP_ROUNDS").ok().and_then(|s| s.parse().ok()).unwrap_or(1)
}

#[test]
fn float_operators() {
    use Op::*;
    let mut rng = Rng(0x9e3779b97f4a7c15 ^ rounds() as u64);
    let mut out = Vec::new();
    for _ in 0..rounds() {
        for op in [F64Add, F64Sub, F64Mul, F64Div, F64Rem, F64JsMin, F64JsMax] {
            for _ in 0..90 {
                let (a, b) = (*rng.pick(FLOATS), *rng.pick(FLOATS));
                cases(op, &Type::F64, Some(&Type::F64), &Type::F64, Value::F64(a), Some(Value::F64(b)), &mut rng, &mut out);
            }
        }
        for op in [F64Eq, F64Lt, F64Le, F64Same] {
            for _ in 0..90 {
                let (a, b) = (*rng.pick(FLOATS), *rng.pick(FLOATS));
                cases(op, &Type::F64, Some(&Type::F64), &Type::Bool, Value::F64(a), Some(Value::F64(b)), &mut rng, &mut out);
            }
        }
        for &x in FLOATS {
            for op in [F64Neg, F64Abs, F64Sqrt, F64Floor, F64Ceil, F64Trunc, F64JsRound] {
                cases(op, &Type::F64, None, &Type::F64, Value::F64(x), None, &mut rng, &mut out);
            }
            for op in [F64IsNan, F64IsFinite, F64IsWhole] {
                cases(op, &Type::F64, None, &Type::Bool, Value::F64(x), None, &mut rng, &mut out);
            }
            cases(F64ToInt, &Type::F64, None, &Type::Int, Value::F64(x), None, &mut rng, &mut out);
            cases(F64ToInt32, &Type::F64, None, &Type::Bv { bits: 32, signed: true }, Value::F64(x), None, &mut rng, &mut out);
            cases(F64ToUint32, &Type::F64, None, &Type::Bv { bits: 32, signed: false }, Value::F64(x), None, &mut rng, &mut out);
        }
    }
    verdict(out);
}

const SPECIAL: &[f64] = &[0.0, -0.0, 1.0, -1.0, 2.5, f64::MAX, -f64::MAX, 1.6546173026501096e308, 5e-324, -5e-324, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];

/// Every pair of the values that have rules of their own, so that none is left to chance.
#[test]
fn special_floats() {
    use Op::*;
    let mut rng = Rng(0x2545f4914f6cdd1d ^ rounds() as u64);
    let mut out = Vec::new();
    for op in [F64Add, F64Sub, F64Mul, F64Div, F64Rem, F64JsMin, F64JsMax, F64Eq, F64Lt, F64Le, F64Same] {
        let result = if matches!(op, F64Eq | F64Lt | F64Le | F64Same) { Type::Bool } else { Type::F64 };
        for &a in SPECIAL {
            for &b in SPECIAL {
                cases(op, &Type::F64, Some(&Type::F64), &result, Value::F64(a), Some(Value::F64(b)), &mut rng, &mut out);
            }
        }
    }
    verdict(out);
}

/// Whole numbers of every size, up to the largest doubles. Their quotient can be too small for the usual rule about rounding.
#[test]
fn whole_operands() {
    use Op::*;
    let mut rng = Rng(0xd1b54a32d192ed03 ^ rounds() as u64);
    let mut out = Vec::new();
    for i in 0..rounds() * 400 {
        // One in four is close to the end, where a quotient gets that small.
        let mut whole = |near: bool| {
            let power = if near { 1020 + rng.next() % 4 } else { rng.next() % 1024 };
            let x = f64::from_bits((power + 1023) << 52 | rng.next() >> 12).trunc();
            if rng.next().is_multiple_of(2) { x } else { -x }
        };
        let (a, b) = if i % 4 == 0 { ((i % 7 + 1) as f64, whole(true)) } else { (whole(false), whole(i % 4 == 1)) };
        for op in [F64Add, F64Sub, F64Mul, F64Div, F64Rem] {
            let mut p = Pool::new();
            let args = [("x", a), ("y", b)].map(|(n, v)| p.sym(n, Type::F64, Range::F64(F64Range { lo: v.min(1.0), hi: v.max(1.0), nan: false, whole: true, neg_zero: false })));
            let Ok(Value::F64(r)) = apply_op(op, &Type::F64, &Type::F64, vec![Value::F64(a), Value::F64(b)]) else { unreachable!() };
            let result = p.op(op, &args, &Type::F64);
            let facts = [(args[0], a), (args[1], b), (result, r)].map(|(t, v)| {
                let v = p.f64(v);
                p.same(t, v)
            });
            let goal = p.and(&facts);
            let label = format!("{op:?} {a:e} {b:e} = {r:e}");
            if let Some(known) = p.as_bool(goal) {
                assert!(known, "folded wrongly: {label}");
                continue;
            }
            out.extend(arith::script(&p, goal).map(|s| Case { label: format!("arith {label}"), want_sat: true, script: s.text }));
            out.extend(bits::script(&p, goal).map(|s| Case { label: format!("bits {label}"), want_sat: true, script: s.text }));
        }
    }
    verdict(out);
}

/// `c ? x : y` is the one that `c` says, whatever the two are.
#[test]
fn float_choices() {
    let mut rng = Rng(0x9fb21c651e98df25 ^ rounds() as u64);
    let mut out = Vec::new();
    for &a in SPECIAL {
        for &b in SPECIAL {
            for first in [true, false] {
                let mut p = Pool::new();
                let c = symbol(&mut p, &mut rng, "c", &Value::Bool(first), &Type::Bool);
                let (x, y) = (symbol(&mut p, &mut rng, "x", &Value::F64(a), &Type::F64), symbol(&mut p, &mut rng, "y", &Value::F64(b), &Type::F64));
                let mut facts = vec![if first { c } else { p.not(c) }];
                for (t, v) in [(x, a), (y, b)] {
                    let v = p.f64(v);
                    facts.push(p.same(t, v));
                }
                let r = p.ite(c, x, y);
                let want = p.f64(if first { a } else { b });
                facts.push(p.same(r, want));
                let goal = p.and(&facts);
                let label = format!("{first} ? {a} : {b}");
                if let Some(known) = p.as_bool(goal) {
                    assert!(known, "folded wrongly: {label}");
                    continue;
                }
                out.extend(arith::script(&p, goal).map(|s| Case { label: format!("arith {label}"), want_sat: true, script: s.text }));
                out.extend(bits::script(&p, goal).map(|s| Case { label: format!("bits {label}"), want_sat: true, script: s.text }));
            }
        }
    }
    verdict(out);
}

#[test]
fn integer_operators() {
    use Op::*;
    let mut rng = Rng(0xd1b54a32d192ed03 ^ rounds() as u64);
    let mut out = Vec::new();
    for _ in 0..rounds() {
        for op in [IntAdd, IntSub, IntMul, IntFloorDiv, IntFloorMod, IntTruncDiv, IntTruncMod] {
            for _ in 0..60 {
                let (a, b) = (*rng.pick(INTS), *rng.pick(INTS));
                cases(op, &Type::Int, Some(&Type::Int), &Type::Int, Value::Int(a.into()), Some(Value::Int(b.into())), &mut rng, &mut out);
            }
        }
        for op in [IntLt, IntLe] {
            for _ in 0..40 {
                let (a, b) = (*rng.pick(INTS), *rng.pick(INTS));
                cases(op, &Type::Int, Some(&Type::Int), &Type::Bool, Value::Int(a.into()), Some(Value::Int(b.into())), &mut rng, &mut out);
            }
        }
        for &a in INTS {
            cases(IntNeg, &Type::Int, None, &Type::Int, Value::Int(a.into()), None, &mut rng, &mut out);
            cases(IntToF64, &Type::Int, None, &Type::F64, Value::Int(a.into()), None, &mut rng, &mut out);
        }
        for bits in [8, 32, 64] {
            for signed in [true, false] {
                let ty = Type::Bv { bits, signed };
                let count = Type::Bv { bits, signed: false };
                let num = |rng: &mut Rng| Value::Bv(vir::mask(if rng.next().is_multiple_of(2) { *rng.pick(INTS) as u64 } else { rng.next() }, bits));
                for op in [BvAdd, BvSub, BvMul, BvDiv, BvRem, BvAnd, BvOr, BvXor] {
                    for _ in 0..12 {
                        let (a, b) = (num(&mut rng), num(&mut rng));
                        cases(op, &ty, Some(&ty), &ty, a, Some(b), &mut rng, &mut out);
                    }
                }
                for op in [BvShl, BvShr] {
                    for _ in 0..12 {
                        let k = Value::Bv(rng.next() % (bits as u64 + 3));
                        let a = num(&mut rng);
                        cases(op, &ty, Some(&count), &ty, a, Some(k), &mut rng, &mut out);
                    }
                }
                for op in [BvLt, BvLe] {
                    for _ in 0..12 {
                        let (a, b) = (num(&mut rng), num(&mut rng));
                        cases(op, &ty, Some(&ty), &Type::Bool, a, Some(b), &mut rng, &mut out);
                    }
                }
                for _ in 0..12 {
                    for op in [BvNeg, BvNot] {
                        let a = num(&mut rng);
                        cases(op, &ty, None, &ty, a, None, &mut rng, &mut out);
                    }
                    let a = num(&mut rng);
                    cases(BvToF64, &ty, None, &Type::F64, a.clone(), None, &mut rng, &mut out);
                    cases(BvToInt, &ty, None, &Type::Int, a.clone(), None, &mut rng, &mut out);
                    let to = Type::Bv { bits: *rng.pick(&[8, 16, 32, 64]), signed: rng.next().is_multiple_of(2) };
                    cases(BvCast, &ty, None, &to, a, None, &mut rng, &mut out);
                }
            }
        }
    }
    verdict(out);
}

/// Formulas of several operators. What the encoding says about one result must also fit with what it says about the others.
#[test]
fn float_formulas() {
    use Op::*;
    let mut rng = Rng(0xa0761d6478bd642f ^ rounds() as u64);
    let mut out = Vec::new();
    for _ in 0..rounds() * 1500 {
        let mut p = Pool::new();
        let mut known: Vec<(T, f64)> = Vec::new();
        let mut facts = Vec::new();
        for name in ["x", "y", "z"] {
            // Often the same value twice, or a neighbour, where cancelling and rounding are at their worst.
            let v = match (rng.next() % 4, known.last()) {
                (0, Some(k)) => k.1,
                (1, Some(k)) if k.1.is_finite() => f64::from_bits(k.1.to_bits() ^ 1),
                (2, _) => (rng.next() % 2001) as f64 / 8.0 - 125.0,
                _ => *rng.pick(FLOATS),
            };
            let t = symbol(&mut p, &mut rng, name, &Value::F64(v), &Type::F64);
            let c = p.f64(v);
            facts.push(p.same(t, c));
            known.push((t, v));
        }
        for _ in 0..5 {
            let op = *rng.pick(&[F64Add, F64Sub, F64Sub, F64Mul, F64Div, F64Div]);
            let (a, b) = (*rng.pick(&known), *rng.pick(&known));
            let Ok(Value::F64(v)) = apply_op(op, &Type::F64, &Type::F64, vec![Value::F64(a.1), Value::F64(b.1)]) else { unreachable!() };
            known.push((p.op(op, &[a.0, b.0], &Type::F64), v));
        }
        let mut truths = Vec::new();
        for _ in 0..5 {
            let op = *rng.pick(&[F64Lt, F64Le, F64Eq, F64Same]);
            let (a, b) = (*rng.pick(&known), *rng.pick(&known));
            let Ok(Value::Bool(v)) = apply_op(op, &Type::F64, &Type::Bool, vec![Value::F64(a.1), Value::F64(b.1)]) else { unreachable!() };
            let t = p.op(op, &[a.0, b.0], &Type::Bool);
            truths.push(if v { t } else { p.not(t) });
        }
        // The last results have to be allowed to be what they are, too.
        for &(t, v) in &known[5..] {
            let c = p.f64(v);
            truths.push(p.same(t, c));
        }
        let goal = p.and(&[facts, truths].concat());
        let label = format!("{:?}", known.iter().map(|k| k.1).collect::<Vec<_>>());
        match p.as_bool(goal) {
            Some(true) => {}
            Some(false) => panic!("folded wrongly: {label}"),
            None => {
                if let Some(s) = arith::script(&p, goal) {
                    out.push(Case { label: format!("arith {label}"), want_sat: true, script: s.text });
                }
                if let Some(s) = bits::script(&p, goal) {
                    out.push(Case { label: format!("bits {label}"), want_sat: true, script: s.text });
                }
            }
        }
    }
    verdict(out);
}

/// A program never gets to some places with some inputs, such as an index made from 0.5, or a division by 0 after a check. The solver
/// still sees what is written there, with values that no range speaks for. Whatever the encoding says about them must not rule
/// out the input: each comparison only has to be equal to something that is free, so there always is an answer.
#[test]
fn places_that_no_input_gets_to() {
    use Op::*;
    let mut rng = Rng(0x8ebc6af09c88c6e3 ^ rounds() as u64);
    let mut out = Vec::new();
    for round in 0..rounds() * 6000 {
        let mut p = Pool::new();
        let (mut floats, mut ints, mut goal, mut label) = (Vec::new(), Vec::new(), Vec::new(), String::new());
        for name in ["x", "y", "z", "i", "j"] {
            let v = match name {
                "i" | "j" => Value::Int((*rng.pick(&INTS[..8])).into()),
                // No huge ones, on which the solver works for minutes.
                _ => Value::F64(*rng.pick(&[0.0, 0.0, 0.0, 0.5, 0.5, 0.75, -0.5, -0.0, 1.0, 2.0, 100.0, f64::NAN, f64::INFINITY])),
            };
            let ty = if matches!(v, Value::Int(_)) { Type::Int } else { Type::F64 };
            let t = symbol(&mut p, &mut rng, name, &v, &ty);
            let c = p.constant(&v, &ty);
            goal.push(p.same(t, c));
            if ty == Type::Int { ints.push(t) } else { floats.push(t) }
            label += &format!("{name} = {v:?} {:?}, ", p.range(t));
        }
        for n in 0..4 {
            // Mostly with what was just made.
            let last = *floats.last().unwrap();
            let (a, b) = (*rng.pick(&floats), if rng.next().is_multiple_of(4) { *rng.pick(&floats) } else { last });
            let (i, j) = (*rng.pick(&ints), *rng.pick(&ints));
            let (t, text) = match rng.next() % 4 {
                0 => {
                    let t = p.op(F64ToInt, &[*rng.pick(&floats)], &Type::Int);
                    ints.push(t);
                    (p.op(IntToF64, &[t], &Type::F64), "f(i(..))".into())
                }
                1 => {
                    let op = *rng.pick(&[IntAdd, IntMul, IntFloorDiv, IntFloorMod, IntTruncDiv, IntTruncMod]);
                    let t = p.op(op, &[i, j], &Type::Int);
                    ints.push(t);
                    (p.op(IntToF64, &[t], &Type::F64), format!("f({op:?} {i:?} {j:?})"))
                }
                2 => {
                    let op = *rng.pick(&[F64Sqrt, F64Abs, F64Floor, F64Ceil, F64Trunc, F64JsRound]);
                    (p.op(op, &[a], &Type::F64), format!("{op:?} {a:?}"))
                }
                _ => {
                    let op = *rng.pick(&[F64Add, F64Sub, F64Mul, F64Div, F64Div, F64Div, F64Rem, F64JsMin, F64JsMax]);
                    (p.op(op, &[a, b], &Type::F64), format!("{op:?} {a:?} {b:?}"))
                }
            };
            label += &format!("{t:?} = {text}, ");
            floats.push(t);
            let op = *rng.pick(&[F64Lt, F64Le, F64Eq, F64Same]);
            let truth = p.op(op, &[t, *rng.pick(&floats)], &Type::Bool);
            let free = p.sym(&format!("free{n}"), Type::Bool, Range::Bool);
            goal.push(p.same(free, truth));
        }
        let goal = p.and(&goal);
        assert!(p.as_bool(goal) != Some(false), "folded wrongly, round {round}: {label}");
        // The other encoding states nothing but the ranges of inputs.
        out.extend(arith::script(&p, goal).map(|s| Case { label: format!("arith {label}"), want_sat: true, script: s.text }));
    }
    verdict(out);
}
