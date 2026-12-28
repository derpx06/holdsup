//! How much does a contract notice? Plants small bugs in the model of the function, one at a time, and checks the contract again.

use crate::langs::Problem;
use crate::show::{Style, value};
use crate::work::{Found, Settings};
use engine::check::{breaks_on_samples, check_contract};
use engine::relate::{Difference, differ};
use engine::runner::ModelProgram;
use engine::texts;
use engine::{Options, Verdict};
use serde_json::{Value as Json, json};
use std::collections::BTreeSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// How many times the time limit for one change is there for all changes of a contract. That is a minute, if nobody asks for more.
const PATIENCE: u32 = 20;

pub struct Strength {
    pub id: String,
    pub function: String,
    /// Why nothing was tried.
    pub skipped: Option<String>,
    pub caught: usize,
    pub undecided: usize,
    /// Changes that there was no time for.
    pub untried: usize,
    /// Changes that make no difference for any allowed input.
    pub harmless: usize,
    pub missed: Vec<Missed>,
}
pub struct Missed {
    pub line: u64,
    pub change: String,
    pub example: Difference,
    /// The same with texts as texts, for people.
    pub readable: Difference,
}

impl Strength {
    fn tried(&self) -> usize {
        self.caught + self.missed.len()
    }
    /// `UNDECIDED` unless most of the changes were decided: a contract that caught 1 of 50 is not known to be strong. Nor is one that would
    /// miss a change that nobody tried.
    pub fn answer(&self) -> &'static str {
        match self {
            _ if self.skipped.is_some() => "SKIPPED",
            _ if !self.missed.is_empty() => "WEAK",
            _ if self.caught > self.undecided && self.untried == 0 => "STRONG",
            _ => "UNDECIDED",
        }
    }
    pub fn to_json(&self) -> Json {
        let missed: Vec<Json> = self.missed.iter().map(|m| json!({"line": m.line, "change": m.change, "input": m.example.input, "correct": m.example.results.0, "accepted": m.example.results.1})).collect();
        json!({"id": self.id, "function": self.function, "answer": self.answer(), "skipped": self.skipped, "caught": self.caught, "missed": missed, "undecided": self.undecided, "untried": self.untried, "harmless": self.harmless})
    }
    pub fn text(&self, st: Style) -> String {
        if let Some(why) = &self.skipped {
            return format!("{} {}\n    {}\n", st.dim("· SKIPPED"), st.bold(&texts::in_line(&self.id)), texts::lines(why));
        }
        let (v, word) = match self.answer() {
            "STRONG" => (Verdict::Proven, "✓ STRONG "),
            "WEAK" => (Verdict::Bounded, "~ WEAK   "),
            _ => (Verdict::Unknown, "? UNDECIDED"),
        };
        let mut out = format!("{} {}\n    {} of {} deliberate bugs caught", st.verdict(v, word), st.bold(&texts::in_line(&self.id)), self.caught, self.tried());
        if self.undecided > 0 {
            out += &format!(", {} undecided", self.undecided);
        }
        if self.untried > 0 {
            out += &format!(". There was no time for {} more, and the contract may miss those. A higher `--timeout` gives more", self.untried);
        } else if self.answer() == "UNDECIDED" {
            out += ". That says nothing about the contract. Smaller ranges or a higher `--timeout` can help";
        }
        out.push('\n');
        // One example per line of code says enough.
        let mut lines = BTreeSet::new();
        for m in self.missed.iter().filter(|m| lines.insert(m.line)).take(5) {
            let args = m.readable.input.as_object().into_iter().flatten().map(|(k, v)| format!("{k}: {}", value(v))).collect::<Vec<_>>().join(", ");
            let did = |r: &Option<Json>| r.as_ref().map_or("failed".to_owned(), |r| format!("returned {}", value(r)));
            out += &format!("    If {}({args}) {}, this contract would still pass. Now it {}.\n", texts::in_line(&self.function), did(&m.readable.results.1), did(&m.readable.results.0));
            out += &format!("      {}\n", st.dim(&format!("line {}: {}", m.line, texts::lines(&m.change))));
        }
        out
    }
}

/// 0 only if something was measured, and all of that is strong. 3 if not all of it could be read.
pub fn exit_code(all: &[Strength], errors: &[Problem]) -> i32 {
    if !errors.is_empty() {
        return 3;
    }
    let has = |a: &str| all.iter().any(|s| s.answer() == a);
    if has("STRONG") && !has("WEAK") && !has("UNDECIDED") { 0 } else { 2 }
}

