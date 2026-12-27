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
        Ok(Real { allowed: true, returned: Some(json!(-7)), threw: None, may_fail: false, rules: vec![("e".into(), false)], unsure: vec![], shown: None })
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

/// Returns `f(x) = x` as the model does, apart from `off`, and always calls it "a text".
struct Shows {
    off: i64,
}
impl Program for Shows {
    fn call(&mut self, _: &str, i: &Json) -> Result<Real, RunError> {
        let x = i["x"].as_i64().unwrap();
        Ok(Real { allowed: x == 12345, returned: Some(json!(x + self.off)), threw: None, may_fail: false, rules: vec![("e".into(), false)], unsure: vec![], shown: Some(json!("a text")) })
    }
}

/// The readable form of a result is for messages. Only the exact one is compared with the model.
#[test]
fn a_readable_result_decides_nothing() {
    let mut m = rare();
    m["functions"][2]["body"] = json!([{"return": {"op": "int.lt", "args": [{"var": "r"}, {"int": "0"}]}}]);
    let m = vir::parse_module(&m).unwrap();
    for exhaustive in [0, 10_000_000] {
        let rule = |off| check_contract(&m, &m.contracts[0], &options(exhaustive), &mut Shows { off }).pop().unwrap();
        let same = rule(0);
        assert_eq!((same.verdict, same.actual), (Verdict::Broken, Some(json!("a text"))));
        let other = rule(1);
        assert!(other.verdict == Verdict::Unknown && other.tool_bug.is_some(), "{other:?}");
    }
}

/// The model as the real program, for tests that are not about differences between the two.
struct Model(vir::Module);
impl Program for Model {
    fn call(&mut self, id: &str, i: &Json) -> Result<Real, RunError> {
        engine::check::simulate(&self.0, id, i).ok_or(RunError::Timeout)
    }
}

/// Fails like the model, except for one input: a list with one item that is absent, next to three empty lists.
struct AloneIsFine(Model);
impl Program for AloneIsFine {
    fn call(&mut self, id: &str, i: &Json) -> Result<Real, RunError> {
        let real = self.0.call(id, i)?;
        let alone = *i == json!({"a": [], "b": [], "c": [null], "d": []});
        Ok(if alone { Real { returned: Some(json!(0)), threw: None, rules: vec![("e".into(), false)], ..real } } else { real })
    }
}

#[test]
fn the_inputs_at_the_edge_all_run_for_real() {
    let list = json!({"array": {"elem": {"option": "int"}, "max": 3}});
    let names = ["a", "b", "c", "d"];
    let params: Vec<Json> = names.iter().map(|n| json!([n, list])).collect();
    let ranges: Vec<Json> = names.iter().map(|n| json!([n, {"array_of": {"option_of": {"int_range": ["0", "9"]}}, "min": 0, "max": 3}])).collect();
    let with_result: Vec<Json> = std::iter::once(json!(["r", "int"])).chain(params.iter().cloned()).collect();
    let c = json!({"var": "c"});
    let first = json!({"unwrap": {"index": {"int": "0"}, "of": c}});
    let m = vir::parse_module(&json!({"vir": 1, "language": "t", "frontend": "t", "refusals": [], "functions": [
        {"name": "f", "file": "a", "line": 1, "params": params, "result": "int", "body": [{"return": {"cond": [{"op": "int.eq", "args": [{"len": c}, {"int": "0"}]}, {"int": "1"}, first]}}]},
        {"name": "e", "file": "a", "line": 1, "params": with_result, "result": "bool", "body": [{"return": {"bool": true}}]},
    ], "contracts": [{"id": "c", "function": "f", "file": "a", "line": 1, "inputs": ranges, "requires": [], "ensures": [{"name": "e", "function": "e", "text": ""}]}]}))
    .unwrap();
    let rs = check_contract(&m, &m.contracts[0], &options(0), &mut AloneIsFine(Model(m.clone())));
    assert!(rs.iter().all(|r| r.verdict == Verdict::Unknown && r.tool_bug.is_some()), "{rs:?}");
}

