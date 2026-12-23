//! Simplifying a question must not change for which values it holds.

use smt::solve::{Answer, Second, Solver};
use smt::{F64Range, Node, Pool, Range, T, known::simplify};
use std::collections::HashMap;
use std::time::Duration;
use vir::{Op, Type};
use vir_interp::{Value, apply_op, same};

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) as usize % n
    }
}

const FLOATS: &[f64] = &[0.0, -0.0, 1.0, 2.0, -1.0, 0.5, 3.0, 9007199254740992.0, 1e300, 5e-324, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];

fn eval(p: &Pool, t: T, env: &HashMap<String, Value>) -> Value {
    let truth = |t: &T| eval(p, *t, env) == Value::Bool(true);
    match p.node(t) {
        Node::Sym(n) => env[n].clone(),
        Node::Not(a) => Value::Bool(!truth(a)),
        Node::And(xs) => Value::Bool(xs.iter().all(truth)),
        Node::Or(xs) => Value::Bool(xs.iter().any(truth)),
        Node::Ite(c, a, b) => eval(p, if truth(c) { *a } else { *b }, env),
        Node::Same(a, b) => Value::Bool(match (eval(p, *a, env), eval(p, *b, env)) {
            (Value::F64(x), Value::F64(y)) => same(x, y),
            (x, y) => x == y,
        }),
        Node::Op(op, xs) => apply_op(*op, p.ty(xs[0]), p.ty(t), xs.iter().map(|x| eval(p, *x, env)).collect()).expect("only total operators are used here"),
        _ => p.as_const(t).unwrap(),
    }
}

fn float(p: &mut Pool, r: &mut Rng, depth: usize) -> T {
    use Op::*;
    match r.below(if depth == 0 { 4 } else { 9 }) {
        0 => p.f64(FLOATS[r.below(FLOATS.len())]),
        1 | 2 => p.sym(["x", "y"][r.below(2)], Type::F64, Range::F64(F64Range::ANY)),
        3 => {
            let n = int(p, r, 0);
            p.op(IntToF64, &[n], &Type::F64)
        }
        4 => {
            let (c, a, b) = (truth(p, r, depth - 1), float(p, r, depth - 1), float(p, r, depth - 1));
            p.ite(c, a, b)
        }
        _ => {
            let (a, b) = (float(p, r, depth - 1), float(p, r, depth - 1));
            p.op([F64Add, F64Sub, F64Mul, F64Div, F64JsMin][r.below(5)], &[a, b], &Type::F64)
        }
    }
}

fn int(p: &mut Pool, r: &mut Rng, depth: usize) -> T {
    match r.below(if depth == 0 { 3 } else { 5 }) {
        0 => p.int(r.below(4) as i64 - 1),
        1 | 2 => p.sym(["n", "m"][r.below(2)], Type::Int, Range::Int(Some((-1).into()), Some(3.into()))),
        3 => {
            let (c, a, b) = (truth(p, r, depth - 1), int(p, r, depth - 1), int(p, r, depth - 1));
            p.ite(c, a, b)
        }
        _ => {
            let (a, b) = (int(p, r, depth - 1), int(p, r, depth - 1));
            p.op([Op::IntAdd, Op::IntSub, Op::IntMul][r.below(3)], &[a, b], &Type::Int)
        }
    }
}

fn truth(p: &mut Pool, r: &mut Rng, depth: usize) -> T {
    use Op::*;
    match r.below(if depth == 0 { 6 } else { 10 }) {
        0 => p.sym(["b", "c"][r.below(2)], Type::Bool, Range::Bool),
        k @ 1..4 => {
            let (a, b) = (float(p, r, depth.saturating_sub(1)), float(p, r, 0));
            p.op(if k == 1 { F64Eq } else { [F64Eq, F64Same, F64Lt, F64Le][r.below(4)] }, &[a, b], &Type::Bool)
        }
        4 | 5 => {
            let (a, b) = (int(p, r, depth.saturating_sub(1)), int(p, r, 0));
            p.op([IntEq, IntEq, IntLt, IntLe][r.below(4)], &[a, b], &Type::Bool)
        }
        6 => {
            let a = truth(p, r, depth - 1);
            p.not(a)
        }
        k => {
            let xs: Vec<T> = (0..2 + r.below(3)).map(|_| truth(p, r, depth - 1)).collect();
            if k == 7 { p.or(&xs) } else { p.and(&xs) }
        }
    }
}

