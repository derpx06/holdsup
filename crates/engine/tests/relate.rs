//! Compares contracts in two ways: with the solver, and by trying every input and every result.
//!
//! `HOLDSUP_ROUNDS` sets how many pairs are made.

use engine::inputs::{Rng, count, nth};
use engine::relate::{Relation, differ, relate};
use serde_json::{Value as Json, json};
use std::collections::BTreeMap;
use std::time::Duration;
use vir::{Contract, Module};
use vir_interp::{Outcome, Value, in_domain, run};

fn number(r: &mut Rng, from: i64, to: i64) -> i64 {
    from + r.below((to - from + 1) as usize) as i64
}

/// A small rule about a whole number, a boolean and an optional number. The result is 8 bits wide, so that all can be tried.
fn rule(r: &mut Rng, vars: &[&str], depth: usize) -> Json {
    let op = |n: &str, a: Json, b: Json| json!({"op": n, "args": [a, b]});
    if depth > 0 && r.below(3) == 0 {
        let k = if r.below(2) == 0 { "and" } else { "or" };
        return json!({k: [rule(r, vars, depth - 1), rule(r, vars, depth - 1)]});
    }
    let int = |r: &mut Rng| match vars[r.below(vars.len())] {
        "r" => json!({"op": "bv.to_int", "args": [{"var": "r"}]}),
        "o" => json!({"unwrap": {"var": "o"}}),
        _ => json!({"var": "n"}),
    };
    match r.below(7) {
        0 => json!({"var": "b"}),
        1 => json!({"is_some": {"var": "o"}}),
        2 => json!({"op": "bool.not", "args": [{"var": "b"}]}),
        3 => op("int.eq", int(r), int(r)),
        4 => op("int.le", int(r), int(r)),
        _ => {
            let (n, k) = (["int.lt", "int.le", "int.eq"][r.below(3)], json!({"int": number(r, -3, 6).to_string()}));
            if r.below(2) == 0 { op(n, int(r), k) } else { op(n, k, int(r)) }
        }
    }
}

fn pair(seed: u64) -> Json {
    let mut r = Rng::new(seed);
    let base = json!([["n", "int"], ["b", "bool"], ["o", {"option": "int"}]]);
    let byte = json!({"bv": {"bits": 8, "signed": true}});
    let mut functions = Vec::new();
    let mut first: Option<(Vec<Json>, Json)> = None;
    let mut contracts = Vec::new();
    for side in ["was", "now"] {
        functions.push(json!({"name": side, "file": "", "line": 0, "params": base, "result": byte, "body": [{"gap": ""}]}));
        // The second contract shares most of the first, or all differences would be large ones.
        let mut rules: Vec<Json> = Vec::new();
        for i in 0..4 {
            let same = first.as_ref().map(|f| f.0[i].clone()).filter(|_| r.below(3) > 0);
            let vars: &[&str] = if i < 2 { &["n", "o"] } else { &["n", "o", "r", "r"] };
            rules.push(same.unwrap_or_else(|| if r.below(4) == 0 { json!({"bool": i != 1}) } else { rule(&mut r, vars, 2) }));
        }
        let ranges = first.as_ref().map(|f| f.1.clone()).filter(|_| r.below(2) == 0).unwrap_or_else(|| {
            let (lo, len) = (number(&mut r, -3, 2), number(&mut r, 0, 4));
            json!([["n", {"int_range": [lo.to_string(), (lo + len).to_string()]}], ["b", {"bool_any": true}], ["o", {"option_of": {"int_range": ["0", number(&mut r, 0, 3).to_string()]}}]])
        });
        let mut made = Vec::new();
        for (i, body) in rules.iter().enumerate() {
            let mut params = base.as_array().unwrap().clone();
            if i >= 2 {
                params.insert(0, json!(["r", byte]));
            }
            functions.push(json!({"name": format!("{side}{i}"), "file": "", "line": 0, "params": params, "result": "bool", "body": [{"return": body}]}));
            made.push(json!({"name": format!("{i}"), "text": "", "function": format!("{side}{i}")}));
        }
        let may = if r.below(2) == 0 { Json::Null } else { made[1].clone() };
        contracts.push(json!({"id": side, "function": side, "file": "", "line": 0, "inputs": ranges, "requires": [made[0]], "may_fail": may, "ensures": [made[2], made[3]]}));
        first = Some((rules, ranges));
    }
    json!({"vir": 1, "language": "", "frontend": "", "refusals": [], "functions": functions, "contracts": contracts})
}

/// Whether `a` promises everything that `b` does, by trying it all.
fn covers(m: &Module, a: &Contract, b: &Contract) -> bool {
    let yes = |r: &vir::Rule, args: &[Value]| run(m, *r.function.as_ref().unwrap(), args.to_vec(), 100) == Outcome::Return(Value::Bool(true));
    let allowed = |c: &Contract, x: &[Value]| c.inputs.iter().zip(x).all(|(d, v)| in_domain(&d.1, v)) && c.requires.iter().all(|r| yes(r, x));
    let total: u64 = b.inputs.iter().map(|d| count(&d.1).unwrap()).product();
    (0..total).all(|mut i| {
        let x: Vec<Value> = b.inputs.iter().map(|d| nth(&d.1, &mut i)).collect();
        let fails = |c: &Contract| c.may_fail.as_ref().is_some_and(|r| yes(r, &x));
        !allowed(b, &x)
            || allowed(a, &x)
                && (!fails(a) || fails(b))
                && (0..256u64).all(|r| {
                    let full: Vec<Value> = std::iter::once(Value::Bv(r)).chain(x.iter().cloned()).collect();
                    !a.ensures.iter().all(|e| yes(e, &full)) || b.ensures.iter().all(|e| yes(e, &full))
                })
    })
}

