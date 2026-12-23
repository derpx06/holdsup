//! Random programs, checked two ways: by the engine, and by running every allowed input on the interpreter.
//!
//! `HOLDSUP_ROUNDS` sets how many programs are made, and `HOLDSUP_SEED` where to start.

use engine::inputs::{Rng, count, from_json, nth, to_json};
use engine::runner::{Program, Real, RunError};
use engine::{Options, Verdict, check::check_contract};
use serde_json::{Value as Json, json};
use std::time::Duration;
use vir::{Contract, Module};
use vir_interp::{Outcome, Value, run};

/// Stands in for the real program by running the model itself.
struct Model<'a>(&'a Module);
impl Program for Model<'_> {
    fn call(&mut self, id: &str, inputs: &Json) -> Result<Real, RunError> {
        let c = self.0.contracts.iter().find(|c| c.id == id).unwrap();
        let v: Vec<Value> = c.inputs.iter().map(|(n, d)| from_json(&inputs[n], &d.ty()).unwrap()).collect();
        Ok(judge(self.0, c, &v).0)
    }
}

/// What the contract says about one input, and whether the engine's limits would cut it off.
fn judge(m: &Module, c: &Contract, v: &[Value]) -> (Real, bool) {
    let limited = std::cell::Cell::new(false);
    let ask = |f: &Result<usize, vir::Refusal>, args: Vec<Value>| {
        limited.set(limited.get() || run(m, *f.as_ref().unwrap(), args.clone(), c.unroll) == Outcome::Limit);
        run(m, *f.as_ref().unwrap(), args, 100_000)
    };
    let yes = Outcome::Return(Value::Bool(true));
    let mut real = Real { allowed: c.requires.iter().all(|r| ask(&r.function, v.to_vec()) == yes), returned: None, threw: None, may_fail: false, rules: vec![], unsure: vec![] };
    if real.allowed {
        match ask(&c.function, v.to_vec()) {
            Outcome::Return(x) => {
                for r in &c.ensures {
                    let args = std::iter::once(x.clone()).chain(v.iter().cloned()).collect();
                    real.rules.push((r.name.clone(), ask(&r.function, args) == yes));
                }
                real.returned = Some(to_json(&x, &m.functions[*c.function.as_ref().unwrap()].result));
            }
            Outcome::Fail { msg, .. } => {
                real.threw = Some(msg);
                real.may_fail = c.may_fail.as_ref().is_some_and(|r| ask(&r.function, v.to_vec()) == yes);
            }
            // An array outgrew the model, so nobody can say.
            Outcome::Limit => limited.set(true),
            other => panic!("{other:?}"),
        }
    }
    (real, limited.get())
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum K {
    F,
    I,
    B,
    /// 8 bits, signed.
    W,
    Fs,
    Of,
}
fn ty(k: K) -> Json {
    match k {
        K::F => json!("f64"),
        K::I => json!("int"),
        K::B => json!("bool"),
        K::W => json!({"bv": {"bits": 8, "signed": true}}),
        K::Fs => json!({"array": {"elem": "f64", "max": 3}}),
        K::Of => json!({"option": "f64"}),
    }
}

struct Gen {
    rng: Rng,
    vars: Vec<(String, K)>,
    names: usize,
    loops: usize,
}

impl Gen {
    fn pick<'a, X>(&mut self, xs: &'a [X]) -> &'a X {
        &xs[self.rng.below(xs.len())]
    }
    fn fresh(&mut self) -> String {
        self.names += 1;
        format!("v{}", self.names)
    }
    fn literal(&mut self, k: K) -> Json {
        match k {
            K::F => {
                let x = *self.pick(&[0.0, -0.0, 1.0, 2.0, -1.0, 0.5, 3.0, 0.1, 10.0, f64::NAN, f64::INFINITY]);
                json!({"f64": format!("0x{:016x}", x.to_bits())})
            }
            K::I => json!({"int": (self.rng.below(9) as i64 - 4).to_string()}),
            K::B => json!({"bool": self.rng.below(2) == 1}),
            K::W => json!({"bv": self.pick(&["0", "1", "-1", "5", "127", "-128"]), "bits": 8, "signed": true}),
            K::Fs => {
                let xs: Vec<Json> = (0..self.rng.below(3)).map(|_| self.literal(K::F)).collect();
                json!({"array": xs, "elem": "f64", "max": 3})
            }
            K::Of => json!({"none": "f64"}),
        }
    }
    fn expr(&mut self, k: K, depth: usize) -> Json {
        let vars: Vec<String> = self.vars.iter().filter(|v| v.1 == k).map(|v| v.0.clone()).collect();
        if !vars.is_empty() && self.rng.below(if depth == 0 { 5 } else { 3 }) > 0 && (depth == 0 || self.rng.below(2) == 0) {
            return json!({"var": self.pick(&vars)});
        }
        if depth == 0 {
            return self.literal(k);
        }
        let d = depth - 1;
        match self.rng.below(12) {
            0 => return json!({"cond": [self.expr(K::B, d), self.expr(k, d), self.expr(k, d)]}),
            1 => {
                let (n, kind) = (self.fresh(), *self.pick(&[K::F, K::I, K::B]));
                let value = self.expr(kind, d);
                self.vars.push((n.clone(), kind));
                let body = self.expr(k, d);
                self.vars.pop();
                return json!({"let_in": n, "value": value, "in": body});
            }
            _ => {}
        }
        let op = |name: &str, args: Vec<Json>| json!({"op": name, "args": args});
        match k {
            K::F => match self.rng.below(9) {
                0..=3 => {
                    let n = *self.pick(&["f64.add", "f64.sub", "f64.mul", "f64.div", "f64.js_min", "f64.js_max", "f64.add", "f64.sub"]);
                    op(n, vec![self.expr(K::F, d), self.expr(K::F, d)])
                }
                4 | 5 => {
                    let n = *self.pick(&["f64.neg", "f64.abs", "f64.floor", "f64.ceil", "f64.trunc", "f64.js_round"]);
                    op(n, vec![self.expr(K::F, d)])
                }
                6 => json!({"index": self.expr(K::I, d), "of": self.expr(K::Fs, 0)}),
                7 => json!({"unwrap": self.expr(K::Of, d)}),
                _ => op("int.to_f64", vec![self.expr(K::I, d)]),
            },
            K::I => match self.rng.below(7) {
                0..=2 => {
                    let n = *self.pick(&["int.add", "int.sub", "int.mul"]);
                    op(n, vec![self.expr(K::I, d), self.expr(K::I, d)])
                }
                3 => {
                    let n = *self.pick(&["int.floordiv", "int.floormod", "int.truncdiv", "int.truncmod"]);
                    op(n, vec![self.expr(K::I, d), self.expr(K::I, 0)])
                }
                4 => json!({"len": self.expr(K::Fs, 0)}),
                5 => op("bv.to_int", vec![self.expr(K::W, d)]),
                _ => op("int.neg", vec![self.expr(K::I, d)]),
            },
            K::B => match self.rng.below(8) {
                0 | 1 => {
                    let n = *self.pick(&["f64.lt", "f64.le", "f64.eq", "f64.same"]);
                    op(n, vec![self.expr(K::F, d), self.expr(K::F, d)])
                }
                2 | 3 => {
                    let n = *self.pick(&["int.lt", "int.le", "int.eq"]);
                    op(n, vec![self.expr(K::I, d), self.expr(K::I, d)])
                }
                4 => json!({"and": [self.expr(K::B, d), self.expr(K::B, d)]}),
                5 => json!({"or": [self.expr(K::B, d), self.expr(K::B, d)]}),
                6 => json!({"is_some": self.expr(K::Of, d)}),
                _ => op("bool.not", vec![self.expr(K::B, d)]),
            },
            K::W => {
                let n = *self.pick(&["bv.add", "bv.sub", "bv.mul", "bv.and", "bv.or", "bv.xor", "bv.div", "bv.rem"]);
                op(n, vec![self.expr(K::W, d), self.expr(K::W, 0)])
            }
            K::Fs => {
                let xs: Vec<Json> = (0..self.rng.below(4)).map(|_| self.expr(K::F, d)).collect();
                json!({"array": xs, "elem": "f64", "max": 3})
            }
            K::Of => json!({"some": self.expr(K::F, d)}),
        }
    }
    fn block(&mut self, depth: usize, looping: bool) -> Vec<Json> {
        let before = self.vars.len();
        let out = (0..1 + self.rng.below(3)).flat_map(|_| self.stmt(depth, looping)).collect();
        self.vars.truncate(before);
        out
    }
    fn stmt(&mut self, depth: usize, looping: bool) -> Vec<Json> {
        let kinds = [K::F, K::F, K::I, K::B, K::W, K::Fs, K::Of];
        match self.rng.below(if depth == 0 { 6 } else { 11 }) {
            0 | 1 => {
                let (n, k) = (self.fresh(), *self.pick(&kinds));
                let value = self.expr(k, 2);
                self.vars.push((n.clone(), k));
                vec![json!({"let": n, "type": ty(k), "value": value})]
            }
            2 | 3 => {
                let vars = self.vars.clone();
                let (n, k) = self.pick(&vars).clone();
                vec![json!({"set": n, "value": self.expr(k, 2)})]
            }
            4 => {
                let arrays: Vec<String> = self.vars.iter().filter(|v| v.1 == K::Fs).map(|v| v.0.clone()).collect();
                if arrays.is_empty() {
                    return vec![];
                }
                let xs = self.pick(&arrays).clone();
                if self.rng.below(2) == 0 { vec![json!({"push": xs, "value": self.expr(K::F, 1)})] } else { vec![json!({"set_index": xs, "index": self.expr(K::I, 1), "value": self.expr(K::F, 1)})] }
            }
            5 => match self.rng.below(5) {
                0 if looping => vec![json!({"break": true})],
                1 if looping => vec![json!({"continue": true})],
                2 => vec![json!({"assert": self.expr(K::B, 1), "msg": "no"})],
                _ => vec![],
            },
            6..=8 => {
                let c = self.expr(K::B, 2);
                let (mut a, b) = (self.block(depth - 1, looping), self.block(depth - 1, looping));
                match self.rng.below(5) {
                    0 => a.push(json!({"return": self.expr(K::F, 1)})),
                    1 => a.push(json!({"fail": "throw", "msg": "oops"})),
                    _ => {}
                }
                vec![json!({"if": c, "then": a, "else": b})]
            }
            _ if self.loops < 2 => {
                self.loops += 1;
                // Counts to a small bound, so that it always ends. Sometimes it goes past the unrolling.
                let i = self.fresh();
                let to = if self.rng.below(4) == 0 { self.expr(K::I, 0) } else { json!({"int": self.rng.below(4).to_string()}) };
                let bound = json!({"cond": [{"op": "int.lt", "args": [{"int": "9"}, to]}, {"int": "9"}, to]});
                let end = self.fresh();
                let body = self.block(depth - 1, true);
                vec![
                    json!({"let": end, "type": "int", "value": bound}),
                    json!({"let": i, "type": "int", "value": {"int": "0"}}),
                    json!({"while": {"op": "int.lt", "args": [{"var": i}, {"var": end}]}, "body": body, "step": [{"set": i, "value": {"op": "int.add", "args": [{"var": i}, {"int": "1"}]}}]}),
                ]
            }
            _ => vec![],
        }
    }
}

