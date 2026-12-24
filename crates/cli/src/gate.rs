//! `holdsup.lock` and `holdsup gate`: contracts that a person approved, and the check that nothing weakened them.
//!
//! The approved lock always comes from the base branch. What the proposed change says about itself counts for nothing.

use crate::langs;
use crate::show::{Style, value};
use crate::work::{self, Settings, Work};
use engine::relate::{Gap, Relation, relate};
use engine::{Report, Verdict};
use serde_json::{Map, Value as Json, json};
use std::path::Path;
use std::time::Duration;

pub const FILE: &str = "holdsup.lock";

/// How good a verdict is. Anything below zero can never be approved.
fn rank(v: &str) -> i32 {
    match v {
        "PROVEN" => 3,
        "BOUNDED" => 2,
        "TESTED" => 1,
        "UNKNOWN" => 0,
        _ => -1,
    }
}

fn as_lock(w: &Work) -> Json {
    let accepts: Map<String, Json> = w.reports.iter().map(|r| (r.id.clone(), json!(r.verdict.name()))).collect();
    let sorted = |m: &Map<String, Json>| {
        let mut all: Vec<_> = m.iter().collect();
        all.sort_by_key(|e| e.0);
        Json::Object(all.into_iter().map(|(k, v)| (k.clone(), v.clone())).collect())
    };
    json!({"holdsup_lock": 1, "accepts": sorted(&accepts), "contracts": sorted(&w.contracts), "files": sorted(&w.files)})
}

pub fn lock(set: &Settings) -> Result<String, String> {
    // What gets approved, or let through, rests on nothing from earlier runs.
    let set = &Settings { root: set.root.clone(), cache: false, changed: None, ..*set };
    let w = work::run(langs::find(&set.root, &[], None)?, set)?;
    if let Some(e) = w.errors.first() {
        return Err(format!("{}:{}: {}. Nothing was written", e.file, e.line, e.message));
    }
    let bad: Vec<String> = w.reports.iter().filter(|r| rank(r.verdict.name()) < 0).map(|r| format!("  {} {}", r.verdict.name(), r.id)).collect();
    if !bad.is_empty() {
        return Err(format!("only contracts that hold can be recorded, so nothing was written. Look at these first:\n{}", bad.join("\n")));
    }
    let text = format!("{:#}\n", as_lock(&w));
    std::fs::write(set.root.join(FILE), text).map_err(|e| format!("can't write {FILE}: {e}"))?;
    let weak: Vec<String> = w.reports.iter().filter(|r| r.verdict != Verdict::Proven).map(|r| format!("  {} {}", r.verdict.name(), r.id)).collect();
    let mut out = format!("Recorded {} rules in {FILE}. It counts once it is reviewed and merged.", w.reports.len());
    if !weak.is_empty() {
        out += &format!("\nThese are recorded as less than proven. Read them before you approve:\n{}", weak.join("\n"));
    }
    Ok(out)
}

/// One thing the gate has to say.
pub struct Item {
    pub id: String,
    /// `removed`, `changed`, `verdict` or `new`.
    pub kind: &'static str,
    pub blocks: bool,
    pub message: String,
    /// What is different: the part, the approved version and the proposed one.
    pub parts: Vec<(String, String, String)>,
    pub relation: Option<&'static str>,
}

impl Item {
    fn new(id: &str, kind: &'static str, blocks: bool, message: impl Into<String>) -> Self {
        Self { id: id.to_owned(), kind, blocks, message: message.into(), parts: vec![], relation: None }
    }
    pub fn to_json(&self) -> Json {
        let parts: Vec<Json> = self.parts.iter().map(|(p, a, b)| json!({"part": p, "approved": a, "proposed": b})).collect();
        json!({"id": self.id, "kind": self.kind, "blocks": self.blocks, "message": self.message, "relation": self.relation, "changes": parts})
    }
    pub fn text(&self, st: Style) -> String {
        let v = if self.blocks { Verdict::Broken } else { Verdict::Bounded };
        let mut out = format!("{} {}\n    {}\n", st.verdict(v, if self.blocks { "✗ BLOCKED" } else { "· REVIEW " }), st.bold(&self.id), self.message);
        for (part, old, new) in &self.parts {
            out += &format!("    {part}\n      {} {old}\n      {} {new}\n", st.dim("approved"), st.dim("proposed"));
        }
        out
    }
}