#[test]
fn a_simpler_question_holds_for_the_same_values() {
    let mut r = Rng(0x9E37_79B9_7F4A_7C15);
    let (mut held, mut simpler) = (0, 0);
    for _ in 0..30_000 {
        let mut p = Pool::new();
        let xs: Vec<T> = (0..2 + r.below(4)).map(|_| truth(&mut p, &mut r, 3)).collect();
        let q = p.and(&xs);
        let (p2, q2) = simplify(&p, q);
        simpler += usize::from(p2.reachable(&[q2]).len() < p.reachable(&[q]).len());
        for _ in 0..60 {
            let mut env = HashMap::new();
            for n in ["x", "y"] {
                env.insert(n.to_owned(), Value::F64(FLOATS[r.below(FLOATS.len())]));
            }
            for n in ["n", "m"] {
                env.insert(n.to_owned(), Value::Int((r.below(5) as i64 - 1).into()));
            }
            for n in ["b", "c"] {
                env.insert(n.to_owned(), Value::Bool(r.below(2) == 0));
            }
            let (a, b) = (eval(&p, q, &env), eval(&p2, q2, &env));
            held += usize::from(a == Value::Bool(true));
            assert_eq!(a, b, "for {env:?}, {q:?} of\n{p}\n is not {q2:?} of\n{p2}", p = show(&p, q), p2 = show(&p2, q2));
        }
    }
    println!("{simpler} simpler, held {held} times");
    assert!(simpler > 3_000 && held > 20_000, "the test says too little: {simpler} {held}");
}

fn show(p: &Pool, t: T) -> String {
    p.reachable(&[t]).iter().map(|&t| format!("{t:?} = {:?}\n", p.node(t))).collect()
}

#[test]
fn a_known_length_is_used_everywhere() {
    let mut p = Pool::new();
    let n = p.sym("n", Type::Int, Range::Int(Some(0.into()), Some(5.into())));
    let x = p.sym("x", Type::F64, Range::F64(F64Range::ANY));
    let (len, one, zero) = (p.op(Op::IntToF64, &[n], &Type::F64), p.f64(1.0), p.f64(0.0));
    let only_one = p.op(Op::F64Eq, &[len, one], &Type::Bool);
    let sum = p.op(Op::F64Add, &[zero, x], &Type::F64);
    let mean = p.op(Op::F64Div, &[sum, len], &Type::F64);
    // `mean !== x`, but NaN is not equal to itself.
    let (equal, number) = (p.op(Op::F64Eq, &[mean, x], &Type::Bool), p.op(Op::F64Eq, &[x, x], &Type::Bool));
    let wrong = p.not(equal);
    let q = p.and(&[only_one, wrong, number]);
    let (p2, q2) = simplify(&p, q);
    assert_eq!(p2.as_bool(q2), Some(false), "{}", show(&p2, q2));

    // A second solver has to see the question as it was. This one can't even start, so nothing may count as proven.
    let answer = |second| Solver { z3: "/nowhere/z3".into(), memory_mb: 512, dump: None, cache: None, second }.check(&p, q, Duration::from_secs(1), &mut |_| true);
    assert!(matches!(answer(None), Answer::Unsat(_)));
    assert!(matches!(answer(Some(Second { cvc5: "/nowhere/cvc5".into(), cache: None })), Answer::Unknown(_)));
}
