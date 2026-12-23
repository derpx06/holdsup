//! Uses what a question already says in the rest of it: in `n = 1 and f(n) > 2`, `f(1)` is often much simpler than `f(n)`.

use crate::range::{Range, SAFE};
use crate::{Node, Pool, T};
use std::collections::HashMap;
use vir::{Op, Type};
use vir_interp::Value;

/// A question that holds for exactly the same values, in a pool of its own.
pub fn simplify(pool: &Pool, condition: T) -> (Pool, T) {
    let (mut p, mut c) = rewrite(pool, &[condition], &HashMap::new(), Pool::new());
    // One step can turn more of the question into plain facts.
    for _ in 0..4 {
        let before = p.len();
        let (next, d) = step(&mut p, c[0]);
        let same = next.len() == before;
        (p, c) = (next, vec![d]);
        if same {
            break;
        }
    }
    (p, c[0])
}

/// Goes through the parts of the question in one order. Each is rewritten only with what the ones before it say, and those stay
/// in the question. A part must never be used to simplify itself away, also not through another part.
fn step(p: &mut Pool, condition: T) -> (Pool, T) {
    let (mut parts, mut todo) = (Vec::new(), vec![condition]);
    while let Some(x) = todo.pop() {
        match p.node(x).clone() {
            Node::And(xs) => todo.extend(xs),
            Node::Not(y) if matches!(p.node(y), Node::Or(_)) => {
                // None of these holds.
                let Node::Or(xs) = p.node(y).clone() else { unreachable!() };
                todo.extend(xs.into_iter().map(|x| p.not(x)));
            }
            _ => parts.push(x),
        }
    }
    let p = &*p;
    // What was built first is usually small and about the inputs. A choice says little about anything else.
    parts.sort_by_key(|&x| match *p.node(x) {
        Node::Or(_) => (true, x),
        Node::Not(y) => (false, y),
        _ => (false, x),
    });
    parts.dedup();

    let mut known: HashMap<T, Value> = HashMap::new();
    let (mut q, mut new) = (Pool::new(), Vec::new());
    // ponytail: only the first parts are used one by one, since each costs a pass over what it consists of.
    let (first, rest) = parts.split_at(parts.len().min(64));
    for group in first.chunks(1).chain([rest]) {
        let done;
        (q, done) = rewrite(p, group, &known, q);
        new.extend(done);
        for &x in group {
            let (t, v) = value(p, x).unwrap_or(match *p.node(x) {
                Node::Not(y) => (y, Value::Bool(false)),
                _ => (x, Value::Bool(true)),
            });
            known.entry(t).or_insert(v);
        }
    }
    let all = q.and(&new);
    (q, all)
}

/// If `x` says that a term has one certain value: that term and the value.
fn value(p: &Pool, x: T) -> Option<(T, Value)> {
    let (a, b, by_number) = match p.node(x) {
        Node::Same(a, b) => (*a, *b, false),
        Node::Op(Op::F64Eq, xs) => (xs[0], xs[1], true),
        _ => return None,
    };
    let (t, v) = match (p.as_const(a), p.as_const(b)) {
        (None, Some(v)) => (a, v),
        (Some(v), None) => (b, v),
        _ => return None,
    };
    let Value::F64(f) = v else { return Some((t, v)) };
    // `x == 0` is also true for `-0`.
    if by_number && (f == 0.0 || f.is_nan()) {
        return None;
    }
    // Every integer up to 2^53 has a double of its own.
    if let Node::Op(Op::IntToF64, xs) = p.node(t)
        && let Range::Int(Some(lo), Some(hi)) = p.range(xs[0])
        && f.fract() == 0.0
        && f.abs() <= SAFE
        && [lo, hi].iter().all(|b| **b >= (-SAFE as i64).into() && **b <= (SAFE as i64).into())
    {
        return Some((xs[0], Value::Int((f as i64).into())));
    }
    Some((t, v))
}

/// Builds `roots` again in the pool `q`, with the values that are known.
fn rewrite(p: &Pool, roots: &[T], known: &HashMap<T, Value>, mut q: Pool) -> (Pool, Vec<T>) {
    let mut new: HashMap<T, T> = HashMap::new();
    for t in p.reachable(roots) {
        let ty: &Type = p.ty(t);
        let get = |xs: &[T]| xs.iter().map(|x| new[x]).collect::<Vec<_>>();
        let n = if let Some(v) = known.get(&t) {
            q.constant(v, ty)
        } else {
            match p.node(t) {
                Node::Sym(name) => q.sym(name, ty.clone(), p.range(t).clone()),
                Node::Not(a) => q.not(new[a]),
                Node::And(xs) => q.and(&get(xs)),
                Node::Or(xs) => q.or(&get(xs)),
                Node::Ite(c, a, b) => q.ite(new[c], new[a], new[b]),
                Node::Same(a, b) => q.same(new[a], new[b]),
                Node::Op(op, xs) => q.op(*op, &get(xs), ty),
                _ => q.constant(&p.as_const(t).expect("the other nodes are constants"), ty),
            }
        };
        new.insert(t, n);
    }
    let roots = roots.iter().map(|x| new[x]).collect();
    (q, roots)
}
