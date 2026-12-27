//! `holdsup.lock` and `holdsup gate`: contracts that a person approved, and the check that nothing weakened them.
//!
//! The approved lock always comes from the base branch. What the proposed change says about itself counts for nothing.

use crate::before::{Before, unsure};
use crate::langs;
use crate::names;
use crate::nearby::Nearby;
use crate::show::{Style, value};
use crate::work::{self, Base, Changes, Settings, Work};
use engine::relate::{Gap, Relation, relate};
use engine::texts;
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
    json!({"holdsup_lock": 2, "accepts": sorted(&accepts), "contracts": sorted(&w.contracts), "files": sorted(&w.files)})
}

pub fn lock(set: &Settings) -> Result<String, String> {
    // What gets approved, or let through, rests on nothing from earlier runs.
    let set = &Settings { root: set.root.clone(), cache: false, changed: None, ..*set };
    let w = work::run(langs::find(&set.root, &[], None)?, set)?;
    if let Some(e) = w.errors.first() {
        return Err(format!("{}:{}: {}. Nothing was written", texts::in_line(&e.file), e.line, texts::lines(&e.message)));
    }
    let bad: Vec<String> = w.reports.iter().filter(|r| unfit(r)).map(|r| format!("  {} {}", r.verdict.name(), texts::in_line(&r.id))).collect();
    if !bad.is_empty() {
        return Err(format!("only contracts that hold can be recorded, so nothing was written. Look at these first:\n{}", bad.join("\n")));
    }
    let text = format!("{:#}\n", as_lock(&w));
    std::fs::write(set.root.join(FILE), text).map_err(|e| format!("can't write {FILE}: {e}"))?;
    let weak: Vec<String> = w.reports.iter().filter(|r| r.verdict != Verdict::Proven).map(|r| format!("  {} {}", r.verdict.name(), texts::in_line(&r.id))).collect();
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
    pub fn new(id: &str, kind: &'static str, blocks: bool, message: impl Into<String>) -> Self {
        Self { id: id.to_owned(), kind, blocks, message: message.into(), parts: vec![], relation: None }
    }
    pub fn to_json(&self) -> Json {
        let parts: Vec<Json> = self.parts.iter().map(|(p, a, b)| json!({"part": p, "approved": a, "proposed": b})).collect();
        json!({"id": self.id, "kind": self.kind, "blocks": self.blocks, "message": self.message, "relation": self.relation, "changes": parts})
    }
    pub fn text(&self, st: Style) -> String {
        let v = if self.blocks { Verdict::Broken } else { Verdict::Bounded };
        // The change that is being read wrote some of this.
        let mut out = format!("{} {}\n    {}\n", st.verdict(v, if self.blocks { "✗ BLOCKED" } else { "· REVIEW " }), st.bold(&texts::in_line(&self.id)), texts::lines(&self.message));
        for (part, old, new) in &self.parts {
            out += &format!("    {}\n      {} {}\n      {} {}\n", texts::in_line(part), st.dim("approved"), texts::lines(old), st.dim("proposed"), texts::lines(new));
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
        // A folder that is a link now leads to another lock.
        let there = |f: &String| sys::real(&top).is_ok_and(|top| sys::real(&top.join(f)).is_ok_and(|x| x == top.join(f)));
        let gone: Vec<_> = others.into_iter().filter(|f| !there(f)).collect();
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
    // The first version doesn't note whose the functions are that a rule calls.
    if !(lock["holdsup_lock"] == 1 || lock["holdsup_lock"] == 2) || !lock["contracts"].is_object() || !lock["accepts"].is_object() || !lock["files"].is_object() {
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
pub fn at_base(root: &Path, base: &Base, file: &str) -> Option<Vec<u8>> {
    sys::run(sys::command("git").arg("-C").arg(root).args(["show", &format!("{}:{file}", base.commit)])).ok().filter(|o| o.status.success()).map(|o| o.stdout)
}

/// holdsup only has the text of this proof file, which hasn't changed. Its rules can still take a limit from a file that has.
fn from_elsewhere(root: &Path, file: &str, w: &Work, changes: &Changes, nearby: &Nearby) -> Option<Item> {
    let path = root.join(file);
    let text = String::from_utf8_lossy(&std::fs::read(&path).ok()?).into_owned();
    let mut files = nearby.changed(&path, &text);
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
    let language = langs::by_ending(&path)?.dir;
    let found = names::outside(language, &text, &about.iter().map(String::as_str).collect(), &nearby.made(&files, language));
    let what = match &found {
        Some(names) if names.is_empty() => {
            // Languages in which the kind of a result can make a rule true.
            let typed = ["java", "rust", "csharp", "kotlin", "swift", "scala", "haskell", "ocaml", "zig", "dart"].contains(&language);
            let (was, now) = nearby.result(&files, &about).filter(|_| typed)?;
            let mut i = Item::new(file, "changed", false, "this proof file is as it was approved, but the checked function is declared with another result. A rule such as `result >= 0` is always true for a type without negative numbers. Read whether a rule got weaker");
            i.parts = vec![("result".into(), was, now)];
            return Some(i);
        }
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

/// The lock that the change brings along. Once it is merged, it is the approved one. So all of it has to be as it was approved, or as the
/// contracts make it now.
fn own_lock(root: &Path, was: &Json, now: &Json, solve: &Solve, block: bool) -> Option<Item> {
    // Nothing is approved yet.
    if was["holdsup_lock"].is_null() {
        return None;
    }
    let item = |kind, message: &str| Some(Item::new(FILE, kind, block, message));
    let Ok(text) = std::fs::read(root.join(FILE)) else { return item("removed", "this change deletes the approved lock. After that, no contract is protected") };
    if root.join(FILE).is_symlink() {
        return item("changed", "this change makes the lock a link to another file. After a merge, holdsup can't read it. Run `holdsup lock` again, with a plain file there");
    }
    let Some(new) = serde_json::from_slice::<Json>(&text).ok().filter(|l| ["contracts", "accepts", "files"].iter().all(|k| l[k].is_object())) else {
        return item("changed", "this change damages the lock. Run `holdsup lock` again");
    };
    if new == *was {
        return None;
    }
    let version = &new["holdsup_lock"];
    if !(*version == 2 || *version == 1 && was["holdsup_lock"] == 1) {
        return item("changed", &format!("this change sets the version of the lock to {}, and it was {}. An older version notes less, so the gate would ask less after a merge. Run `holdsup lock` again, and don't edit the file by hand", value(version), was["holdsup_lock"]));
    }
    let new_is_old = new["holdsup_lock"] == 1;
    let texts = |c: &Json| -> Vec<Json> { ["requires", "ensures"].iter().flat_map(|k| c[k].as_array().cloned().unwrap_or_default()).chain([c["may_fail"].clone()]).map(|r| r["text"].clone()).collect() };
    let mut wrong: Vec<String> = Vec::new();
    for key in ["contracts", "accepts", "files"] {
        let all = |l: &Json| l[key].as_object().cloned().unwrap_or_default();
        let (was, new, now) = (all(was), all(&new), all(now));
        let ids: BTreeSet<&String> = was.keys().chain(new.keys()).collect();
        wrong.extend(ids.into_iter().filter(|id| {
            let (x, made) = (new.get(*id), now.get(*id));
            let same = match (key, x, made) {
                _ if x == was.get(*id) || x == made => true,
                // A lock may always ask for more. An older holdsup notes less than this one.
                ("accepts", Some(x), Some(made)) => rank(x.as_str().unwrap_or("")) > rank(made.as_str().unwrap_or("")),
                ("contracts", Some(x), Some(made)) => new_is_old && texts(x) == texts(made) && compare(id, x, made, &[], Notes::New, solve, false).is_none(),
                _ => false,
            };
            !same
        }).map(|id| format!("`{id}`")));
    }
    wrong.dedup();
    (!wrong.is_empty()).then(|| Item::new(FILE, "changed", block, format!("this change writes something into the lock that is neither what was approved nor what the contracts say now: {}. After a merge, that would count as approved. Run `holdsup lock` again, and don't edit the file by hand", some(&wrong))))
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

    let edited = |file: &str| changes.names.iter().any(|f| sys::real(&changes.top.join(f)).is_ok_and(|f| sys::real(&set.root.join(file)).is_ok_and(|x| x == f)));
    let solve = |was: &Json, now: &Json| solve(was, now, &solver, set.timeout.unwrap_or(Duration::from_secs(10)));

    let around = std::cell::OnceCell::new();
    let nearby = || around.get_or_init(|| Nearby::new(&set.root, &base, &changes));

    let mut changed: Vec<String> = Vec::new();
    for (id, was) in map("contracts") {
        let Some(now) = w.contracts.get(id) else {
            let elsewhere = w.contracts.iter().find(|(_, c)| c["target"] == was["target"]).map(|c| format!(". The same function is now checked by {}", c.0));
            items.push(Item::new(id, "removed", !trust_changes, format!("this approved contract for {} is gone{}", was["target"].as_str().unwrap_or("a function"), elsewhere.unwrap_or_default())));
            changed.push(id.clone());
            continue;
        };
        let verdicts: Vec<&str> = map("accepts").iter().filter(|(r, _)| of(r) == *id).filter_map(|(_, v)| v.as_str()).collect();
        let notes = match old["holdsup_lock"] == 1 {
            false => Notes::Both,
            true if edited(id.split('#').next().unwrap_or("")) => Notes::New,
            true => Notes::NewAndSameFile,
        };
        if let Some(i) = compare(id, was, now, &verdicts, notes, &solve, trust_changes) {
            items.push(i);
            changed.push(id.clone());
        }
        items.extend(granted(id, &w, &set.root, &base, &changes));
    }
    // In Go, the lock only has the text of a rule that can't be read, and not of what it calls in other files.
    let unread = map("contracts").iter().filter(|(id, c)| c["unread"].is_string() && !changed.contains(id)).filter_map(|(id, _)| id.split('#').next());
    for file in unread.filter(|f| langs::language_of(Path::new(f)).is_some_and(|l| l.dir == "go")).collect::<BTreeSet<_>>() {
        items.extend(from_elsewhere(&set.root, file, &w, &changes, nearby()));
    }
    items.extend(own_lock(&set.root, &old, &as_lock(&w), &solve, !trust_changes));
    let mut files = map("files").clone();
    for (file, was) in unsaved(&set.root, &base, &w, &files) {
        files.insert(file, was);
    }
    // The contracts of a header are read with the proof files that include it.
    let compiled = |file: &str| langs::by_ending(Path::new(file)).is_some_and(|l| l.dir == "c");
    let mut same: Vec<&String> = Vec::new();
    for (file, was) in &files {
        let message = match w.files.get(file) {
            // The project's code has run since, and could have written the approved text into a file that only turned up then.
            Some(now) if now == was && (langs::is_proof(Path::new(file)) || !edited(file)) => {
                if compiled(file) {
                    same.push(file);
                } else {
                    items.extend(from_elsewhere(&set.root, file, &w, &changes, nearby()));
                }
                continue;
            }
            Some(_) => "this proof file has changed. holdsup can't read its rules, so it cannot tell whether they got weaker",
            None => "this approved proof file is gone",
        };
        items.push(Item::new(file, if w.files.contains_key(file) { "changed" } else { "removed" }, !trust_changes, message));
        changed.push(file.clone());
    }
    let same: Vec<&String> = same.into_iter().filter(|f| langs::is_proof(Path::new(f))).collect();
    if !same.is_empty() && changes.names.iter().any(|f| !f.ends_with(FILE)) {
        let before = Before::new(&set.root, &base, &changes);
        for file in same {
            let found = match &before {
                Ok(b) => b.compare("c", file, set, &changes, !trust_changes),
                Err(e) => vec![unsure(file, e)],
            };
            for i in found {
                changed.push(i.id.clone());
                items.push(i);
            }
        }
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

/// Asks the solver how the second contract compares with the first.
type Solve<'a> = dyn Fn(&Json, &Json) -> Option<(Relation, Option<Gap>)> + 'a;

/// What is different between an approved contract and the proposed one, if anything. `verdicts` are the approved ones of its rules.
fn compare(id: &str, was: &Json, now: &Json, verdicts: &[&str], notes: Notes, solve: &Solve, trust: bool) -> Option<Item> {
    let (was, now) = (&marked(was, id), &marked(now, id));
    let mut parts = Vec::new();
    let mut settings_only = true;
    let mut part = |name: &str, a: String, b: String| parts.push((name.to_owned(), a, b));
    if was["target"] != now["target"] {
        part("checks another function", value(&was["target"]), value(&now["target"]));
        settings_only = false;
    }
    let mut why: Vec<String> = Vec::new();
    let list = |j: &Json| j.as_array().cloned().unwrap_or_default();
    // The solver only sees numbers, and can't tell a text from the list of them.
    for (a, b) in list(&was["inputs"]).iter().zip(&list(&now["inputs"])).filter(|(a, b)| a[0] == b[0]) {
        why.extend(another_kind(&a[1], &b[1]).map(|k| format!("In the input `{}`, {} became {}", a[0].as_str().unwrap_or(""), k.0, k.1)));
    }
    if was["inputs"] != now["inputs"] {
        let (a, b) = (ranges(&was["inputs"]), ranges(&now["inputs"]));
        let alike = a == b;
        let more = |text: String, j: &Json| if alike { format!("{text} ({})", kinds(j).join(", ")) } else { text };
        part("inputs", more(a, &was["inputs"]), more(b, &now["inputs"]));
    }
    // What comes from the code can change, so today's numbers don't say whether two ranges are the same.
    let values = notes == Notes::Both && was["uses"] != now["uses"];
    if values {
        why.push(INPUTS.to_owned());
    }
    if values && was["inputs"] == now["inputs"] {
        let all = ranges(&was["inputs"]);
        part("inputs", format!("{all}   (as it was written)"), format!("{all}   (written in another way)"));
    }
    if let Some((a, b)) = another_kind(&was["result"], &now["result"]) {
        why.push(format!("In the result, {a} became {b}"));
        part("result", a.into(), b.into());
    }
    let same_kinds = ["inputs", "result"].iter().all(|k| kinds(&was[k]) == kinds(&now[k]));
    // Rules that the solver must not see: with today's code in them, they say something about the result that nobody has promised.
    let mut aside: Vec<Json> = Vec::new();
    let (mut unclear, mut differ) = (values, Vec::new());
    for (key, title) in [("requires", "callers must ensure"), ("ensures", "promise")] {
        let (a, b) = (list(&was[key]), list(&now[key]));
        let get = |xs: &[Json], n: &Json| xs.iter().find(|r| r["name"] == *n).cloned();
        for r in a.iter().chain(b.iter().filter(|r| get(&a, &r["name"]).is_none())) {
            let (x, y) = (get(&a, &r["name"]), get(&b, &r["name"]));
            let change = match change(x.as_ref(), y.as_ref(), notes, solve) {
                c if key == "requires" => condition(c, x.as_ref(), y.as_ref(), notes),
                Change::Rule if key == "ensures" && only_names(&was["result"]) => Change::Code(TODAY),
                c => c,
            };
            if key == "ensures" && (matches!(change, Change::Code(OLD)) || [&x, &y].into_iter().flatten().any(calls_checked)) {
                aside.push(r["name"].clone());
            }
            if matches!(change, Change::None) {
                continue;
            }
            if let Change::Code(reason) = change {
                unclear = true;
                why.push(format!("The rule \"{}\" {reason}", r["name"].as_str().unwrap_or("")));
            }
            differ.push(r["name"].clone());
            let text = |r: Option<Json>| r.map_or("(none)".to_owned(), |r| r["text"].as_str().unwrap_or("").to_owned());
            let (x, y) = (text(x), text(y));
            let y = if x == y { format!("{y}   (something that this uses has changed)") } else { y };
            part(&format!("{title} \"{}\"", r["name"].as_str().unwrap_or("")), x, y);
        }
    }
    let errors = |c: &Json| Some(c["may_fail"].clone()).filter(Json::is_object);
    let (x, y) = (errors(was), errors(now));
    let changed = match change(x.as_ref(), y.as_ref(), notes, solve) {
        Change::Code(OLD_VALUES) => by_meaning(x.as_ref(), y.as_ref(), notes),
        c => condition(c, x.as_ref(), y.as_ref(), notes),
    };
    if !matches!(changed, Change::None) {
        if let Change::Code(reason) = changed {
            unclear = true;
            why.push(format!("The rule about errors {reason}"));
        }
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
    let seen = |c: &Json| {
        let mut c = c.clone();
        c["ensures"] = list(&c["ensures"]).into_iter().filter(|r| !aside.contains(&r["name"])).collect();
        c
    };
    let found = if logic_changed && same_absent && same_kinds { solve(&seen(was), &seen(now)) } else { None };
    // What the solver found lost is lost. But that nothing is lost only counts if it saw all of it.
    let found = found.map(|f| if unclear && matches!(f.0, Relation::Same | Relation::Stronger) { (Relation::CannotTell, None) } else { f });
    let lost = found.as_ref().and_then(|f| f.1.clone()).map_or(String::new(), |g| match g {
        Gap::Input(i) => format!(". No longer checked: {}", inputs([was, now], &i)),
        Gap::Result(i, r) => format!(". Now accepted: for {}, the result {}", inputs([was, now], &i), value(&texts::result(&now["result"], &r))),
        Gap::Failure(i) => format!(". Now accepted: an error for {}", inputs([was, now], &i)),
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
                .filter(|(b, a)| differ.contains(&a["name"]) && solve(&only(was, a), &only(now, b)).is_none_or(|r| r.0 != Relation::Same))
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
    why.truncate(3);
    let why: String = why.iter().map(|w| format!(". {w}")).collect();
    item.message = match (item.relation, logic_changed, settings_only) {
        (Some("cannot tell"), ..) => format!("this approved contract has changed. holdsup cannot tell whether it is weaker{why}{lost}"),
        (Some("same"), ..) => "this approved contract has changed. What it promises is the same".into(),
        (Some(r), ..) => format!("this approved contract has changed, and is {r}{why}{lost}"),
        (None, true, _) => format!("this approved contract has changed. holdsup cannot tell whether it is weaker{why}"),
        (None, false, false) => "this contract now checks a different function".into(),
        (None, false, true) => "the settings of this approved contract have changed".into(),
    };
    item.parts = parts;
    Some(item)
}

/// What a rule says, without how it is written. The text only counts where holdsup can't read the rule, and in functions from other files that
/// take a value from the code: the logic only has the one of today. The function that the contract is about is never the same as another one, even if
/// both do the same today: a rule that compares the result with it always holds.
fn meaning(r: &Json, notes: Notes) -> Json {
    let Some(logic) = r["logic"].as_array() else { return r.clone() };
    let one = |f: &Json| {
        let checked = f["from"] == "checked";
        let mut f = without_note(f);
        if let Some(o) = f.as_object_mut() {
            if notes != Notes::Both {
                o.remove("reads");
            } else if checked {
                o.insert("from".into(), "checked".into());
            }
        }
        f
    };
    json!([r["name"], logic.iter().map(one).collect::<Vec<_>>()])
}

fn without_note(f: &Json) -> Json {
    let mut f = f.clone();
    f.as_object_mut().map(|o| o.remove("from"));
    f
}

/// Which locks note whose the functions are that a rule calls. The first version of the lock doesn't.
#[derive(Clone, Copy, PartialEq)]
enum Notes {
    Both,
    New,
    /// Also only the new one, but the proof file is as it was when the lock was approved.
    NewAndSameFile,
}

/// How a rule differs from the approved one.
enum Change {
    None,
    /// The solver can compare the two: all that they say is in them.
    Rule,
    /// The solver can't, for this reason.
    Code(&'static str),
}
const CALLS: &str = "has changed, and calls code from outside of the proof file. With the code as it is now, two different rules can look the same";
const OTHER: &str = "counts on a function from outside of the proof file, and what that does may have changed";
const HELPER: &str = "counts on a function from outside of the proof file, which has changed, and which calls other code or takes a value from it. With the code as it is now, two different functions can look the same";
const INPUTS: &str = "The ranges of the inputs have changed, and take a value from outside of the proof file, or did so before. With the value that it has now, two different ranges can look the same";
const TODAY: &str = "has changed. The function can only return a few texts or names today, and which ones comes from the code. With another one, the two rules could differ";
const VALUES: &str = "has changed, and takes a value from outside of the proof file. With the value that it has now, two different rules can look the same";
const OLD_VALUES: &str = "has changed. The approved lock is from an older holdsup, which didn't note whether a rule takes a value from outside of the proof file. Read it and approve it once";
const OLD: &str = "calls other functions, and something in them or in the rule has changed. The approved lock is from an older holdsup, which didn't note where these functions are from. Read it and approve it once";

/// Whether a type has a part that is one of a few names, such as `'ok'` or `'error'`.
fn only_names(t: &Json) -> bool {
    match t {
        Json::Array(xs) => xs.iter().any(only_names),
        Json::Object(o) => o.get("union").and_then(Json::as_array).is_some_and(|vs| vs.iter().all(|v| v[1] == "unit")) || o.values().any(only_names),
        _ => false,
    }
}

fn by_meaning(x: Option<&Json>, y: Option<&Json>, notes: Notes) -> Change {
    if x.map(|r| meaning(r, notes)) == y.map(|r| meaning(r, notes)) { Change::None } else { Change::Rule }
}

/// A condition on the inputs promises nothing about what it calls. As long as it is written the same, all that counts is for which inputs it is
/// true, and the solver can compare that. A lock from an older holdsup doesn't say more.
fn condition(c: Change, x: Option<&Json>, y: Option<&Json>, notes: Notes) -> Change {
    match c {
        Change::Code(why) if why == VALUES || why == OLD_VALUES || notes == Notes::Both && why != OTHER => Change::Code(why),
        _ => by_meaning(x, y, notes),
    }
}

/// The part of a rule's logic that is a promise. It has the rule and what it calls in the proof file.
struct Promise {
    own: Vec<Json>,
    /// Where the other functions are that it calls, in the logic.
    code: Vec<usize>,
    /// Whether it calls the function that the contract is about. What that does may change freely, as long as the rules hold.
    checked: bool,
}

/// `whole` also takes in what is from other files, all but the function that the contract is about.
fn promise(logic: &[Json], start: usize, whole: bool) -> Promise {
    let (mut places, mut code, mut checked, mut own) = (vec![start], vec![], false, vec![]);
    while let Some(f) = places.get(own.len()).and_then(|i| logic.get(*i)) {
        let mut f = without_note(f);
        rename_calls(&mut f, &mut |name| {
            let i = name.strip_prefix('f').and_then(|n| n.parse::<usize>().ok()).unwrap_or(usize::MAX);
            let place = |all: &mut Vec<usize>| {
                all.iter().position(|x| *x == i).unwrap_or_else(|| {
                    all.push(i);
                    all.len() - 1
                })
            };
            match logic.get(i).map(|f| f["from"].as_str()) {
                Some(Some("checked")) => {
                    checked = true;
                    "checked".into()
                }
                Some(None) => format!("f{}", place(&mut places)),
                Some(_) if whole => format!("f{}", place(&mut places)),
                _ => format!("code{}", place(&mut code)),
            }
        });
        own.push(f);
    }
    Promise { own, code, checked }
}

/// Whether a rule calls the function that the contract is about, also through others.
fn calls_checked(r: &Json) -> bool {
    r["logic"].as_array().is_some_and(|l| promise(l, 0, true).checked)
}

/// A promise can be about code, as in `f(n) <= f(n + 1)` or `is_ok(f(n))`. The logic has that code as it is now, and for this code the rule is
/// true. So is any weaker one, and the solver would say that the two are the same.
fn change(x: Option<&Json>, y: Option<&Json>, notes: Notes, solve: &Solve) -> Change {
    // The same goes for a value from the code. A lock from an older holdsup doesn't say whether a rule has one.
    let part = |r: Option<&Json>, k: &str| r.map_or(Json::Null, |r| r[k].clone());
    if notes == Notes::Both && x.is_some() && y.is_some() && part(x, "uses") != part(y, "uses") {
        return Change::Code(VALUES);
    }
    let code = |r: Option<&Json>| -> String { r.and_then(|r| r["text"].as_str()).unwrap_or("").split_whitespace().collect() };
    let other_text = notes != Notes::Both && x.is_some() && code(x) != code(y);
    if x.map(|r| meaning(r, notes)) == y.map(|r| meaning(r, notes)) {
        return if other_text { Change::Code(OLD_VALUES) } else { Change::None };
    }
    let logic = |r: Option<&Json>| r.and_then(|r| r["logic"].as_array().cloned());
    let (x, y) = (logic(x), logic(y));
    let calls = |l: &Option<Vec<Json>>| {
        let p = l.as_ref().map(|l| promise(l, 0, false));
        p.is_some_and(|p| p.checked || !p.code.is_empty())
    };
    if notes != Notes::Both && x.as_ref().is_some_and(|l| l.len() > 1) {
        // The same rule as before. What it calls now says what it called then.
        return if notes == Notes::NewAndSameFile && y.is_some() && !calls(&y) { Change::Rule } else { Change::Code(OLD) };
    }
    if other_text {
        return Change::Code(OLD_VALUES);
    }
    if let (Some(x), Some(y)) = (&x, &y) {
        let (a, b) = (promise(x, 0, false), promise(y, 0, false));
        if a.own == b.own && a.code.len() == b.code.len() {
            let (mut seen, mut why) = (vec![], None);
            for (i, j) in a.code.iter().zip(&b.code) {
                let new = helper(x, *i, y, *j, solve, &mut seen);
                why = if new == Some(HELPER) { new } else { why.or(new) };
            }
            return why.map_or(Change::None, Change::Code);
        }
    }
    if calls(&x) || calls(&y) { Change::Code(CALLS) } else { Change::Rule }
}

/// What is different between two functions from other files that a rule calls, if anything. The code that such a function calls, and the values
/// that it takes, can change later. So if it was written anew, today's results only count if it has neither.
fn helper(x: &[Json], i: usize, y: &[Json], j: usize, solve: &Solve, seen: &mut Vec<(usize, usize)>) -> Option<&'static str> {
    if seen.contains(&(i, j)) {
        return None;
    }
    seen.push((i, j));
    let (a, b) = (promise(x, i, false), promise(y, j, false));
    if a.own == b.own && a.code.len() == b.code.len() {
        let all: Vec<_> = a.code.iter().zip(&b.code).filter_map(|(i, j)| helper(x, *i, y, *j, solve, seen)).collect();
        return all.iter().find(|w| **w == HELPER).or(all.first()).copied();
    }
    let reads = |p: &Promise| p.own.first().map_or(Json::Null, |f| f["reads"].clone());
    let open = |p: &Promise| !p.code.is_empty() || p.checked || !reads(p).is_null();
    // With the same text, only the values are others.
    if (reads(&a).is_null() || reads(&a) != reads(&b)) && (open(&a) || open(&b)) {
        return Some(HELPER);
    }
    (!does_the_same(&promise(x, i, true), &promise(y, j, true), solve)).then_some(OTHER)
}

/// Whether two functions surely give the same result for all inputs. Only for plain values.
fn does_the_same(a: &Promise, b: &Promise, solve: &Solve) -> bool {
    let (Some(f), Some(g)) = (a.own.first(), b.own.first()) else { return false };
    if a.own == b.own {
        return true;
    }
    let types = |f: &Json| -> Vec<Json> { f["params"].as_array().into_iter().flatten().map(|p| p[1].clone()).collect() };
    if a.checked || b.checked || types(f) != types(g) || f["result"] != g["result"] {
        return false;
    }
    let result = &f["result"];
    let same = match (result.as_str(), result.get("bv")) {
        (Some("f64"), _) => "f64.same",
        (Some("int"), _) => "int.eq",
        (Some("bool"), _) => "bool.eq",
        (_, Some(_)) => "bv.eq",
        _ => return false,
    };
    let any = |t: &Json| match vir::parse_type(t).ok()? {
        vir::Type::F64 => Some(json!({"f64_any": true})),
        vir::Type::Int => Some(json!({"int_range": [null, null]})),
        vir::Type::Bool => Some(json!({"bool_any": true})),
        vir::Type::Bv { bits, signed } if bits <= 64 => {
            let (low, high) = if signed { (-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1) } else { (0, (1i128 << bits) - 1) };
            Some(json!({"bv_range": [low.to_string(), high.to_string()], "bits": bits, "signed": signed}))
        }
        _ => None,
    };
    let Some(inputs) = types(f).iter().enumerate().map(|(i, t)| Some(json!([format!("x{i}"), any(t)?]))).collect::<Option<Vec<_>>>() else { return false };
    // A contract that says of a result that it is the one of this function.
    let gives = |p: &Promise| {
        let params: Vec<Json> = std::iter::once(json!(["r", result])).chain(types(f).iter().enumerate().map(|(i, t)| json!([format!("x{i}"), t]))).collect();
        let args: Vec<Json> = (0..inputs.len()).map(|i| json!({"var": format!("x{i}")})).collect();
        let mut logic = vec![json!({"params": params, "result": "bool", "body": [{"return": {"op": same, "args": [{"var": "r"}, {"call": "f1", "args": args}]}}]})];
        logic.extend(p.own.iter().map(|f| {
            let mut f = f.clone();
            rename_calls(&mut f, &mut |n| n.strip_prefix('f').and_then(|n| n.parse::<usize>().ok()).map_or(String::new(), |i| format!("f{}", i + 1)));
            f
        }));
        json!({"inputs": inputs, "result": result, "requires": [], "ensures": [{"name": "same", "text": "", "logic": logic}], "unroll": 64})
    };
    solve(&gives(a), &gives(b)).is_some_and(|r| r.0 == Relation::Same)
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

/// A contract that says of each text that it is one. Locks from the first version have no such marks, and not every type inside of a rule
/// gets one today. But a type with this size is always a text: languages with texts give their lists another size, or other numbers.
/// Ranges say it themselves, and there were none for texts then.
fn marked(j: &Json, id: &str) -> Json {
    let mark = match langs::language_of(Path::new(id.split('#').next().unwrap_or(""))).map(|l| l.dir) {
        Some("python") => json!(true),
        Some("typescript") => json!("utf-16"),
        Some("go") => json!("utf-8"),
        _ => return j.clone(),
    };
    fn add(j: &mut Json, mark: &Json) {
        match j {
            Json::Array(xs) => xs.iter_mut().for_each(|x| add(x, mark)),
            Json::Object(o) => {
                if o.get("elem").is_some_and(|e| e == "int") && o.get("max").is_some_and(|m| *m == 128) && !o.contains_key("array") && !o.contains_key("text") {
                    o.insert("text".into(), mark.clone());
                }
                o.values_mut().for_each(|v| add(v, mark));
            }
            _ => {}
        }
    }
    let mut j = j.clone();
    add(&mut j, &mark);
    j
}

/// What each list in a range or type is, in order.
fn kinds(j: &Json) -> Vec<&'static str> {
    match j {
        Json::Array(xs) => xs.iter().flat_map(kinds).collect(),
        Json::Object(o) => {
            let item = o.get("array_of").or(o.get("elem"));
            let kind = item.map(|i| match vir::Units::of(&j["text"]) {
                Some(vir::Units::CodePoints) => "a text",
                Some(vir::Units::Utf16) => "a text of UTF-16 units",
                Some(vir::Units::Utf8) => "a text of UTF-8 bytes",
                None if i == "int" || i.get("int_range").is_some() => "a list of integers",
                None => "a list",
            });
            kind.into_iter().chain(o.values().flat_map(kinds)).collect()
        }
        _ => vec![],
    }
}

/// Where one of the two has a text and the other something else.
fn another_kind(a: &Json, b: &Json) -> Option<(&'static str, &'static str)> {
    let text = |k: &str| k.starts_with("a text");
    let (a, b) = kinds(a).into_iter().zip(kinds(b)).find(|(a, b)| a != b && (text(a) || text(b)))?;
    // Which units it has only matters next to another text.
    let short = |k: &'static str| if text(k) && !(text(a) && text(b)) { "a text" } else { k };
    Some((short(a), short(b)))
}

/// Either of the contracts can say what is a text.
fn inputs(contracts: [&Json; 2], i: &Json) -> String {
    let shown = contracts.iter().fold(i.clone(), |i, c| {
        let ds: Option<Vec<_>> = c["inputs"].as_array().into_iter().flatten().map(|p| Some((p[0].as_str()?.to_owned(), vir::parse_domain(&p[1]).ok()?))).collect();
        texts::inputs(&ds.unwrap_or_default(), &i)
    });
    shown.as_object().into_iter().flatten().map(|(k, v)| format!("{k} = {}", value(v))).collect::<Vec<_>>().join(", ")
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
                rename_calls(&mut f, &mut |name| format!("{prefix}{name}"));
                let o = f.as_object_mut()?;
                o.remove("from");
                o.remove("reads");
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

fn rename_calls(j: &mut Json, new: &mut dyn FnMut(&str) -> String) {
    match j {
        Json::Array(xs) => xs.iter_mut().for_each(|x| rename_calls(x, new)),
        Json::Object(o) => {
            for (k, v) in o.iter_mut() {
                match v {
                    Json::String(f) if k == "call" => *f = new(f),
                    _ => rename_calls(v, new),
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