fn program(seed: u64) -> Json {
    let mut g = Gen { rng: Rng::new(seed), vars: vec![], names: 0, loops: 0 };
    let ranges = [
        (K::F, json!({"f64_whole": ["-2", "3"]})),
        (K::I, json!({"int_range": ["-3", "3"]})),
        (K::B, json!({"bool_any": true})),
        (K::W, json!({"bv_range": ["-128", "-124"], "bits": 8, "signed": true})),
        (K::Fs, json!({"array_of": {"f64_whole": ["0", "2"]}, "min": 0, "max": 2})),
        (K::Of, json!({"option_of": {"f64_whole": ["-1", "1"]}})),
    ];
    let inputs: Vec<(String, K, Json)> = (0..1 + g.rng.below(3)).map(|i| {
        let (k, d) = g.pick(&ranges).clone();
        (format!("x{i}"), k, d)
    }).collect();
    let params: Vec<Json> = inputs.iter().map(|(n, k, _)| json!([n, ty(*k)])).collect();
    let start: Vec<(String, K)> = inputs.iter().map(|(n, k, _)| (n.clone(), *k)).collect();
    let mut functions = Vec::new();
    let mut add = |name: &str, params: Vec<Json>, result: &str, body: Vec<Json>| functions.push(json!({"name": name, "file": "f", "line": 1, "params": params, "result": result, "body": body}));
    g.vars = start.clone();
    let mut body: Vec<Json> = (0..2 + g.rng.below(3)).flat_map(|_| g.stmt(2, false)).collect();
    body.push(json!({"return": g.expr(K::F, 2)}));
    add("f", params.clone(), "f64", body);
    let rule = |n: &str| json!({"name": n, "function": n, "text": ""});
    let mut rules = [vec![], vec![], vec![]];
    for (i, n) in ["q", "m", "e1", "e2"].iter().enumerate() {
        if i < 2 && g.rng.below(3) > 0 {
            continue;
        }
        g.vars = start.clone();
        let mut ps = params.clone();
        if i >= 2 {
            ps.insert(0, json!(["r", "f64"]));
            g.vars.push(("r".into(), K::F));
        }
        let e = g.expr(K::B, 3);
        add(n, ps, "bool", vec![json!({"return": e})]);
        rules[i.min(2)].push(rule(n));
    }
    let [q, m, e] = rules;
    json!({"vir": 1, "language": "t", "frontend": "t", "functions": functions, "refusals": [], "contracts": [{
        "id": "c", "function": "f", "file": "f", "line": 1, "inputs": inputs.iter().map(|(n, _, d)| json!([n, d])).collect::<Vec<_>>(),
        "requires": q, "ensures": e, "may_fail": m.first(), "unroll": 1 + g.rng.below(6), "timeout_ms": 3000,
    }]})
}