pub fn run(found: Found, set: &Settings) -> Result<(Vec<Strength>, Vec<Problem>), String> {
    let o = Options { solver: set.solver()?, timeout: Some(set.timeout.unwrap_or(Duration::from_secs(3))), samples: 200, agreement: 1, exhaustive: 20_000, try_unread: 0 };
    let (mut out, mut errors) = (Vec::new(), Vec::new());
    for (lang, files) in found {
        if lang.frontend.is_empty() {
            out.push(Strength { id: lang.name.into(), function: String::new(), skipped: Some("holdsup can't read this language, so it can't change the code".into()), caught: 0, undecided: 0, untried: 0, harmless: 0, missed: vec![] });
            continue;
        }
        let p = lang.read(&set.root, &files, set.timeout)?;
        for i in 0..p.module.contracts.len() {
            out.push(one(&p.raw, &p.module, i, &o));
        }
        errors.extend(p.errors);
    }
    Ok((out, errors))
}

fn one(raw: &Json, m: &vir::Module, index: usize, o: &Options) -> Strength {
    let c = &m.contracts[index];
    let mut s = Strength { id: c.id.clone(), function: c.label.clone(), skipped: None, caught: 0, undecided: 0, untried: 0, harmless: 0, missed: vec![] };
    let holds = |v: Verdict| matches!(v, Verdict::Proven | Verdict::Bounded);
    let result = raw["functions"].as_array().into_iter().flatten().find(|f| f["name"] == c.function_name.as_str()).map_or(Json::Null, |f| f["result"].clone());
    let readable = |d: &Difference| {
        let text = |r: &Option<Json>| r.as_ref().map(|r| texts::result(&result, r));
        Difference { input: texts::inputs(&c.inputs, &d.input), results: (text(&d.results.0), text(&d.results.1)) }
    };
    let first = check_contract(m, c, o, &mut ModelProgram(m));
    if let Some(r) = first.iter().find(|r| !holds(r.verdict)) {
        s.skipped = Some(format!("\"{}\" is {}, so there is nothing to measure yet", r.rule, r.verdict.name()));
        return s;
    }
    let changes = mutations(raw, &c.function_name);
    // From all parts of the code, in case there isn't time for every change.
    let step = changes.len().div_ceil(50).max(1);
    let changes: Vec<&Change> = (0..step).flat_map(|i| changes.iter().skip(i).step_by(step)).collect();

    let begun = Instant::now();
    let limit = o.timeout.expect("set") * PATIENCE;
    let (next, tally) = (AtomicUsize::new(0), Mutex::new(&mut s));
    std::thread::scope(|scope| {
        for _ in 0..3 {
            let thread = std::thread::Builder::new().stack_size(engine::STACK);
            let work = || {
                while let Some(ch) = changes.get(next.fetch_add(1, Ordering::Relaxed)) {
                    if begun.elapsed() > limit {
                        tally.lock().expect("no panic").untried += 1;
                        continue;
                    }
                    let result = attempt(raw, c, ch, index, o);
                    let mut s = tally.lock().expect("no panic");
                    match result {
                        Outcome::Caught => s.caught += 1,
                        Outcome::Harmless => s.harmless += 1,
                        Outcome::Undecided => s.undecided += 1,
                        Outcome::Missed(example) => s.missed.push(Missed { line: ch.line, change: ch.what.clone(), readable: readable(&example), example }),
                    }
                }
            };
            thread.spawn_scoped(scope, work).expect("the system can start a thread");
        }
    });
    s.missed.sort_by(|a, b| (a.line, &a.change).cmp(&(b.line, &b.change)));
    if s.tried() + s.undecided + s.untried == 0 {
        s.skipped = Some("there is nothing in this function to change that would make a difference".into());
    }
    s
}

enum Outcome {
    Caught,
    Harmless,
    Undecided,
    Missed(Difference),
}

fn attempt(raw: &Json, c: &vir::Contract, ch: &Change, index: usize, o: &Options) -> Outcome {
    // The changed copy gets names of its own, so that rules which call the same helpers keep the real ones.
    let mut j = raw.clone();
    let functions = j["functions"].as_array_mut().expect("a list");
    let mut copies: Vec<Json> = functions.iter().filter(|f| ch.reach.iter().any(|r| f["name"] == r.as_str())).cloned().collect();
    for f in &mut copies {
        if f["name"] == ch.function.as_str() {
            *f.pointer_mut(&ch.at).expect("found there") = ch.new.clone();
        }
        let name = format!("{}\u{1}", f["name"].as_str().unwrap_or(""));
        f["name"] = json!(name);
        point_to_copies(&mut f["body"], &ch.reach);
    }
    let changed = format!("{}\u{1}", c.function_name);
    functions.extend(copies);
    let Ok(both) = vir::parse_module(&j) else { return Outcome::Undecided };
    let Some(g) = both.functions.iter().position(|f| f.name == changed) else { return Outcome::Undecided };
    let original = &both.contracts[index];
    let mutant = vir::Contract { function: Ok(g), ..original.clone() };
    let mut m2 = both.clone();
    m2.contracts[index] = mutant.clone();
    match breaks_on_samples(&m2, &mutant, 500) {
        Some(true) => return Outcome::Caught,
        None => return Outcome::Undecided,
        Some(false) => {}
    }
    let reports = check_contract(&m2, &mutant, o, &mut ModelProgram(&m2));
    if reports.iter().any(|r| r.verdict == Verdict::Broken) {
        return Outcome::Caught;
    }
    match differ(&both, original, g, &o.solver, o.timeout.expect("set"), o.exhaustive) {
        Some(None) => Outcome::Harmless,
        Some(Some(d)) if reports.iter().all(|r| r.verdict == Verdict::Proven) => Outcome::Missed(d),
        _ => Outcome::Undecided,
    }
}