/// The approved lock at `base`. `None` if that commit has none.
fn approved(root: &Path, base: &str) -> Result<Option<Json>, String> {
    let git = |args: &[&str]| sys::run(sys::command("git").arg("-C").arg(root).args(args)).map_err(|e| format!("can't run git: {e}"));
    let commit = git(&["rev-parse", "--verify", "--quiet", "--end-of-options", &format!("{base}^{{commit}}")])?;
    if !commit.status.success() {
        return Err(format!("git knows no commit `{base}`. In CI, fetch the base branch first"));
    }
    let commit = String::from_utf8_lossy(&commit.stdout).trim().to_owned();
    let listed = git(&["ls-tree", "--name-only", &commit, "--", FILE])?;
    if !listed.status.success() {
        return Err(format!("can't read the base commit: {}", String::from_utf8_lossy(&listed.stderr).trim()));
    }
    if listed.stdout.is_empty() {
        // Started in the wrong folder, this would protect nothing.
        let up = String::from_utf8_lossy(&git(&["rev-parse", "--show-cdup"])?.stdout).trim().to_owned();
        for i in 1..=up.matches("..").count() {
            let above = format!("{}{FILE}", "../".repeat(i));
            if git(&["cat-file", "-e", &format!("{commit}:{above}")])?.status.success() {
                return Err(format!("the approved {FILE} is in a folder above, at {above}. Start holdsup there"));
            }
        }
        return Ok(None);
    }
    let shown = git(&["show", &format!("{commit}:./{FILE}")])?;
    let lock: Json = serde_json::from_slice(&shown.stdout).map_err(|e| format!("the approved {FILE} is damaged: {e}"))?;
    if !shown.status.success() || lock["holdsup_lock"] != 1 || !lock["contracts"].is_object() || !lock["accepts"].is_object() || !lock["files"].is_object() {
        return Err(format!("the approved {FILE} is not one that this version of holdsup can read"));
    }
    Ok(Some(lock))
}

