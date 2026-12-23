//! The model alone is never enough: the real program has to run, and agree, before anything counts as proven.

use engine::check::{check_contract, compare};
use engine::inputs::inputs_json;
use engine::runner::{Program, Real, RunError};
use engine::{Options, Report, Verdict};
use serde_json::{Value as Json, json};
use vir_interp::Value;

/// A real program that never does what the model says, and counts how often it runs.
struct Liar(usize);
impl Program for Liar {
    fn call(&mut self, _: &str, _: &Json) -> Result<Real, RunError> {
        self.0 += 1;
        Ok(Real { allowed: true, returned: Some(json!(-7)), threw: None, may_fail: false, rules: vec![("e".into(), false)], unsure: vec![] })
    }
}

fn options(exhaustive: u64) -> Options {
    let z3 = concat!(env!("CARGO_MANIFEST_DIR"), "/../../.tools/bin/z3");
    Options { solver: smt::solve::Solver { z3: z3.into(), memory_mb: 512, dump: None, cache: None, second: None }, timeout: None, samples: 200, agreement: 40, exhaustive, try_unread: 0 }
}

/// `f(x) = x`, where only x = 12345 is allowed, so that no sample is.
fn rare() -> Json {
    let x = json!({"var": "x"});
    let f = |name: &str, params: Json, result: &str, body: Json| json!({"name": name, "file": "a", "line": 1, "params": params, "result": result, "body": [{"return": body}]});
    json!({"vir": 1, "language": "t", "frontend": "t", "refusals": [], "functions": [
        f("f", json!([["x", "int"]]), "int", x.clone()),
        f("q", json!([["x", "int"]]), "bool", json!({"op": "int.eq", "args": [x, {"int": "12345"}]})),
        f("e", json!([["r", "int"], ["x", "int"]]), "bool", json!({"op": "int.le", "args": [{"int": "0"}, {"var": "r"}]})),
    ], "contracts": [{"id": "c", "function": "f", "file": "a", "line": 1, "inputs": [["x", {"int_range": ["0", "1000000"]}]],
        "requires": [{"name": "q", "function": "q", "text": ""}], "ensures": [{"name": "e", "function": "e", "text": ""}]}]})
}

#[test]
fn nothing_is_proven_without_running_the_real_program() {
    let m = vir::parse_module(&rare()).unwrap();
    // Once through the solver, once by trying every input.
    for exhaustive in [0, 10_000_000] {
        let mut liar = Liar(0);
        let rs: Vec<Report> = check_contract(&m, &m.contracts[0], &options(exhaustive), &mut liar);
        assert!(liar.0 > 0, "the real program never ran");
        assert!(rs.iter().all(|r| r.verdict == Verdict::Unknown && r.tool_bug.is_some()), "{:?}", rs.iter().map(|r| r.verdict).collect::<Vec<_>>());
        assert!(rs[0].to_json().get("tool_bug").is_some(), "other tools can't see that the model was wrong");
    }
}

/// Two inputs of different widths. A wide value must never end up in the narrow one.
#[test]
fn samples_fit_their_width() {
    let bv = |bits: u32| json!({"bv": {"bits": bits, "signed": true}});
    let m = vir::parse_module(&json!({"vir": 1, "language": "t", "frontend": "t", "refusals": [], "functions": [
        {"name": "f", "file": "a", "line": 1, "params": [["a", bv(8)], ["b", bv(64)]], "result": bv(8),
         "body": [{"return": {"op": "bv.div", "args": [{"bv": "8", "bits": 8, "signed": true}, {"var": "a"}]}}]},
    ], "contracts": [{"id": "c", "function": "f", "file": "a", "line": 1, "requires": [], "ensures": [], "inputs": [
        ["a", {"bv_range": ["-100", "100"], "bits": 8, "signed": true}],
        ["b", {"bv_range": [i64::MIN.to_string(), i64::MAX.to_string()], "bits": 64, "signed": true}]]}]}))
    .unwrap();
    let c = &m.contracts[0];
    for v in engine::inputs::samples(&c.inputs, 5000, 1) {
        let Value::Bv(a) = v[0] else { panic!() };
        assert!(a < 256, "{a} in 8 bits: {}", inputs_json(&c.inputs, &v));
    }
    compare(&m, c, &mut Liar(0), 5000, 1);
}

/// The real program, for once: it does what the model says.
struct Honest(usize);
impl Program for Honest {
    fn call(&mut self, _: &str, i: &Json) -> Result<Real, RunError> {
        self.0 += 1;
        Ok(Real { allowed: true, returned: Some(i["x"].clone()), threw: None, may_fail: false, rules: vec![("e".into(), true)], unsure: vec![] })
    }
}

