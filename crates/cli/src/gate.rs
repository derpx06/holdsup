//! `holdsup.lock` and `holdsup gate`: contracts that a person approved, and the check that nothing weakened them.
//!
//! The approved lock always comes from the base branch. What the proposed change says about itself counts for nothing.

use crate::langs;
use crate::names;
use crate::show::{Style, value};
use crate::work::{self, Base, Changes, Settings, Work};
use engine::relate::{Gap, Relation, relate};
use engine::{Report, Verdict};
use serde_json::{Map, Value as Json, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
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

/// Whether nobody can approve this. If holdsup's model and the real program disagree, the verdict is worth nothing.
fn unfit(r: &Report) -> bool {
    rank(r.verdict.name()) < 0 || r.tool_bug.is_some()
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
    let bad: Vec<String> = w.reports.iter().filter(|r| unfit(r)).map(|r| format!("  {} {}", r.verdict.name(), r.id)).collect();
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

/// The approved lock at `base`, and other locks that are there. The lock is `None` if that commit has none that is about this folder.
fn approved(root: &Path, base: &Base, trust: bool) -> Result<(Option<Json>, Vec<String>), String> {
    let git = |args: &[&str]| -> Result<Vec<u8>, String> {
        let out = sys::run(sys::command("git").arg("-C").arg(root).args(args)).map_err(|e| format!("can't run git: {e}"))?;
        if out.status.success() { Ok(out.stdout) } else { Err(format!("can't read the base commit: {}", String::from_utf8_lossy(&out.stderr).trim())) }
    };
    let text = |b: Vec<u8>| String::from_utf8_lossy(&b).into_owned();
    let folder = text(git(&["rev-parse", "--show-prefix"])?).trim_end_matches(['\r', '\n']).to_owned();
    let all = text(git(&["ls-tree", "-r", "--full-tree", "--name-only", "-z", &base.commit])?);
    let (here, others): (Vec<String>, Vec<String>) = all.split('\0').filter(|f| f.rsplit('/').next() == Some(FILE)).map(str::to_owned).partition(|f| *f == format!("{folder}{FILE}"));
    let Some(here) = here.first() else {
        // Started in the wrong folder, or after the change moved the lock, this would protect nothing.
        let top = PathBuf::from(text(git(&["rev-parse", "--show-toplevel"])?).trim_end_matches(['\r', '\n']));
        let of = |f: &str| f.strip_suffix(FILE).unwrap_or("").to_owned();
        let (above, others): (Vec<_>, Vec<_>) = others.into_iter().partition(|f| folder.starts_with(&of(f)));
        let (below, others): (Vec<_>, Vec<_>) = others.into_iter().partition(|f| of(f).starts_with(&folder));
        let gone: Vec<_> = others.into_iter().filter(|f| !top.join(f).exists()).collect();
        // A person has approved that there is another one here now.
        if trust && root.join(FILE).is_file() {
            return Ok((None, [above, below, gone].concat()));
        }
        for (files, why) in [(above, "in a folder above this one. Start holdsup there"), (below, "in a folder below this one. Start holdsup there"), (gone, "gone or moved by this change. A person has to approve that")] {
            if !files.is_empty() {
                return Err(format!("`{}` has no {FILE} for this folder. The approved one, {}, is {why}", base.name, files.join(" and ")));
            }
        }
        return Ok((None, vec![]));
    };
    let lock: Json = serde_json::from_slice(&git(&["show", &format!("{}:{here}", base.commit)])?).map_err(|e| format!("the approved {FILE} is damaged: {e}"))?;
    if lock["holdsup_lock"] != 1 || !lock["contracts"].is_object() || !lock["accepts"].is_object() || !lock["files"].is_object() {
        return Err(format!("the approved {FILE} is not one that this version of holdsup can read"));
    }
    Ok((Some(lock), others.into_iter().filter(|f| f.starts_with(&folder)).collect()))
}

/// What a proof takes for granted about a file that changed: that nobody loads it in place of the checked code, or that it replaces nothing.
// ponytail: only TypeScript says such things. In other languages this is about modules and the computer, which the proof itself went by.
fn granted(id: &str, w: &Work, root: &Path, base: &Base, changes: &Changes) -> Option<Item> {
    langs::language_of(Path::new(id.split('#').next()?)).filter(|l| l.dir == "typescript")?;
    // Most changes of a package.json have nothing to do with which files are loaded.
    let loads = |text: &[u8]| -> Option<Vec<Json>> {
        let j: Json = serde_json::from_slice(text).ok()?;
        let all = ["name", "type", "main", "module", "browser", "react-native", "jsnext:main", "source", "exports", "imports"].iter().map(|k| j[k].clone()).collect();
        Some(all)
    };
    let top = sys::real(&changes.top).ok()?;
    let folder = sys::real(root).ok()?.strip_prefix(&top).ok()?.to_owned();
    let same = |f: &Path| f.ends_with("package.json") && at_base(root, base, &sys::slashed(f)).is_some_and(|old| std::fs::read(top.join(f)).is_ok_and(|new| loads(&old).is_some_and(|x| loads(&new) == Some(x))));
    let changed: Vec<String> = changes.names.iter().filter(|f| !same(f)).map(|f| sys::slashed(f.strip_prefix(&folder).unwrap_or(f))).collect();
    let about = |t: &str| {
        // `..., although src/old.ts:12 can replace it`, `what runs is pay.ts, and not other.ts, which tools ... load`
        let files = t.split_once(", although ").or(t.split_once(", and not ")).map_or("", |x| x.1);
        changed.iter().any(|c| files.strip_prefix(c.as_str()).is_some_and(|r| r.starts_with([':', ','])) || c.ends_with("package.json") && t.contains(", and not "))
    };
    let new: BTreeSet<&str> = w.reports.iter().filter(|r| r.contract == id).flat_map(|r| &r.assumptions).map(String::as_str).filter(|t| about(t)).collect();
    let new: Vec<&str> = new.into_iter().collect();
    (!new.is_empty()).then(|| Item::new(id, "changed", false, format!("this contract is as it was approved, but its proof takes something for granted about a file that changed: {}. Read whether that is so", new.join("; "))))
}

/// The text of a file in the base commit, by its path from the top of the repository.
fn at_base(root: &Path, base: &Base, file: &str) -> Option<Vec<u8>> {
    sys::run(sys::command("git").arg("-C").arg(root).args(["show", &format!("{}:{file}", base.commit)])).ok().filter(|o| o.status.success()).map(|o| o.stdout)
}

/// A file that no limit comes from: a text for people, a test, or something of holdsup's own.
fn beside(f: &Path, proof: &str) -> bool {
    let name = f.file_name().unwrap_or_default().to_string_lossy();
    let stem = name.split('.').next().unwrap_or("");
    let words = name.to_ascii_lowercase();
    let test = ["test", "tests", "spec"].iter().any(|t| words.split(['.', '_', '-']).any(|w| w == *t)) || ["Test", "Tests", "Spec"].iter().any(|t| stem.ends_with(t));
    // In Go, a test file belongs to the same package as the proof file.
    let text = [".md", ".markdown", ".rst", ".adoc"].iter().any(|e| words.ends_with(e));
    name == FILE || f.components().any(|c| c.as_os_str() == ".holdsup") || text || test && !words.ends_with(".go") && !langs::is_proof(f) && !proof.contains(stem)
}

/// holdsup only has the text of this proof file, which hasn't changed. Its rules can still take a limit from a file that has.
fn from_elsewhere(root: &Path, file: &str, w: &Work, changes: &Changes) -> Option<Item> {
    let path = root.join(file);
    let text = String::from_utf8_lossy(&std::fs::read(&path).ok()?).into_owned();
    let here = sys::real(&path).ok();
    let mut files: Vec<&PathBuf> = changes.names.iter().filter(|f| !beside(f, &text) && sys::real(&changes.top.join(f)).ok() != here).collect();
    if files.is_empty() {
        return None;
    }
    let mut own: Vec<&Report> = w.reports.iter().filter(|r| r.file == file || r.id.strip_prefix("./").unwrap_or(&r.id).split('#').next() == Some(file)).collect();
    if own.is_empty() {
        // A header in C. Its contracts are listed with the proof files that include it.
        own.extend(w.reports.iter().filter(|r| langs::language_of(Path::new(&r.file)).is_some_and(|l| l.dir == "c")));
    }
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let last = |s: &str| -> String { s.split(|c| !is_word(c)).rfind(|x| x.starts_with(|c: char| !c.is_ascii_digit())).unwrap_or("").to_owned() };
    let about: Vec<String> = own.iter().map(|r| last(&r.function)).collect();
    // Something of the language can have a new meaning in a file that changed.
    let made = files.iter().filter_map(|f| std::fs::read(changes.top.join(f)).ok()).flat_map(|t| names::defines(&String::from_utf8_lossy(&t))).collect();
    let found = names::outside(langs::by_ending(&path)?.dir, &text, &about.iter().map(String::as_str).collect(), &made);
    let what = match &found {
        Some(names) if names.is_empty() => return None,
        Some(names) => {
            let words: Vec<String> = names.iter().map(|n| last(n)).collect();
            let mut rules: Vec<String> = own.iter().filter(|r| r.expected.split(|c| !is_word(c)).any(|w| words.iter().any(|n| n == w))).map(|r| format!("\"{}\"", r.rule)).collect();
            rules.dedup();
            let who = match rules.len() {
                0 => "its inputs or rules use".to_owned(),
                1 => format!("rule {} uses", rules[0]),
                _ => format!("rules {} use", some(&rules)),
            };
            format!("{who} {}, which can come from another file", some(&names.iter().map(|n| if n.contains('"') { n.clone() } else { format!("`{n}`") }).collect::<Vec<_>>()))
        }
        None => "holdsup can't tell whether its rules use something from another file".to_owned(),
    };
    // What the names are most likely from comes first.
    let words: BTreeSet<String> = found.iter().flatten().map(|n| last(n)).collect();
    files.sort_by_cached_key(|f| !std::fs::read(changes.top.join(f)).is_ok_and(|t| String::from_utf8_lossy(&t).split(|c| !is_word(c)).any(|w| words.contains(w))));
    let files: Vec<String> = files.iter().map(|f| sys::slashed(f)).collect();
    Some(Item::new(file, "changed", false, format!("this proof file is as it was approved, but {what}. Read whether that got weaker. These files changed: {}", some(&files))))
}

/// Files with contracts that proof files load, and that the approved lock has no fingerprint of, because an older holdsup wrote it. The base has their text.
fn unsaved(root: &Path, base: &Base, w: &Work, files: &Map<String, Json>) -> Vec<(String, Json)> {
    let missing = w.files.keys().filter(|f| !files.contains_key(*f) && !langs::is_proof(Path::new(f)));
    missing.filter_map(|f| Some((f.clone(), json!(work::hash(&at_base(root, base, &format!("./{f}"))?))))).collect()
}

/// The first few of a list.
fn some(all: &[String]) -> String {
    let more = all.len().saturating_sub(5);
    all[..all.len() - more].join(", ") + &if more > 0 { format!(" and {more} more") } else { String::new() }
}

/// `trust_changes` is for a run that comes after a person approved the change of contracts.
pub fn gate(set: &Settings, base: &str, trust_changes: bool) -> Result<(Vec<Item>, Base), String> {
    // What gets approved, or let through, rests on nothing from earlier runs.
    let set = &Settings { root: set.root.clone(), cache: false, changed: None, ..*set };
    // First of all, before any proposed code runs.
    let base = work::base(&set.root, base)?;
    let (old, others) = approved(&set.root, &base, trust_changes)?;
    let changes = work::changes(&set.root, &base.commit)?;
    let solver = set.solver()?;
    let w = work::run(langs::find(&set.root, &[], None)?, set)?;
    let mut items = Vec::new();
    if old.is_none() && others.is_empty() {
        items.push(Item::new(FILE, "new", false, format!("`{}` has no {FILE} yet, so no contract is protected. Merge one that a person has read", base.name)));
    }
    for f in &others {
        if old.is_none() {
            items.push(Item::new(f, "changed", false, format!("`{}` has its approved lock here, and none in this folder. Nothing was compared with it", base.name)));
        } else if changes.names.iter().any(|c| sys::slashed(c).starts_with(f.strip_suffix(FILE).unwrap_or(f))) {
            items.push(Item::new(f, "changed", false, "this other approved lock is in a folder below, where something changed. Nothing was compared with it. Start holdsup there too"));
        }
    }
    let nothing = json!({"contracts": {}, "accepts": {}, "files": {}});
    let old = old.unwrap_or(nothing);
    let map = |k: &str| old[k].as_object().expect("checked when it was read");

    let of = |rule: &str| rule.rsplit_once('/').map_or(rule, |x| x.0).to_owned();

    let mut changed: Vec<String> = Vec::new();
    for (id, was) in map("contracts") {
        let Some(now) = w.contracts.get(id) else {
            let elsewhere = w.contracts.iter().find(|(_, c)| c["target"] == was["target"]).map(|c| format!(". The same function is now checked by {}", c.0));
            items.push(Item::new(id, "removed", !trust_changes, format!("this approved contract for {} is gone{}", was["target"].as_str().unwrap_or("a function"), elsewhere.unwrap_or_default())));
            changed.push(id.clone());
            continue;
        };
        let verdicts: Vec<&str> = map("accepts").iter().filter(|(r, _)| of(r) == *id).filter_map(|(_, v)| v.as_str()).collect();
        if let Some(i) = compare(id, was, now, &verdicts, &solver, set.timeout.unwrap_or(Duration::from_secs(10)), trust_changes) {
            items.push(i);
            changed.push(id.clone());
        }
        items.extend(granted(id, &w, &set.root, &base, &changes));
    }
    // In Go, the lock only has the text of a rule that can't be read, and not of what it calls in other files.
    let unread = map("contracts").iter().filter(|(id, c)| c["unread"].is_string() && !changed.contains(id)).filter_map(|(id, _)| id.split('#').next());
    for file in unread.filter(|f| langs::language_of(Path::new(f)).is_some_and(|l| l.dir == "go")).collect::<BTreeSet<_>>() {
        items.extend(from_elsewhere(&set.root, file, &w, &changes));
    }
    let mut files = map("files").clone();
    for (file, was) in unsaved(&set.root, &base, &w, &files) {
        files.insert(file, was);
    }
    let edited = |file: &str| changes.names.iter().any(|f| sys::real(&changes.top.join(f)).is_ok_and(|f| sys::real(&set.root.join(file)).is_ok_and(|x| x == f)));
    for (file, was) in &files {
        let message = match w.files.get(file) {
            // The project's code has run since, and could have written the approved text into a file that only turned up then.
            Some(now) if now == was && (langs::is_proof(Path::new(file)) || !edited(file)) => {
                items.extend(from_elsewhere(&set.root, file, &w, &changes));
                continue;
            }
            Some(_) => "this proof file has changed. holdsup can't read its rules, so it cannot tell whether they got weaker",
            None => "this approved proof file is gone",
        };
        items.push(Item::new(file, if w.files.contains_key(file) { "changed" } else { "removed" }, !trust_changes, message));
        changed.push(file.clone());
    }

    // What the approved rules have to reach. A rule that was changed on purpose has to hold too, but may reach less.
    let is_changed = |rule: &str| changed.iter().any(|c| *c == of(rule) || rule.split('#').next() == Some(c));
    for (rule, need) in map("accepts") {
        let need = need.as_str().unwrap_or("PROVEN");
        match w.reports.iter().find(|r| r.id == *rule) {
            // Already reported with its contract, unless only this rule is missing.
            None if is_changed(rule) => {}
            None => items.push(Item::new(rule, "removed", true, "this approved rule is no longer checked")),
            Some(r) if unfit(r) => {}
            Some(r) if rank(r.verdict.name()) < rank(need) && !(trust_changes && is_changed(rule)) => {
                items.push(Item::new(rule, "verdict", true, format!("this was approved as {need}, and is now {}: {}", r.verdict.name(), r.reason.as_deref().unwrap_or("no reason given"))));
            }
            Some(_) => {}
        }
    }
    for r in w.reports.iter().filter(|r| unfit(r)) {
        items.push(Item::new(&r.id, "verdict", true, broken(r)));
    }
    for e in &w.errors {
        items.push(Item::new(&format!("{}:{}", e.file, e.line), "verdict", true, e.message.clone()));
    }
    for r in w.reports.iter().filter(|r| !unfit(r) && !map("accepts").contains_key(&r.id)) {
        items.push(Item::new(&r.id, "new", false, format!("new, {}: expects {}", r.verdict.name(), r.expected)));
    }
    items.sort_by_key(|i| !i.blocks);
    Ok((items, base))
}

fn broken(r: &Report) -> String {
    let what = crate::show::what_happened(r).or_else(|| r.reason.clone()).unwrap_or_default();
    format!("{}: {what}", r.verdict.name())
}

/// What is different between an approved contract and the proposed one, if anything. `verdicts` are the approved ones of its rules.
fn compare(id: &str, was: &Json, now: &Json, verdicts: &[&str], solver: &smt::solve::Solver, timeout: Duration, trust: bool) -> Option<Item> {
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
        // Verdicts are approved by the name of a rule. If all have to be PROVEN, it doesn't matter which rule makes which promise. Otherwise
        // one could move from a rule that is proven to one that may be less.
        let only = |c: &Json, rule: &Json| {
            let mut c = c.clone();
            c["ensures"] = json!([rule]);
            c
        };
        let moved: Vec<String> = if verdicts.iter().all(|v| *v == "PROVEN") && verdicts.len() >= list(&was["ensures"]).len() {
            vec![]
        } else {
            let pairs = list(&was["ensures"]).into_iter().filter_map(|a| Some((list(&now["ensures"]).into_iter().find(|b| b["name"] == a["name"])?, a)));
            pairs
                .filter(|(b, a)| meaning(a) != meaning(b) && solve(&only(was, a), &only(now, b), solver, timeout).is_none_or(|r| r.0 != Relation::Same))
                .map(|(_, a)| format!("\"{}\"", a["name"].as_str().unwrap_or("")))
                .collect()
        };
        if moved.is_empty() {
            return None;
        }
        item.message = format!("this approved contract promises the same as a whole, but holdsup can't tell that for each of its rules: {}. Not all of them were approved as PROVEN, so a promise could now be in a rule that has to reach less", some(&moved));
        item.parts = parts;
        return Some(item);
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