/// `trust_changes` is for a run that comes after a person approved the change of contracts.
pub fn gate(set: &Settings, base: &str, trust_changes: bool) -> Result<(Vec<Item>, Work), String> {
    // What gets approved, or let through, rests on nothing from earlier runs.
    let set = &Settings { root: set.root.clone(), cache: false, changed: None, ..*set };
    // First of all, before any proposed code runs.
    let old = approved(&set.root, base)?;
    let solver = set.solver()?;
    let w = work::run(langs::find(&set.root, &[], None)?, set)?;
    let mut items = Vec::new();
    if old.is_none() {
        items.push(Item::new(FILE, "new", false, format!("`{base}` has no {FILE} yet, so no contract is protected. Merge one that a person has read")));
    }
    let nothing = json!({"contracts": {}, "accepts": {}, "files": {}});
    let old = old.unwrap_or(nothing);
    let map = |k: &str| old[k].as_object().expect("checked when it was read");

    let mut changed: Vec<String> = Vec::new();
    for (id, was) in map("contracts") {
        let Some(now) = w.contracts.get(id) else {
            let elsewhere = w.contracts.iter().find(|(_, c)| c["target"] == was["target"]).map(|c| format!(". The same function is now checked by {}", c.0));
            items.push(Item::new(id, "removed", !trust_changes, format!("this approved contract for {} is gone{}", was["target"].as_str().unwrap_or("a function"), elsewhere.unwrap_or_default())));
            changed.push(id.clone());
            continue;
        };
        if let Some(i) = compare(id, was, now, &solver, set.timeout.unwrap_or(Duration::from_secs(10)), trust_changes) {
            items.push(i);
            changed.push(id.clone());
        }
    }
    for (file, was) in map("files") {
        let message = match w.files.get(file) {
            Some(now) if now == was => continue,
            Some(_) => "this proof file has changed. holdsup can't read its rules, so it cannot tell whether they got weaker",
            None => "this approved proof file is gone",
        };
        items.push(Item::new(file, if w.files.contains_key(file) { "changed" } else { "removed" }, !trust_changes, message));
        changed.push(file.clone());
    }

    // What the approved rules have to reach. A rule that was changed on purpose has to hold too, but may reach less.
    let of = |rule: &str| rule.rsplit_once('/').map_or(rule, |x| x.0).to_owned();
    let is_changed = |rule: &str| changed.iter().any(|c| *c == of(rule) || rule.split('#').next() == Some(c));
    for (rule, need) in map("accepts") {
        let need = need.as_str().unwrap_or("PROVEN");
        match w.reports.iter().find(|r| r.id == *rule) {
            // Already reported with its contract, unless only this rule is missing.
            None if is_changed(rule) => {}
            None => items.push(Item::new(rule, "removed", true, "this approved rule is no longer checked")),
            Some(r) if rank(r.verdict.name()) < 0 => {}
            Some(r) if rank(r.verdict.name()) < rank(need) && !(trust_changes && is_changed(rule)) => {
                items.push(Item::new(rule, "verdict", true, format!("this was approved as {need}, and is now {}: {}", r.verdict.name(), r.reason.as_deref().unwrap_or("no reason given"))));
            }
            Some(_) => {}
        }
    }
    for r in w.reports.iter().filter(|r| rank(r.verdict.name()) < 0) {
        items.push(Item::new(&r.id, "verdict", true, broken(r)));
    }
    for e in &w.errors {
        items.push(Item::new(&format!("{}:{}", e.file, e.line), "verdict", true, e.message.clone()));
    }
    for r in w.reports.iter().filter(|r| rank(r.verdict.name()) >= 0 && !map("accepts").contains_key(&r.id)) {
        items.push(Item::new(&r.id, "new", false, format!("new, {}: expects {}", r.verdict.name(), r.expected)));
    }
    items.sort_by_key(|i| !i.blocks);
    Ok((items, w))
}

fn broken(r: &Report) -> String {
    let what = crate::show::what_happened(r).or_else(|| r.reason.clone()).unwrap_or_default();
    format!("{}: {what}", r.verdict.name())
}

