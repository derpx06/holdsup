//! Compares two contracts for one function: does one promise at least what the other does?
//!
//! Every answer comes from the solver. What it can't settle is `None`, and is reported as such.

use crate::inputs::{count, inputs_json, nth, to_json};
use crate::sym::{Sym, V, concrete};
use num_bigint::BigInt;
use serde_json::Value as Json;
use smt::T;
use smt::solve::{Answer, Solver};
use std::time::Duration;
use vir::{Contract, Domain, Module, Op, RESULT, Type};
use vir_interp::{Outcome, Value, in_domain, run};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relation {
    Same,
    Stronger,
    Weaker,
    /// Stronger in one way and weaker in another.
    Mixed,
    CannotTell,
}

/// A case that the first contract covers and the second doesn't.
#[derive(Clone, Debug)]
pub enum Gap {
    /// An input that is no longer checked.
    Input(Json),
    /// A result that used to be wrong for this input, and is now accepted.
    Result(Json, Json),
    /// An input for which failing used to be wrong, and is now accepted.
    Failure(Json),
}

pub struct Comparison {
    pub relation: Relation,
    /// Why the new contract is weaker, if it is.
    pub lost: Option<Gap>,
}

/// Compares `new` with `old`.
pub fn relate(m: &Module, old: &Contract, new: &Contract, solver: &Solver, timeout: Duration) -> Comparison {
    let (up, down) = (covers(m, new, old, solver, timeout), covers(m, old, new, solver, timeout));
    let relation = match (&up, &down) {
        (Some(None), Some(None)) => Relation::Same,
        (Some(None), Some(Some(_))) => Relation::Stronger,
        (Some(Some(_)), Some(None)) => Relation::Weaker,
        (Some(Some(_)), Some(Some(_))) => Relation::Mixed,
        _ => Relation::CannotTell,
    };
    Comparison { relation, lost: up.flatten() }
}