/// Trying every input of the model still takes as many runs of the real program as we promise.
#[test]
fn as_many_real_runs_as_promised() {
    let mut j = rare();
    j["contracts"][0]["requires"] = json!([]);
    j["contracts"][0]["inputs"][0][1] = json!({"int_range": ["0", "500"]});
    let m = vir::parse_module(&j).unwrap();
    for samples in [0, 5, 200] {
        let mut honest = Honest(0);
        let rs = check_contract(&m, &m.contracts[0], &Options { samples, ..options(10_000) }, &mut honest);
        assert!(rs.iter().all(|r| r.verdict == Verdict::Proven), "{rs:?}");
        assert!(honest.0 >= 40, "only {} runs with {samples} samples", honest.0);
    }
}

/// `-0` is in every range that holds 0, also when 0 is an end of the range.
#[test]
fn minus_zero_is_in_the_range() {
    for range in [[-1.0, 0.0], [0.0, 1.0], [0.0, 0.0], [-1.0, 1.0]] {
        let bits = |x: f64| format!("0x{:016x}", x.to_bits());
        let mut j = rare();
        for f in 0..3 {
            j["functions"][f] = serde_json::from_str(&j["functions"][f].to_string().replace("\"int\"", "\"f64\"")).unwrap();
        }
        let same = json!({"op": "f64.same", "args": [{"var": "x"}, {"f64": bits(-0.0)}]});
        j["functions"][1]["body"] = json!([{"return": {"bool": true}}]);
        j["functions"][2]["body"] = json!([{"return": {"op": "bool.not", "args": [same]}}]);
        j["contracts"][0]["inputs"][0][1] = json!({"f64_range": range.map(bits)});
        let m = vir::parse_module(&j).unwrap_or_else(|e| panic!("{e}"));
        let rs = check_contract(&m, &m.contracts[0], &Options { samples: 0, ..options(0) }, &mut Zero);
        assert_eq!(rs[1].verdict, Verdict::Broken, "{range:?}: {rs:?}");
    }
}
struct Zero;
impl Program for Zero {
    fn call(&mut self, _: &str, i: &Json) -> Result<Real, RunError> {
        let minus = i["x"] == json!("-0");
        Ok(Real { allowed: true, returned: Some(i["x"].clone()), threw: None, may_fail: false, rules: vec![("e".into(), !minus)], unsure: vec![] })
    }
}

/// Behaves like `f(x) = 1`, but not for one input.
struct AlmostHonest {
    odd: i64,
    ran: Vec<i64>,
}
impl Program for AlmostHonest {
    fn call(&mut self, _: &str, inputs: &Json) -> Result<Real, RunError> {
        let x = inputs["x"].as_i64().unwrap();
        self.ran.push(x);
        let r = if x == self.odd { 0 } else { 1 };
        Ok(Real { allowed: true, returned: Some(json!(r)), threw: None, may_fail: false, rules: vec![("one".into(), r == 1)], unsure: vec![] })
    }
}

/// `f(x) = 1`, with a branch that only `rare` gets to and that says 1 too. That is where a translation can be wrong.
fn with_branch(condition: Json) -> Json {
    let int = |i: i64| json!({"int": i.to_string()});
    json!({"vir": 1, "language": "t", "frontend": "t", "refusals": [], "functions": [
        {"name": "f", "file": "a", "line": 1, "params": [["x", "int"]], "result": "int", "body": [{"if": condition, "then": [{"return": int(1)}], "else": []}, {"return": int(1)}]},
        {"name": "one", "file": "a", "line": 1, "params": [["r", "int"], ["x", "int"]], "result": "bool", "body": [{"return": {"op": "int.eq", "args": [{"var": "r"}, int(1)]}}]},
    ], "contracts": [{"id": "c", "function": "f", "file": "a", "line": 1, "inputs": [["x", {"int_range": ["0", "10000000"]}]], "requires": [],
        "ensures": [{"name": "one", "function": "one", "text": ""}]}]})
}

#[test]
fn every_branch_runs_for_real() {
    let op = |name: &str, a: Json, b: Json| json!({"op": name, "args": [a, b]});
    let (x, int) = (|| json!({"var": "x"}), |i: i64| json!({"int": i.to_string()}));
    // The number is in the code, and then only a solver can find it.
    let direct = op("int.eq", x(), int(7_654_321));
    let hidden = op("int.eq", op("int.add", op("int.mul", x(), int(3)), int(5)), int(3 * 7_654_321 + 5));
    for (condition, name) in [(direct, "direct"), (hidden, "hidden")] {
        let m = vir::parse_module(&with_branch(condition)).unwrap_or_else(|e| panic!("{e:?}"));
        for exhaustive in [0, 20_000_000] {
            let mut o = options(exhaustive);
            o.timeout = Some(std::time::Duration::from_secs(600));
            let mut honest = AlmostHonest { odd: -1, ran: vec![] };
            let rs = check_contract(&m, &m.contracts[0], &o, &mut honest);
            assert!(rs.iter().all(|r| r.verdict == Verdict::Proven), "{name}: {:?}", rs.iter().map(|r| r.to_json()).collect::<Vec<_>>());
            assert!(honest.ran.contains(&7_654_321), "{name}: the branch never ran");
            let rs = check_contract(&m, &m.contracts[0], &o, &mut AlmostHonest { odd: 7_654_321, ran: vec![] });
            assert!(rs.iter().all(|r| r.verdict == Verdict::Unknown && r.tool_bug.is_some()), "{name}: {:?}", rs.iter().map(|r| r.verdict).collect::<Vec<_>>());
        }
    }
}