/// What is different between an approved contract and the proposed one, if anything.
fn compare(id: &str, was: &Json, now: &Json, solver: &smt::solve::Solver, timeout: Duration, trust: bool) -> Option<Item> {
    let mut parts = Vec::new();
    let mut settings_only = true;
    let mut part = |name: &str, a: String, b: String| parts.push((name.to_owned(), a, b));
    if was["target"] != now["target"] {
        part("checks another function", value(&was["target"]), value(&now["target"]));
        settings_only = false;
    }
    if was["inputs"] != now["inputs"] {
        part("inputs", ranges(&was["inputs"]), ranges(&now["inputs"]));
    }
    let list = |j: &Json| j.as_array().cloned().unwrap_or_default();
    for (key, title) in [("requires", "callers must ensure"), ("ensures", "promise")] {
        let (a, b) = (list(&was[key]), list(&now[key]));
        let get = |xs: &[Json], n: &Json| xs.iter().find(|r| r["name"] == *n).cloned();
        for r in a.iter().chain(b.iter().filter(|r| get(&a, &r["name"]).is_none())) {
            let (x, y) = (get(&a, &r["name"]), get(&b, &r["name"]));
            if x.as_ref().map(meaning) != y.as_ref().map(meaning) {
                let text = |r: Option<Json>| r.map_or("(none)".to_owned(), |r| r["text"].as_str().unwrap_or("").to_owned());
                part(&format!("{title} \"{}\"", r["name"].as_str().unwrap_or("")), text(x), text(y));
            }
        }
    }
    if meaning(&was["may_fail"]) != meaning(&now["may_fail"]) {
        let text = |r: &Json| r["text"].as_str().unwrap_or("never").to_owned();
        part("may fail when", text(&was["may_fail"]), text(&now["may_fail"]));
    }
    if was["unread"] != now["unread"] {
        parts.push(("its proof file, with rules that holdsup can't read".to_owned(), "(approved)".to_owned(), "(changed)".to_owned()));
    }
    let logic_changed = parts.iter().any(|p| p.0 != "checks another function");
    for (key, title) in [("unroll", "loop limit"), ("timeout_ms", "time limit (ms)"), ("trusted", "trusted, not checked")] {
        if was[key] != now[key] {
            parts.push((title.to_owned(), value(&was[key]), value(&now[key])));
        }
    }
    if parts.is_empty() {
        return None;
    }
    let mut item = Item::new(id, "changed", !trust, "");
    // `null` and `undefined` are both absent, and the solver can't tell them apart.
    let same_absent = ["inputs", "result"].iter().all(|k| absent(&was[k]) == absent(&now[k]));
    let found = if logic_changed && same_absent { solve(was, now, solver, timeout) } else { None };
    let lost = found.as_ref().and_then(|f| f.1.clone()).map_or(String::new(), |g| match g {
        Gap::Input(i) => format!(". No longer checked: {}", inputs(&i)),
        Gap::Result(i, r) => format!(". Now accepted: for {}, the result {}", inputs(&i), value(&r)),
        Gap::Failure(i) => format!(". Now accepted: an error for {}", inputs(&i)),
    });
    let relation = found.map(|f| f.0);
    item.relation = relation.map(|r| match r {
        Relation::Same => "same",
        Relation::Stronger => "stronger",
        Relation::Weaker => "weaker",
        Relation::Mixed => "weaker in one way, stronger in another",
        Relation::CannotTell => "cannot tell",
    });
    // Written differently, but the solver has shown that it promises the same.
    if relation == Some(Relation::Same) && parts.len() == parts.iter().filter(|p| p.0 == "inputs" || p.0.contains('"') || p.0 == "may fail when").count() && names(was) == names(now) {
        return None;
    }
    item.message = match (item.relation, logic_changed, settings_only) {
        (Some("cannot tell"), ..) => format!("this approved contract has changed. holdsup cannot tell whether it is weaker{lost}"),
        (Some("same"), ..) => "this approved contract has changed. What it promises is the same".into(),
        (Some(r), ..) => format!("this approved contract has changed, and is {r}{lost}"),
        (None, true, _) => "this approved contract has changed. holdsup cannot tell whether it is weaker".into(),
        (None, false, false) => "this contract now checks a different function".into(),
        (None, false, true) => "the settings of this approved contract have changed".into(),
    };
    item.parts = parts;
    Some(item)
}

/// What a rule says, without how it is written. The text only counts where holdsup can't read the rule.
fn meaning(r: &Json) -> Json {
    if r["logic"].is_null() { r.clone() } else { json!([r["name"], r["logic"]]) }
}

/// The word for each part that is or can be absent, in order.
fn absent(j: &Json) -> Vec<&Json> {
    match j {
        Json::Array(xs) => xs.iter().flat_map(absent).collect(),
        Json::Object(o) => o.iter().flat_map(|(k, v)| if k == "absent" || k == "unit" { vec![v] } else { absent(v) }).collect(),
        _ => vec![],
    }
}

fn names(c: &Json) -> Vec<&Json> {
    ["requires", "ensures"].iter().flat_map(|k| c[k].as_array().into_iter().flatten()).map(|r| &r["name"]).collect()
}

fn inputs(i: &Json) -> String {
    i.as_object().into_iter().flatten().map(|(k, v)| format!("{k} = {}", value(v))).collect::<Vec<_>>().join(", ")
}