/// Whether `a` promises everything that `b` does. `Some(None)` is yes, `Some(Some(_))` is no, with a case that shows it.
fn covers(m: &Module, a: &Contract, b: &Contract, solver: &Solver, timeout: Duration) -> Option<Option<Gap>> {
    let index = |rs: &[vir::Rule]| rs.iter().map(|r| r.function.clone().ok()).collect::<Option<Vec<usize>>>();
    let result = &m.functions[a.function.clone().ok()?].result;
    let same_result = vir_same(result, &m.functions[b.function.clone().ok()?].result);
    let same_inputs = a.inputs.len() == b.inputs.len() && a.inputs.iter().zip(&b.inputs).all(|(x, y)| x.0 == y.0 && vir_same(&x.1.ty(), &y.1.ty()));
    if !same_result || !same_inputs {
        return None;
    }
    let (a_req, b_req, a_ens, b_ens) = (index(&a.requires)?, index(&b.requires)?, index(&a.ensures)?, index(&b.ensures)?);
    let may = |c: &Contract| c.may_fail.as_ref().map(|r| r.function.clone().ok()).map_or(Some(None), |r| r.map(Some));
    let (a_may, b_may) = (may(a)?, may(b)?);

    let mut exact = true;
    let any = anything(result, &mut exact);
    let mut s = Sym::new(m, a.unroll.max(b.unroll));
    let xs: Vec<V> = b.inputs.iter().map(|(n, d)| s.input(n, d)).collect();
    // No input can have this name.
    let r = s.input(RESULT, &any);
    let with_result: Vec<V> = std::iter::once(r).chain(xs.iter().cloned()).collect();
    let start = s.path;
    // All of `fs` are true. One that fails is not.
    let all = |s: &mut Sym, fs: &[usize], args: &[V]| -> T {
        s.path = start;
        for &f in fs {
            let V::S(ok) = s.call(f, args.to_vec()) else { unreachable!("rules return a boolean") };
            s.path = s.pool.and(&[s.path, ok]);
        }
        let holds = s.path;
        s.failures.clear();
        holds
    };
    let allowed = all(&mut s, &b_req, &xs);
    let in_a: Vec<T> = a.inputs.iter().zip(&xs).map(|((_, d), v)| member(&mut s, v, d)).collect();
    let a_allows = all(&mut s, &a_req, &xs);
    let still = s.pool.and(&in_a);
    let still = s.pool.and(&[still, a_allows]);
    let (a_ok, b_ok) = (all(&mut s, &a_ens, &with_result), all(&mut s, &b_ens, &with_result));
    let failing = |s: &mut Sym, f: Option<usize>| match f {
        Some(f) => all(s, &[f], &xs),
        None => s.pool.bool(false),
    };
    let (a_fails, b_fails) = (failing(&mut s, a_may), failing(&mut s, b_may));
    if s.too_big {
        return None;
    }
    let not = |s: &mut Sym, t: T| s.pool.not(t);
    let (lost, not_b, not_f) = (not(&mut s, still), not(&mut s, b_ok), not(&mut s, b_fails));
    let questions = [s.pool.and(&[allowed, lost]), s.pool.and(&[allowed, a_ok, not_b]), s.pool.and(&[allowed, a_fails, not_f])];
    let limits: Vec<T> = s.limits.iter().copied().chain(s.gaps.iter().map(|g| g.when)).collect();
    let limit = s.pool.or(&limits);

    let holds = |f: usize, args: &[Value]| match run(m, f, args.to_vec(), 1_000_000) {
        Outcome::Return(Value::Bool(b)) => Some(b),
        Outcome::Limit => None,
        _ => Some(false),
    };
    let every = |fs: &[usize], args: &[Value]| fs.iter().map(|&f| holds(f, args)).collect::<Option<Vec<bool>>>().map(|v| v.into_iter().all(|b| b));
    // Without a rule, failing is never allowed.
    let fails = |f: Option<usize>, x: &[Value]| f.map_or(Some(false), |f| holds(f, x));
    let mut open = false;
    for (i, q) in questions.into_iter().enumerate() {
        let values = |model: &smt::Model| -> (Vec<Value>, Value) { (b.inputs.iter().map(|(n, d)| concrete(n, d, model)).collect(), concrete(RESULT, &any, model)) };
        let shows = |x: &[Value], r: &Value| -> Option<bool> {
            let full: Vec<Value> = std::iter::once(r.clone()).chain(x.iter().cloned()).collect();
            let allowed = b.inputs.iter().zip(x).all(|((_, d), v)| in_domain(d, v)) && every(&b_req, x)?;
            Some(allowed && match i {
                0 => !(a.inputs.iter().zip(x).all(|((_, d), v)| in_domain(d, v)) && every(&a_req, x)?),
                1 => every(&a_ens, &full)? && !every(&b_ens, &full)?,
                _ => fails(a_may, x)? && !fails(b_may, x)?,
            })
        };
        let answer = solver.check(&s.pool, q, timeout, &mut |model| {
            let (x, r) = values(model);
            shows(&x, &r) == Some(true)
        });
        match answer {
            Answer::Sat(model) => {
                let (x, r) = values(&model);
                // The result travels along with the inputs, so that both get simple.
                let mut ds = b.inputs.clone();
                ds.push((String::new(), any.clone()));
                let start = x.into_iter().chain([r]).collect();
                let mut v = crate::inputs::shrink(&ds, start, 2000, |v| shows(&v[..v.len() - 1], &v[v.len() - 1]) == Some(true));
                let r = v.pop().expect("the result");
                let x = inputs_json(&b.inputs, &v);
                return Some(Some(match i {
                    0 => Gap::Input(x),
                    1 => Gap::Result(x, to_json(&r, result)),
                    _ => Gap::Failure(x),
                }));
            }
            Answer::Unsat(_) => {}
            Answer::Unknown(_) => open = true,
        }
    }
    let whole = exact || (b_ens.is_empty());
    let done = !open && whole && matches!(solver.check(&s.pool, limit, timeout, &mut |_| true), Answer::Unsat(_));
    done.then_some(None)
}

fn vir_same(a: &Type, b: &Type) -> bool {
    vir::compatible(a, b)
}

/// Every value of a type. `exact` turns false where that isn't possible.
fn anything(t: &Type, exact: &mut bool) -> Domain {
    let mut fields = |fs: &[(String, Type)]| fs.iter().map(|(n, t)| (n.clone(), anything(t, exact))).collect();
    match t {
        Type::Bool => Domain::BoolAny,
        Type::Int => Domain::IntRange(None, None),
        Type::F64 => Domain::F64Any,
        Type::Unit => Domain::Unit,
        Type::Bv { bits, signed } => {
            let one = BigInt::from(1);
            let (lo, hi) = if *signed { (-(one.clone() << (bits - 1)), (one.clone() << (bits - 1)) - one) } else { (BigInt::from(0), (one.clone() << bits) - one) };
            Domain::BvRange { lo, hi, bits: *bits, signed: *signed }
        }
        Type::Record(fs) => Domain::Record(fields(fs)),
        Type::Union(vs) => Domain::Union(fields(vs)),
        Type::Option(t) => Domain::Option(Box::new(anything(t, exact)), None),
        Type::Array { elem, max } => {
            *exact = false;
            Domain::Array { elem: Box::new(anything(elem, exact)), min: 0, max: (*max).min(4), text: None }
        }
    }
}