/// `f(x) = body`, with the locals `k` and `n`, one input rule and one rule about the result.
fn looping(body: Json, max: &str, requires: Json, rule: Json) -> Vec<Report> {
    let f = |name: &str, params: Json, result: &str, body: Json| json!({"name": name, "file": "a", "line": 1, "params": params, "result": result, "body": with_locals(body)});
    let m = json!({"vir": 1, "language": "t", "frontend": "t", "refusals": [], "functions": [
        f("f", json!([["x", "int"]]), "int", body), f("q", json!([["x", "int"]]), "bool", requires), f("e", json!([["r", "int"], ["x", "int"]]), "bool", rule),
    ], "contracts": [{"id": "c", "function": "f", "file": "a", "line": 1, "timeout_ms": 3000, "inputs": [["x", {"int_range": ["0", max]}]],
        "requires": [{"name": "q", "function": "q", "text": ""}], "ensures": [{"name": "e", "function": "e", "text": ""}]}]});
    let m = vir::parse_module(&m).unwrap();
    check_contract(&m, &m.contracts[0], &options(0), &mut Model(m.clone()))
}
fn with_locals(body: Json) -> Json {
    let mut all = vec![json!({"let": "k", "type": "int", "value": int(0)}), json!({"let": "n", "type": "int", "value": int(0)})];
    all.extend(body.as_array().unwrap().iter().cloned());
    json!(all)
}
fn int(i: i64) -> Json {
    json!({"int": i.to_string()})
}
fn op(name: &str, a: Json, b: Json) -> Json {
    json!({"op": name, "args": [a, b]})
}
fn var(x: &str) -> Json {
    json!({"var": x})
}
/// Counts `k` down to 0 and does `body` each time.
fn repeat(times: Json, body: Json) -> Vec<Json> {
    vec![json!({"set": "k", "value": times}), json!({"while": op("int.lt", int(0), var("k")), "step": [], "body": [body, {"set": "k", "value": op("int.sub", var("k"), int(1))}]})]
}

/// Only inputs for which the input rule loops 37 times are allowed. That is more than the solver sees, but not more than nothing.
#[test]
fn a_long_loop_in_an_input_rule_is_not_a_contradiction() {
    let mut rule = vec![json!({"set": "n", "value": int(0)})];
    rule.extend(repeat(json!({"op": "int.floordiv", "args": [var("x"), int(1_000_000)]}), json!({"set": "n", "value": op("int.add", var("n"), int(1))})));
    rule.push(json!({"return": op("int.eq", var("n"), int(37))}));
    let r = looping(json!([{"return": var("x")}]), "1000000000000", json!(rule), json!([{"return": op("int.le", int(0), var("r"))}]));
    assert!(r.iter().all(|r| r.verdict == Verdict::Unknown && r.reason.as_ref().unwrap().contains("unroll")), "{r:?}");
}

/// A loop over the hours of a day is certain to do more rounds than the usual limit. Then the solver can follow it.
#[test]
fn a_loop_that_is_certain_to_go_on_is_followed() {
    let count = |times, last| {
        let mut body = repeat(times, json!({"set": "n", "value": op("int.add", var("n"), int(1))}));
        body.push(json!({"return": last}));
        json!(body)
    };
    let yes = || json!([{"return": {"bool": true}}]);
    let max = "1000000000000";
    let verdicts = |r: &[Report]| r.iter().map(|r| r.verdict).collect::<Vec<_>>();
    // `n + x` after 24 rounds. One input is wrong, and nobody finds it by trying.
    let r = looping(count(int(24), op("int.add", var("n"), var("x"))), max, yes(), json!([{"return": op("int.eq", var("r"), op("int.add", var("x"), int(24)))}]));
    assert_eq!(verdicts(&r), [Verdict::Proven, Verdict::Proven], "{r:?}");
    let r = looping(count(int(24), op("int.add", var("n"), var("x"))), max, yes(), json!([{"return": {"op": "bool.not", "args": [op("int.eq", var("r"), int(909_349_024))]}}]));
    assert_eq!(verdicts(&r), [Verdict::Proven, Verdict::Broken], "{r:?}");
    // Too long even for that. Then nothing was checked, which isn't "holds up to a limit".
    let r = looping(count(int(5000), var("n")), max, yes(), json!([{"return": op("int.lt", var("r"), int(9000))}]));
    assert!(r.iter().all(|r| r.verdict == Verdict::Unknown && r.reason.as_ref().unwrap().contains("nothing was checked")), "{r:?}");
    // The rule loops too long, and the function doesn't.
    let r = looping(json!([{"return": var("x")}]), max, yes(), count(int(5000), op("int.eq", var("n"), int(5000))));
    assert_eq!(verdicts(&r), [Verdict::Proven, Verdict::Unknown], "{r:?}");
    // Some inputs stay within the limit.
    let r = looping(count(var("x"), var("n")), max, yes(), json!([{"return": op("int.eq", var("r"), var("x"))}]));
    assert_eq!(verdicts(&r), [Verdict::Bounded, Verdict::Bounded], "{r:?}");
}