fn point_to_copies(j: &mut Json, reach: &[String]) {
    match j {
        Json::Array(xs) => xs.iter_mut().for_each(|x| point_to_copies(x, reach)),
        Json::Object(o) => {
            for (k, v) in o.iter_mut() {
                match v {
                    Json::String(f) if k == "call" && reach.contains(f) => f.push('\u{1}'),
                    _ => point_to_copies(v, reach),
                }
            }
        }
        _ => {}
    }
}

struct Change {
    function: String,
    /// Every function that the changed one is reached through.
    reach: Vec<String>,
    /// Where in the function's JSON.
    at: String,
    new: Json,
    line: u64,
    what: String,
}

fn mutations(raw: &Json, target: &str) -> Vec<Change> {
    let functions = raw["functions"].as_array().map(Vec::as_slice).unwrap_or_default();
    let mut reach = vec![target.to_owned()];
    let mut i = 0;
    while i < reach.len() {
        if let Some(f) = functions.iter().find(|f| f["name"] == reach[i].as_str()) {
            calls(&f["body"], &mut reach);
        }
        i += 1;
    }
    let mut out = Vec::new();
    // A function that does none of the work: a rule that lets one of these pass says little.
    if let Some(f) = functions.iter().find(|f| f["name"] == target) {
        let result = &f["result"];
        let typed = |v: Json| (v, "0".to_owned());
        let nothing = match result.as_str() {
            Some("int") => vec![typed(json!({"int": "0"}))],
            Some("f64") => vec![typed(json!({"f64": "0x0000000000000000"}))],
            Some("bool") => vec![(json!({"bool": false}), "false".into()), (json!({"bool": true}), "true".into())],
            _ => result["bv"].as_object().map(|bv| typed(json!({"bv": "0", "bits": bv["bits"], "signed": bv["signed"]}))).into_iter().collect(),
        };
        let mut instead: Vec<(Json, String)> = nothing.into_iter().map(|(v, shown)| (v, format!("returns {shown} whatever the inputs are"))).collect();
        for p in f["params"].as_array().into_iter().flatten().filter(|p| p[1] == *result) {
            let name = p[0].as_str().unwrap_or("");
            // The reader tells apart variables of one name with a number behind a `$`.
            let written = name.split('$').next().unwrap_or(name);
            instead.push((json!({"var": name}), format!("returns `{written}` whatever the other inputs are")));
        }
        let line = f["line"].as_u64().unwrap_or(0);
        out.extend(instead.into_iter().map(|(v, what)| Change { function: target.to_owned(), reach: reach.clone(), at: "/body".into(), new: json!([{"return": v}]), line, what }));
    }
    // Not in what stands for a part of the language, such as `trim`: that is no code of the project. Its name starts with `(built in`, or
    // has no `#` as the name of a function from a file has.
    let is_own = |f: &&Json| f["name"].as_str().is_some_and(|n| n.contains('#') && !n.starts_with("(built in"));
    for f in functions.iter().filter(is_own).filter(|f| reach.iter().any(|r| f["name"] == r.as_str())) {
        let mut found = Vec::new();
        visit(&f["body"], "/body".into(), f["line"].as_u64().unwrap_or(0), &mut found);
        out.extend(found.into_iter().map(|(at, new, line, what)| Change { function: f["name"].as_str().unwrap_or("").to_owned(), reach: reach.clone(), at, new, line, what }));
    }
    out
}

fn calls(j: &Json, out: &mut Vec<String>) {
    match j {
        Json::Array(xs) => xs.iter().for_each(|x| calls(x, out)),
        Json::Object(o) => {
            if let Some(f) = o.get("call").and_then(Json::as_str)
                && !out.iter().any(|x| x == f)
            {
                out.push(f.to_owned());
            }
            o.values().for_each(|v| calls(v, out));
        }
        _ => {}
    }
}