#[test]
fn comparisons_agree_with_trying_everything() {
    let rounds: u64 = std::env::var("HOLDSUP_ROUNDS").ok().and_then(|v| v.parse().ok()).unwrap_or(400);
    let z3 = concat!(env!("CARGO_MANIFEST_DIR"), "/../../.tools/bin/z3");
    let solver = smt::solve::Solver { z3: z3.into(), memory_mb: 512, dump: None, cache: None, second: None };
    let mut seen = BTreeMap::<String, usize>::new();
    for seed in 0..rounds {
        let m = vir::parse_module(&pair(seed)).unwrap();
        let (was, now) = (&m.contracts[0], &m.contracts[1]);
        let truth = match (covers(&m, now, was), covers(&m, was, now)) {
            (true, true) => Relation::Same,
            (true, false) => Relation::Stronger,
            (false, true) => Relation::Weaker,
            (false, false) => Relation::Mixed,
        };
        let c = relate(&m, was, now, &solver, Duration::from_secs(5));
        *seen.entry(format!("{:?}", c.relation)).or_default() += 1;
        assert!(c.relation == truth || c.relation == Relation::CannotTell, "seed {seed}: {:?}, but it is {truth:?}", c.relation);
        assert_eq!(c.lost.is_some(), matches!(c.relation, Relation::Weaker | Relation::Mixed) || (c.relation == Relation::CannotTell && c.lost.is_some()), "seed {seed}");
    }
    println!("{seen:?}");
    assert!(seen.get("CannotTell").copied().unwrap_or(0) * 50 < rounds as usize, "{seen:?}");
}

#[test]
fn differences_between_functions_agree_with_trying_everything() {
    let rounds: u64 = std::env::var("HOLDSUP_ROUNDS").ok().and_then(|v| v.parse().ok()).unwrap_or(400);
    let z3 = concat!(env!("CARGO_MANIFEST_DIR"), "/../../.tools/bin/z3");
    let solver = smt::solve::Solver { z3: z3.into(), memory_mb: 512, dump: None, cache: None, second: None };
    let (mut same, mut different) = (0, 0);
    for seed in 0..rounds {
        let m = vir::parse_module(&pair(seed)).unwrap();
        // The rules are functions of the same inputs, so they serve as the two functions to compare.
        let at = |name: &str| m.functions.iter().position(|f| f.name == name).unwrap();
        let c = Contract { function: Ok(at("was1")), ..m.contracts[0].clone() };
        let go = |most: u64| differ(&m, &c, at("now1"), &solver, Duration::from_secs(5), most).map(|d| d.is_some());
        let truth = go(1_000_000).expect("small enough to try everything");
        if truth { different += 1 } else { same += 1 }
        assert_eq!(go(0), Some(truth), "seed {seed}");
    }
    println!("{same} same, {different} different");
    assert!(same > 10 && different > 10);
}

/// `null` and `undefined` are different inputs, so an assumption has to say which one is meant.
/// `Math.round(-0.3)` is -0, which passes `>= 0`, but isn't among the inputs of a proof.
#[test]
fn ranges_say_that_minus_zero_is_left_out() {
    let text = |lo: &str, hi: &str| engine::check::describe(&vir::parse_domain(&json!({"f64_whole": [lo, hi]})).unwrap());
    assert_eq!(text("0", "50"), "a whole number from 0 to 50 (never -0)");
    assert_eq!(text("-5", "5"), "a whole number from -5 to 5 (never -0)");
    assert_eq!(text("1", "50"), "a whole number from 1 to 50");
}

#[test]
fn messages_show_values_as_code_does() {
    let d = json!({"union_of": [["the number 5", {"unit_any": true}], ["the boolean true", {"unit_any": true}], ["low", {"unit_any": true}], ["\"the number 5\"", {"unit_any": true}]]});
    let text = vir::parse_domain(&d).map(|d| engine::check::describe(&d));
    assert_eq!(text.unwrap(), "one of 5, true, \"low\", \"the number 5\"");
}

#[test]
fn messages_name_the_kind_of_absent() {
    let text = |extra: serde_json::Value| {
        let mut d = json!({"option_of": {"int_range": ["0", "9"]}});
        d.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        vir::parse_domain(&d).map(|d| engine::check::describe(&d))
    };
    assert_eq!(text(json!({})).unwrap(), "absent or an integer from 0 to 9");
    assert_eq!(text(json!({"absent": "null"})).unwrap(), "null or an integer from 0 to 9");
    assert_eq!(text(json!({"absent": "undefined"})).unwrap(), "undefined or an integer from 0 to 9");
    assert_eq!(text(json!({"absent": "missing"})).unwrap(), "missing or an integer from 0 to 9");
    assert!(text(json!({"absent": "nil"})).is_err());
}