#[test]
fn the_engine_agrees_with_trying_every_input() {
    let env = |n: &str, d: u64| std::env::var(n).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let (rounds, first) = (env("HOLDSUP_ROUNDS", 400), env("HOLDSUP_SEED", 0));
    let z3 = std::env::var("HOLDSUP_Z3").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../.tools/bin/z3").into());
    // One sample and no exhaustive run, so that the solver has to do the work.
    let o = Options { solver: smt::solve::Solver { z3: z3.into(), memory_mb: 1024, dump: None, cache: None, second: None }, timeout: Some(Duration::from_secs(3)), samples: 1, agreement: 1, exhaustive: 0, try_unread: 0 };
    let next = std::sync::atomic::AtomicU64::new(first);
    let tally = std::sync::Mutex::new((std::collections::BTreeMap::<&str, usize>::new(), Vec::<String>::new()));
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| (n.get() / 2).max(1)) {
            s.spawn(|| {
                loop {
                    let seed = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if seed >= first + rounds {
                        return;
                    }
                    let raw = program(seed);
                    let m = vir::parse_module(&raw).unwrap_or_else(|e| panic!("seed {seed}: {e}\n{raw:#}"));
                    let c = &m.contracts[0];
                    let total: u64 = c.inputs.iter().map(|d| count(&d.1).unwrap()).product();
                    // Whether each rule is broken, and whether it is by an input that stays within the limits.
                    let mut truth = vec![(false, false); 1 + c.ensures.len()];
                    let (mut allowed, mut limited, mut returns) = (false, false, false);
                    for mut i in 0..total {
                        let v: Vec<Value> = c.inputs.iter().map(|d| nth(&d.1, &mut i)).collect();
                        let (r, l) = judge(&m, c, &v);
                        allowed |= r.allowed;
                        limited |= l;
                        returns |= r.allowed && r.threw.is_none();
                        let broken = std::iter::once(r.threw.is_some() && !r.may_fail).chain(r.rules.iter().map(|r| !r.1));
                        for (t, b) in truth.iter_mut().zip(broken) {
                            *t = (t.0 || b, t.1 || (b && !l));
                        }
                    }
                    for (i, (r, wrong)) in check_contract(&m, c, &o, &mut Model(&m)).iter().zip(&truth).enumerate() {
                        let (wrong, wrong_within) = wrong;
                        let ok = match r.verdict {
                            Verdict::Proven => allowed && !wrong && (i == 0 || returns),
                            // Past the limit there may be a bug that it did not see.
                            Verdict::Bounded => allowed && limited && !wrong_within,
                            Verdict::Broken => *wrong,
                            Verdict::Vacuous => !allowed || (i > 0 && !returns),
                            Verdict::Unknown => r.tool_bug.is_none(),
                            Verdict::Tested | Verdict::Error => false,
                        };
                        let mut t = tally.lock().unwrap();
                        *t.0.entry(r.verdict.name()).or_default() += 1;
                        if !ok {
                            t.1.push(format!("seed {seed}, {}: {} but broken={wrong} allowed={allowed} returns={returns} limited={limited} {:?}", r.rule, r.verdict.name(), r.reason));
                        }
                    }
                }
            });
        }
    });
    let (counts, wrong) = tally.into_inner().unwrap();
    println!("{counts:?}");
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong[..wrong.len().min(12)].join("\n"));
}