/// Loops in loops, and numbers that double their length in each round, must end after a while.
#[test]
fn a_huge_calculation_ends() {
    let start = std::time::Instant::now();
    let yes = json!([{"return": {"bool": true}}]);
    let small = json!([{"return": op("int.lt", var("r"), int(5))}]);
    let mut square = vec![json!({"set": "n", "value": int(3)})];
    square.extend(repeat(var("x"), json!({"set": "n", "value": op("int.mul", var("n"), var("n"))})));
    square.push(json!({"return": op("int.floormod", var("n"), int(5))}));
    let r = looping(json!(square), "60", yes.clone(), small.clone());
    assert!(r[1].verdict == Verdict::Bounded || r[1].verdict == Verdict::Unknown, "{r:?}");
    let mut deep = json!({"set": "n", "value": op("int.floormod", op("int.add", var("n"), int(1)), int(5))});
    for _ in 0..2 {
        // The inner loop has its own counter, `x`, which starts again from a million each time.
        deep = json!({"while": op("int.lt", int(0), var("x")), "step": [], "body": [deep, {"set": "x", "value": op("int.sub", var("x"), int(1))}]});
    }
    let mut twice = vec![json!({"set": "n", "value": int(0)})];
    twice.extend(repeat(var("x"), json!({"if": {"bool": true}, "then": [{"set": "x", "value": int(1_000_000)}, deep], "else": []})));
    twice.push(json!({"return": var("n")}));
    let r = looping(json!(twice), "1000000", yes, small);
    assert!(r[1].verdict != Verdict::Proven && r[1].verdict != Verdict::Broken, "{r:?}");
    assert!(start.elapsed().as_secs() < 60, "{:?}", start.elapsed());
}

/// Both names become `c/n-200`. The one that can't be read is broken, and must not take the place of the other.
#[test]
fn rules_with_nearly_the_same_name_stay_apart() {
    struct Both;
    impl Program for Both {
        fn call(&mut self, _: &str, i: &Json) -> Result<Real, RunError> {
            let rules = vec![("n < 200".into(), true), ("n > 200".into(), false)];
            Ok(Real { allowed: true, returned: Some(i["x"].clone()), threw: None, may_fail: false, rules, unsure: vec![], shown: None })
        }
    }
    let mut m = rare();
    m["contracts"][0]["requires"] = json!([]);
    m["contracts"][0]["ensures"] = json!([{"name": "n < 200", "function": "e", "text": "a"}, {"name": "n > 200", "function": "odd", "text": "b"}]);
    m["refusals"] = json!([{"function": "odd", "file": "a", "line": 1, "reason": "no"}]);
    let m = vir::parse_module(&m).unwrap();
    let r = check_contract(&m, &m.contracts[0], &options(0), &mut Both);
    let got: Vec<_> = r[1..].iter().map(|r| (r.rule.as_str(), r.verdict)).collect();
    assert_eq!(got, [("n < 200", Verdict::Proven), ("n > 200", Verdict::Broken)]);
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
        Ok(Real { allowed: true, returned: Some(i["x"].clone()), threw: None, may_fail: false, rules: vec![("e".into(), true)], unsure: vec![], shown: None })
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
        Ok(Real { allowed: true, returned: Some(i["x"].clone()), threw: None, may_fail: false, rules: vec![("e".into(), !minus)], unsure: vec![], shown: None })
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
        Ok(Real { allowed: true, returned: Some(json!(r)), threw: None, may_fail: false, rules: vec![("one".into(), r == 1)], unsure: vec![], shown: None })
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
        Ok(Real { allowed: true, returned: None, threw: Some("no".into()), may_fail: false, rules: vec![], unsure: vec![], shown: None })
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
        let ok = |r: i64| Real { allowed: true, returned: Some(json!(r)), threw: None, may_fail: true, rules: vec![("one".into(), r == 1)], unsure: vec![], shown: None };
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