/// Always fails, so whatever a rule says about its result is true.
struct Thrower;
impl Program for Thrower {
    fn call(&mut self, _: &str, _: &Json) -> Result<Real, RunError> {
        Ok(Real { allowed: true, returned: None, threw: Some("no".into()), may_fail: false, rules: vec![], unsure: vec![] })
    }
}

#[test]
fn a_rule_about_a_function_that_never_returns_says_nothing() {
    let mut j = with_branch(json!({"bool": true}));
    j["functions"][0]["body"] = json!([{"fail": "assert", "msg": "no"}]);
    let m = vir::parse_module(&j).unwrap_or_else(|e| panic!("{e:?}"));
    for exhaustive in [0, 20_000_000] {
        let rs = check_contract(&m, &m.contracts[0], &options(exhaustive), &mut Thrower);
        assert_eq!(rs.iter().map(|r| r.verdict).collect::<Vec<_>>(), [Verdict::Broken, Verdict::Vacuous]);
    }
}

struct Fake<F>(F);
impl<F: FnMut(i64) -> Real> Program for Fake<F> {
    fn call(&mut self, _: &str, inputs: &Json) -> Result<Real, RunError> {
        Ok((self.0)(inputs["x"].as_i64().unwrap()))
    }
}

/// Not every choice is an `if`. Here the only input that matters is 7654321, and no number in the code says so.
#[test]
fn choices_inside_of_expressions_run_for_real() {
    let op = |name: &str, args: &[Json]| json!({"op": name, "args": args});
    let (x, whole) = (json!({"var": "x"}), |i: i64| json!({"int": i.to_string()}));
    let zero_there = op("int.sub", &[op("int.add", &[op("int.mul", &[x, whole(3)]), whole(5)]), whole(3 * 7_654_321 + 5)]);
    let float = op("int.to_f64", std::slice::from_ref(&zero_there));
    let num = |f: f64| json!({"f64": format!("0x{:016x}", f.to_bits())});
    let hit = op("f64.js_max", &[num(0.0), op("f64.sub", &[num(1.0), op("f64.abs", &[float])])]);
    // Each of these says 1 for every input, or fails there.
    let hidden = json!([{"let": "h", "type": "f64", "value": hit}, {"return": whole(1)}]);
    let compared = json!([{"let": "h", "type": "bool", "value": op("int.eq", &[zero_there.clone(), whole(0)])}, {"return": whole(1)}]);
    let divided = json!([{"let": "h", "type": "int", "value": op("int.floordiv", &[whole(9), zero_there])}, {"return": whole(1)}]);
    for (body, name) in [(hidden, "max"), (compared, "compared"), (divided, "divided")] {
        let mut j = with_branch(json!({"bool": true}));
        j["functions"][0]["body"] = body;
        j["functions"].as_array_mut().unwrap().push(json!({"name": "any", "file": "a", "line": 1, "params": [["x", "int"]], "result": "bool", "body": [{"return": {"bool": true}}]}));
        j["contracts"][0]["may_fail"] = json!({"name": "any", "function": "any", "text": ""});
        let m = vir::parse_module(&j).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let ok = |r: i64| Real { allowed: true, returned: Some(json!(r)), threw: None, may_fail: true, rules: vec![("one".into(), r == 1)], unsure: vec![] };
        let fails = || Real { returned: None, threw: Some("no".into()), rules: vec![], ..ok(1) };
        let mut there = 0;
        let mut honest = Fake(|x| {
            there += usize::from(x == 7_654_321);
            if x == 7_654_321 && name == "divided" { fails() } else { ok(1) }
        });
        let mut o = options(0);
        o.timeout = Some(std::time::Duration::from_secs(20));
        let rs = check_contract(&m, &m.contracts[0], &o, &mut honest);
        assert!(there > 0 && rs.iter().all(|r| r.verdict == Verdict::Proven && r.assumptions.iter().all(|a| !a.contains("was not run"))), "{name}: ran {there} times, {:?}", rs.iter().map(|r| r.to_json()).collect::<Vec<_>>());
        let rs = check_contract(&m, &m.contracts[0], &o, &mut Fake(|x| ok(if x == 7_654_321 { 0 } else { 1 })));
        assert!(rs.iter().all(|r| r.verdict == Verdict::Unknown && r.tool_bug.is_some()), "{name}: {:?}", rs.iter().map(|r| r.verdict).collect::<Vec<_>>());
    }
}