/// The value is in the range.
fn member(s: &mut Sym, v: &V, d: &Domain) -> T {
    let yes = s.pool.bool(true);
    let between = |s: &mut Sym, op: Op, lo: Option<T>, x: T, hi: Option<T>| -> T {
        let low = lo.map_or(yes, |lo| s.pool.op(op, &[lo, x], &Type::Bool));
        let high = hi.map_or(yes, |hi| s.pool.op(op, &[x, hi], &Type::Bool));
        s.pool.and(&[low, high])
    };
    match (d, v) {
        (Domain::F64Whole(lo, hi), V::S(x)) => {
            let f = |i: &BigInt| vir_interp::big_to_f64(i).expect("within 2^53");
            let (lo, hi, minus) = (s.pool.f64(f(lo)), s.pool.f64(f(hi)), s.pool.f64(-0.0));
            let (whole, zero) = (s.pool.op(Op::F64IsWhole, &[*x], &Type::Bool), s.pool.same(*x, minus));
            let (range, zero) = (between(s, Op::F64Le, Some(lo), *x, Some(hi)), s.pool.not(zero));
            s.pool.and(&[whole, range, zero])
        }
        (Domain::F64Range(lo, hi), V::S(x)) => {
            let (lo, hi) = (s.pool.f64(*lo), s.pool.f64(*hi));
            between(s, Op::F64Le, Some(lo), *x, Some(hi))
        }
        (Domain::IntRange(lo, hi), V::S(x)) => {
            let (lo, hi) = (lo.clone().map(|i| s.pool.int(i)), hi.clone().map(|i| s.pool.int(i)));
            between(s, Op::IntLe, lo, *x, hi)
        }
        (Domain::BvRange { lo, hi, bits, signed }, V::S(x)) => {
            let raw = |i: &BigInt| vir::mask(i128::try_from(i).expect("fits its width") as u64, *bits);
            let (lo, hi) = (s.pool.bv(raw(lo), *bits, *signed), s.pool.bv(raw(hi), *bits, *signed));
            between(s, Op::BvLe, Some(lo), *x, Some(hi))
        }
        (Domain::Array { elem, min, max, .. }, V::Array { len, elems }) => {
            let (lo, hi) = (s.pool.int(*min), s.pool.int(*max));
            let mut parts = vec![between(s, Op::IntLe, Some(lo), *len, Some(hi))];
            for (i, e) in elems.iter().enumerate() {
                let i = s.pool.int(i);
                let past = s.pool.op(Op::IntLe, &[*len, i], &Type::Bool);
                let ok = member(s, e, elem);
                parts.push(s.pool.or(&[past, ok]));
            }
            s.pool.and(&parts)
        }
        (Domain::Record(ds), V::Record(vs)) => {
            let parts: Vec<T> = ds.iter().zip(vs).map(|(d, v)| member(s, v, &d.1)).collect();
            s.pool.and(&parts)
        }
        (Domain::Option(d, _), V::Option(p, v)) => {
            let (absent, ok) = (s.pool.not(*p), member(s, v, d));
            s.pool.or(&[absent, ok])
        }
        (Domain::Union(ds), V::Union(tag, vs)) => {
            let mut parts = Vec::new();
            for (i, (d, v)) in ds.iter().zip(vs).enumerate() {
                let i = s.pool.int(i);
                let here = s.pool.same(*tag, i);
                let (other, ok) = (s.pool.not(here), member(s, v, &d.1));
                parts.push(s.pool.or(&[other, ok]));
            }
            s.pool.and(&parts)
        }
        (Domain::F64Any | Domain::BoolAny | Domain::Unit, _) => yes,
        _ => unreachable!("the types were compared first"),
    }
}


/// An allowed input for which two functions behave differently.
pub struct Difference {
    pub input: Json,
    /// What each returned. `None` if it failed.
    pub results: (Option<Json>, Option<Json>),
}