const SWAPS: &[(&str, &str, &str)] = &[
    ("lt", "le", "`<=` instead of `<`"),
    ("le", "lt", "`<` instead of `<=`"),
    ("add", "sub", "`-` instead of `+`"),
    ("sub", "add", "`+` instead of `-`"),
    ("mul", "add", "`+` instead of `*`"),
    ("div", "mul", "`*` instead of `/`"),
    ("floordiv", "mul", "`*` instead of the division"),
    ("truncdiv", "mul", "`*` instead of the division"),
    ("floormod", "floordiv", "the quotient instead of the remainder"),
    ("truncmod", "truncdiv", "the quotient instead of the remainder"),
    ("rem", "div", "the quotient instead of the remainder"),
    ("floor", "ceil", "rounding up instead of down"),
    ("ceil", "floor", "rounding down instead of up"),
    ("js_round", "floor", "rounding down instead of to the nearest"),
    ("js_min", "js_max", "the larger instead of the smaller"),
    ("js_max", "js_min", "the smaller instead of the larger"),
];

type Spot = (String, Json, u64, String);

fn visit(j: &Json, at: String, line: u64, out: &mut Vec<Spot>) {
    match j {
        Json::Array(xs) => xs.iter().enumerate().for_each(|(i, x)| visit(x, format!("{at}/{i}"), line, out)),
        Json::Object(o) => {
            let line = o.get("line").and_then(Json::as_u64).unwrap_or(line);
            let mut add = |new: Json, what: &str| out.push((at.clone(), new, line, what.to_owned()));
            let with = |k: &str, v: Json| {
                let mut n = o.clone();
                n.insert(k.into(), v);
                Json::Object(n)
            };
            if let Some((kind, name)) = o.get("op").and_then(Json::as_str).and_then(|s| s.split_once('.')) {
                if let Some((_, new, what)) = SWAPS.iter().find(|s| s.0 == name) {
                    add(with("op", json!(format!("{kind}.{new}"))), what);
                }
                if name == "eq" {
                    add(json!({"op": "bool.not", "args": [j]}), "\"different\" instead of \"equal\"");
                }
            }
            for (k, other, what) in [("and", "or", "\"or\" instead of \"and\""), ("or", "and", "\"and\" instead of \"or\"")] {
                if let Some(x) = o.get(k) {
                    add(json!({other: x}), what);
                }
            }
            // A choice with a gap is holdsup's own, such as "only for ASCII".
            let is_gap = |j: &Json| j.get("gap").is_some() || j.as_array().is_some_and(|a| a.iter().any(|x| x.get("gap").is_some()));
            if let Some(Json::Array(x)) = o.get("cond")
                && !x.iter().any(is_gap)
            {
                add(json!({"cond": [x[0], x[2], x[1]]}), "a choice the wrong way round");
            }
            if o.get("then").is_some_and(|t| !is_gap(t)) {
                add(with("then", o.get("else").cloned().unwrap_or(json!([]))), "a branch left out");
            }
            if let Some(b) = o.get("bool").and_then(Json::as_bool) {
                add(json!({"bool": !b}), "true and false swapped");
            }
            if let Some(i) = o.get("int").and_then(Json::as_str).and_then(|s| s.parse::<i64>().ok()).and_then(|i| i.checked_add(1)) {
                add(json!({"int": i.to_string()}), &format!("{i} instead of {}", i - 1));
            }
            if let Some(x) = o.get("f64").and_then(Json::as_str).and_then(|s| u64::from_str_radix(s.trim_start_matches("0x"), 16).ok()).map(f64::from_bits)
                && x + 1.0 != x
            {
                add(json!({"f64": format!("0x{:016x}", (x + 1.0).to_bits())}), &format!("{} instead of {x}", x + 1.0));
            }
            if let (Some(x), Some(_)) = (o.get("set"), o.get("value")) {
                add(with("value", json!({"var": x})), "an assignment left out");
            }
            for (k, v) in o {
                // A loop that never moves on would only tell us that it never ends.
                if !matches!(k.as_str(), "step" | "type" | "elem" | "none") {
                    visit(v, format!("{at}/{}", k.replace('~', "~0").replace('/', "~1")), line, out);
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_not_tried_is_not_strong() {
        let mut s = Strength { id: "a#f".into(), function: "f".into(), skipped: None, caught: 55, undecided: 0, untried: 0, harmless: 0, missed: vec![] };
        assert_eq!((s.answer(), exit_code(std::slice::from_ref(&s), &[])), ("STRONG", 0));
        s.untried = 1;
        assert_eq!((s.answer(), s.to_json()["untried"].as_u64()), ("UNDECIDED", Some(1)));
        let text = s.text(Style { color: false });
        assert!(text.contains("55 of 55") && text.contains("no time for 1 more"), "{text}");
        assert_eq!(exit_code(&[s], &[]), 2);
    }
}
