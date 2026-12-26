//! Which changed files the rules of a proof file can depend on, for languages where holdsup only knows words and not which file is loaded.

use crate::before::is_text;
use crate::gate::at_base;
use crate::langs;
use crate::names::{self, defines, made_by_running};
use crate::work::{Base, Changes};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// A file with code in the project.
struct Code {
    path: PathBuf,
    text: String,
    says: BTreeSet<String>,
    /// By what others can name it: its file, and what it defines for them.
    called: BTreeSet<String>,
    /// Whether its name looks like the one of a test.
    test: bool,
}

pub struct Nearby<'a> {
    root: &'a Path,
    base: &'a Base,
    changes: &'a Changes,
    code: Vec<Code>,
}

/// A name in a form that is the same for `fee_limits.rb`, `FeeLimits` and `fee-limits`.
fn plain(name: &str) -> String {
    name.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// The words of a text in that form. `fee-limits` and `fee.limits` also count as one.
fn says(text: &str) -> BTreeSet<String> {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let single = text.split(|c| !is_word(c));
    single.chain(text.split(|c| !is_word(c) && c != '-')).filter(|w| w.len() > 1).map(plain).collect()
}

fn stem(f: &Path) -> String {
    plain(f.file_name().unwrap_or_default().to_string_lossy().split('.').next().unwrap_or(""))
}

fn is_test(f: &Path) -> bool {
    let name = f.file_name().unwrap_or_default().to_string_lossy();
    let (words, stem) = (name.to_ascii_lowercase(), name.split('.').next().unwrap_or(""));
    let test = ["test", "tests", "spec"].iter().any(|t| words.split(['.', '_', '-']).any(|w| w == *t)) || ["Test", "Tests", "Spec"].iter().any(|t| stem.ends_with(t));
    // In Go, a test file belongs to the same package as the proof file.
    test && !words.ends_with(".go") && !langs::is_proof(f)
}

/// Code that loads files by a pattern or from a list of a folder, so that no file has to name another one.
fn loads_many(text: &str) -> bool {
    ["glob(", "glob '", "glob \"", "Glob", "Dir[", "Dir.", "readdir", "scandir", "list.files", "listdir", "Path.wildcard", "File::Find", "Zeitwerk", "autoload"].iter().any(|w| text.contains(w))
}

impl<'a> Nearby<'a> {
    // ponytail: reads all code of the project once. Files above a megabyte are data that somebody wrote as code, and count as named by nobody.
    pub fn new(root: &'a Path, base: &'a Base, changes: &'a Changes) -> Self {
        let all: BTreeSet<&PathBuf> = changes.files().chain(&changes.names).filter(|f| langs::by_ending(f).is_some()).collect();
        let read = |f: &PathBuf| {
            let path = changes.top.join(f);
            let small = std::fs::metadata(&path).is_ok_and(|m| m.is_file() && m.len() < 1_000_000);
            let text = small.then(|| std::fs::read(&path).ok()).flatten().map(|t| String::from_utf8_lossy(&t).into_owned())?;
            let called = names::given_to_others(&text).iter().map(|n| plain(n)).chain([stem(f)]).filter(|n| n.len() > 1).collect();
            Some(Code { path: f.clone(), says: says(&text), called, test: is_test(f), text })
        };
        Nearby { root, base, changes, code: all.into_iter().filter_map(read).collect() }
    }

    /// The changed files that something in a proof file can come from. One that looks like a test or like a text for people is left out if no
    /// other code of the project names it.
    pub fn changed(&self, proof: &Path, text: &str) -> Vec<&'a PathBuf> {
        let here = sys::real(proof).ok();
        let own = |f: &Path| f.file_name().is_some_and(|n| n == crate::gate::FILE) || f.components().any(|c| c.as_os_str() == ".holdsup");
        let changed: Vec<&PathBuf> = self.changes.names.iter().filter(|f| !own(f) && sys::real(&self.changes.top.join(f)).ok() != here).collect();
        if !changed.iter().any(|f| is_text(f) || is_test(f)) {
            return changed;
        }
        let (mut in_use, mut tests): (Vec<&Code>, Vec<&Code>) = self.code.iter().partition(|c| !c.test);
        let mut said = says(text);
        said.extend(in_use.iter().flat_map(|c| c.says.iter().cloned()));
        loop {
            let (named, rest): (Vec<&Code>, Vec<&Code>) = tests.into_iter().partition(|t| !t.called.is_disjoint(&said));
            tests = rest;
            if named.is_empty() {
                break;
            }
            said.extend(named.iter().flat_map(|c| c.says.iter().cloned()));
            in_use.extend(named);
        }
        let language = langs::by_ending(proof).map(|l| l.dir);
        let many = in_use.iter().any(|c| langs::by_ending(&c.path).map(|l| l.dir) == language && loads_many(&c.text));
        let read_by_code = |f: &Path| {
            let name = f.file_name().unwrap_or_default().to_string_lossy();
            text.contains(&*name) || in_use.iter().any(|c| c.text.contains(&*name))
        };
        // A test that is gone has nobody left who could name it, but its name can still be there.
        let used = |f: &PathBuf| if is_text(f) { read_by_code(f) } else { !is_test(f) || many || in_use.iter().any(|c| c.path == *f) || said.contains(&stem(f)) };
        changed.into_iter().filter(|f| used(f)).collect()
    }

    /// The names that mean something else now: what the changed files define, and also what files define that these load from now on.
    pub fn made(&self, changed: &[&PathBuf], language: &str) -> BTreeSet<String> {
        let same = |f: &Path| langs::by_ending(f).is_some_and(|l| l.dir == language);
        let mut out = BTreeSet::new();
        let mut new: BTreeSet<String> = BTreeSet::new();
        for f in changed {
            let Ok(text) = std::fs::read(self.changes.top.join(f)) else { continue };
            let text = String::from_utf8_lossy(&text);
            out.extend(defines(&text));
            out.extend(made_by_running(langs::by_ending(f).map_or("", |l| l.dir), &text));
            if same(f) {
                let before = at_base(self.root, self.base, &sys::slashed(f)).map(|t| says(&String::from_utf8_lossy(&t))).unwrap_or_default();
                new.extend(says(&text).difference(&before).cloned());
            }
        }
        let mut rest: Vec<&Code> = self.code.iter().filter(|c| same(&c.path) && !changed.contains(&&c.path)).collect();
        while !new.is_empty() {
            let (loaded, others): (Vec<&Code>, Vec<&Code>) = rest.into_iter().partition(|c| new.contains(&stem(&c.path)));
            rest = others;
            new = loaded.iter().flat_map(|c| c.says.iter().cloned()).collect();
            loaded.iter().for_each(|c| out.extend(defines(&c.text).into_iter().chain(made_by_running(language, &c.text))));
        }
        out
    }

    /// Whether the changed files declare the checked function with another result now, as text before and after. Its rules can be true for
    /// every value of the new type.
    pub fn result(&self, changed: &[&PathBuf], about: &[String]) -> Option<(String, String)> {
        let results = |read: &dyn Fn(&Path) -> Option<Vec<u8>>| -> BTreeSet<String> {
            let texts = changed.iter().filter(|f| langs::by_ending(f).is_some()).filter_map(|f| read(f)).map(|t| String::from_utf8_lossy(&t).into_owned());
            texts.flat_map(|t| about.iter().flat_map(|a| names::results(&t, a)).collect::<Vec<_>>()).collect()
        };
        let (was, now) = (results(&|f| at_base(self.root, self.base, &sys::slashed(f))), results(&|f| std::fs::read(self.changes.top.join(f)).ok()));
        let show = |all: &BTreeSet<String>| all.iter().cloned().collect::<Vec<_>>().join(", ");
        (was != now).then(|| (show(&was), show(&now)))
    }
}