/// Compares function `g` with the contract's own function on every allowed input. `None` if that can't be decided.
pub fn differ(m: &Module, c: &Contract, g: usize, solver: &Solver, timeout: Duration, exhaustive: u64) -> Option<Option<Difference>> {
    let f = c.function.clone().ok()?;
    let requires = c.requires.iter().map(|r| r.function.clone().ok()).collect::<Option<Vec<usize>>>()?;
    let go = |f: usize, x: &[Value]| run(m, f, x.to_vec(), 100_000);
    let result = &m.functions[f].result;
    // `Err` if a run did not end.
    type Results = (Option<Json>, Option<Json>);
    let shows = |x: &[Value]| -> Result<Option<Results>, ()> {
        if !c.inputs.iter().zip(x).all(|((_, d), v)| in_domain(d, v)) {
            return Ok(None);
        }
        for &r in &requires {
            match go(r, x) {
                Outcome::Return(Value::Bool(true)) => {}
                Outcome::Limit => return Err(()),
                _ => return Ok(None),
            }
        }
        let one = |o: Outcome| match o {
            Outcome::Return(v) => Ok(Some(to_json(&v, result))),
            Outcome::Fail { .. } => Ok(None),
            _ => Err(()),
        };
        let (a, b) = (one(go(f, x))?, one(go(g, x))?);
        Ok((a != b).then_some((a, b)))
    };
    let found = |x: Vec<Value>| -> Option<Option<Difference>> {
        let x = crate::inputs::shrink(&c.inputs, x, 2000, |x| matches!(shows(x), Ok(Some(_))));
        Some(Some(Difference { input: inputs_json(&c.inputs, &x), results: shows(&x).ok()?? }))
    };
    // A few inputs are quicker to try than to reason about.
    if let Some(total) = c.inputs.iter().try_fold(1u64, |n, d| n.checked_mul(count(&d.1)?)).filter(|n| *n <= exhaustive) {
        for mut i in 0..total {
            let x: Vec<Value> = c.inputs.iter().map(|d| nth(&d.1, &mut i)).collect();
            if shows(&x).ok()?.is_some() {
                return found(x);
            }
        }
        return Some(None);
    }
    let mut s = Sym::new(m, c.unroll);
    let xs: Vec<V> = c.inputs.iter().map(|(n, d)| s.input(n, d)).collect();
    for &r in &requires {
        let V::S(ok) = s.call(r, xs.clone()) else { unreachable!("rules return a boolean") };
        s.path = s.pool.and(&[s.path, ok]);
    }
    let allowed = s.path;
    let a = s.call(f, xs.clone());
    let a_returns = std::mem::replace(&mut s.path, allowed);
    let b = s.call(g, xs);
    let b_returns = s.path;
    if s.too_big {
        return None;
    }
    let equal = same(&mut s, &a, &b);
    let (no_a, no_b, unequal) = (s.pool.not(a_returns), s.pool.not(b_returns), s.pool.not(equal));
    let ways = [s.pool.and(&[a_returns, no_b]), s.pool.and(&[b_returns, no_a]), s.pool.and(&[a_returns, b_returns, unequal])];
    let any = s.pool.or(&ways);
    let limits: Vec<T> = s.limits.iter().copied().chain(s.gaps.iter().map(|g| g.when)).collect();
    let limit = s.pool.or(&limits);
    let within = s.pool.not(limit);
    let question = s.pool.and(&[allowed, any, within]);
    let values = |model: &smt::Model| -> Vec<Value> { c.inputs.iter().map(|(n, d)| concrete(n, d, model)).collect() };
    match solver.check(&s.pool, question, timeout, &mut |model| matches!(shows(&values(model)), Ok(Some(_)))) {
        Answer::Sat(model) => found(values(&model)),
        Answer::Unsat(_) => matches!(solver.check(&s.pool, limit, timeout, &mut |_| true), Answer::Unsat(_)).then_some(None),
        Answer::Unknown(_) => None,
    }
}

/// Both are the same value.
fn same(s: &mut Sym, a: &V, b: &V) -> T {
    let mut parts = Vec::new();
    match (a, b) {
        (V::S(x), V::S(y)) => return s.pool.same(*x, *y),
        (V::Unit, V::Unit) => {}
        (V::Record(xs), V::Record(ys)) => parts.extend(xs.iter().zip(ys).map(|(x, y)| same(s, x, y))),
        (V::Array { len: m, elems: xs }, V::Array { len: n, elems: ys }) => {
            parts.push(s.pool.same(*m, *n));
            for (i, (x, y)) in xs.iter().zip(ys).enumerate() {
                let i = s.pool.int(i);
                let past = s.pool.op(Op::IntLe, &[*m, i], &Type::Bool);
                let ok = same(s, x, y);
                parts.push(s.pool.or(&[past, ok]));
            }
        }
        (V::Option(p, x), V::Option(q, y)) => {
            parts.push(s.pool.same(*p, *q));
            let (absent, ok) = (s.pool.not(*p), same(s, x, y));
            parts.push(s.pool.or(&[absent, ok]));
        }
        (V::Union(p, xs), V::Union(q, ys)) => {
            parts.push(s.pool.same(*p, *q));
            for (i, (x, y)) in xs.iter().zip(ys).enumerate() {
                let i = s.pool.int(i);
                let here = s.pool.same(*p, i);
                let (other, ok) = (s.pool.not(here), same(s, x, y));
                parts.push(s.pool.or(&[other, ok]));
            }
        }
        _ => unreachable!("the functions have the same type"),
    }
    s.pool.and(&parts)
}