fn ranges(j: &Json) -> String {
    let one = |p: &Json| format!("{} is {}", p[0].as_str().unwrap_or(""), vir::parse_domain(&p[1]).map_or("unclear".into(), |d| engine::check::describe(&d)));
    let all: Vec<String> = j.as_array().into_iter().flatten().map(one).collect();
    if all.is_empty() { "(none)".into() } else { all.join(", ") }
}

/// Asks the solver. `None` if the saved logic isn't there on both sides.
fn solve(was: &Json, now: &Json, solver: &smt::solve::Solver, timeout: Duration) -> Option<(Relation, Option<Gap>)> {
    let (mut functions, mut contracts) = (Vec::new(), Vec::new());
    for (side, c) in [("was", was), ("now", now)] {
        if c["result"].is_null() {
            return None;
        }
        let params: Vec<Json> = c["inputs"].as_array()?.iter().map(|p| Some(json!([p[0], type_json(&vir::parse_domain(&p[1]).ok()?.ty())]))).collect::<Option<_>>()?;
        // Stands for the function under test, whose result can be anything.
        functions.push(json!({"name": side, "file": "", "line": 0, "params": params, "result": c["result"], "body": [{"gap": ""}]}));
        let mut count = 0;
        let mut rule = |r: &Json| -> Option<Json> {
            count += 1;
            let prefix = format!("{side}.{count}.");
            for (i, f) in r["logic"].as_array()?.iter().enumerate() {
                let mut f = f.clone();
                rename_calls(&mut f, &prefix);
                let o = f.as_object_mut()?;
                o.insert("name".into(), json!(format!("{prefix}f{i}")));
                o.insert("file".into(), json!(""));
                o.insert("line".into(), json!(0));
                functions.push(f);
            }
            Some(json!({"name": r["name"], "text": r["text"], "function": format!("{prefix}f0")}))
        };
        let mut rules = |j: &Json| j.as_array()?.iter().map(&mut rule).collect::<Option<Vec<Json>>>();
        let (requires, ensures) = (rules(&c["requires"])?, rules(&c["ensures"])?);
        let may_fail = if c["may_fail"].is_null() { Json::Null } else { rules(&json!([c["may_fail"]]))?.pop()? };
        contracts.push(json!({"id": side, "function": side, "file": "", "line": 0, "inputs": c["inputs"], "requires": requires, "ensures": ensures, "may_fail": may_fail, "unroll": c["unroll"]}));
    }
    let m = vir::parse_module(&json!({"vir": 1, "language": "", "frontend": "", "refusals": [], "functions": functions, "contracts": contracts})).ok()?;
    let r = relate(&m, &m.contracts[0], &m.contracts[1], solver, timeout);
    Some((r.relation, r.lost))
}

fn rename_calls(j: &mut Json, prefix: &str) {
    match j {
        Json::Array(xs) => xs.iter_mut().for_each(|x| rename_calls(x, prefix)),
        Json::Object(o) => {
            for (k, v) in o.iter_mut() {
                match v {
                    Json::String(f) if k == "call" => *f = format!("{prefix}{f}"),
                    _ => rename_calls(v, prefix),
                }
            }
        }
        _ => {}
    }
}

fn type_json(t: &vir::Type) -> Json {
    use vir::Type::*;
    let fields = |fs: &[(String, vir::Type)]| fs.iter().map(|(n, t)| json!([n, type_json(t)])).collect::<Vec<_>>();
    match t {
        Bool => json!("bool"),
        Int => json!("int"),
        F64 => json!("f64"),
        Unit => json!("unit"),
        Bv { bits, signed } => json!({"bv": {"bits": bits, "signed": signed}}),
        Record(fs) => json!({"record": fields(fs)}),
        Union(vs) => json!({"union": fields(vs)}),
        Option(t) => json!({"option": type_json(t)}),
        Array { elem, max } => json!({"array": {"elem": type_json(elem), "max": max}}),
    }
}
