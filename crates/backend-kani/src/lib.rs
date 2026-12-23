//! Rust, through Kani.
//!
//! `contract!` in frontends/rust makes two things of one contract: a proof for Kani, and an entry in a program that runs the real
//! function. holdsup decides what Kani's answer is worth: `PROVEN` needs a complete run without anything that Kani skips, and
//! `BROKEN` needs the real function to fail on the same input.

mod cargo;
mod decide;
mod kani;
mod mir;
mod same;
mod tested;
mod text;
mod trace;

use backends::{Problem, Settings, only_checked_outside, rule};
use cargo::Package;
use decide::Case;
use engine::runner::Runner;
use engine::{Report, Verdict};
use kani::{Answer, How, Kani, Kind};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use vir::Domain;

pub struct Contract {
    /// Its name in the program that runs the contracts.
    id: String,
    name: String,
    /// Kani's name for it.
    proof: String,
    file: PathBuf,
    line: u32,
    inputs: Vec<(String, Domain)>,
    /// Names and texts.
    requires: Vec<(String, String)>,
    ensures: Vec<(String, String)>,
    may_panic: Option<String>,
    unwind: u64,
    timeout: u64,
}

pub fn check(files: &[PathBuf], s: &Settings) -> (Vec<Report>, Vec<Problem>) {
    let kani = Kani::find(s.home);
    let mut packages: BTreeMap<PathBuf, Vec<&PathBuf>> = BTreeMap::new();
    let (mut reports, mut problems) = (vec![], vec![]);
    for f in files {
        match cargo::home_of(f) {
            Some(d) => packages.entry(d).or_default().push(f),
            None => problems.push(problem(f, s, "there is no `Cargo.toml` above this file".into())),
        }
    }
    for (dir, files) in packages {
        match check_package(&dir, &files, s, &kani, &mut problems) {
            Ok(r) => reports.extend(r),
            Err(p) => problems.push(p),
        }
    }
    (reports, problems)
}

fn shown(f: &Path, s: &Settings) -> String {
    sys::slashed(f.strip_prefix(s.root).unwrap_or(f))
}

fn problem(f: &Path, s: &Settings, message: String) -> Problem {
    Problem { file: shown(f, s), line: 1, message }
}

const OUTSIDE: &str = "this contract is outside of the folder that the test names, so nobody checks it";

/// All files with Rust code in a package, by their real places. Links are followed, and other packages left out.
fn sources(dir: &Path, seen: &mut Vec<PathBuf>, out: &mut BTreeMap<PathBuf, String>) {
    let Ok(real) = dir.canonicalize() else { return };
    if seen.contains(&real) {
        return;
    }
    seen.push(real);
    for p in std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()) {
        if p.is_dir() {
            if !p.join("Cargo.toml").is_file() && !p.join("CACHEDIR.TAG").is_file() && !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.')) {
                sources(&p, seen, out);
            }
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.insert(p.canonicalize().unwrap_or(p.clone()), std::fs::read_to_string(&p).unwrap_or_default());
        }
    }
}

/// The code of all packages that belong to the user.
fn code(p: &Package) -> BTreeMap<PathBuf, String> {
    let mut out = BTreeMap::new();
    p.local.iter().for_each(|d| sources(d, &mut vec![], &mut out));
    out
}

fn check_package(dir: &Path, files: &[&PathBuf], s: &Settings, kani: &Result<Kani, String>, problems: &mut Vec<Problem>) -> Result<Vec<Report>, Problem> {
    let manifest = dir.join("Cargo.toml");
    let mut p = Package::read(dir, s).map_err(|e| problem(&manifest, s, e))?;
    let before = code(&p);
    let cmd = p.build().map_err(|e| Problem { file: shown(&p.workspace.join(&e.file), s), ..e })?;
    let mut all = match &cmd {
        Some(cmd) => p.describe(cmd).map_err(|e| problem(&manifest, s, e))?,
        None => vec![],
    };
    let real = |f: &Path| f.canonicalize().unwrap_or_else(|_| f.to_owned());
    // The compiler can have another name for the file, such as `src/../proofs/tax_proof.rs`.
    for c in &mut all {
        if let Some(f) = files.iter().find(|f| real(f) == real(&c.file)) {
            c.file = f.to_path_buf();
        }
    }
    if let (Some(visit), Some(cmd)) = (s.visit, &cmd) {
        let mut program = Runner::new(cmd.clone());
        let named = |rules: &[(String, String)]| rules.iter().map(|(n, t)| rule(n, t)).collect();
        for c in all.iter().filter(|c| files.iter().any(|f| real(f) == real(&c.file))) {
            let file = shown(&c.file, s);
            visit(&vir::Contract {
                id: format!("{file}#{}", c.name),
                function_name: c.name.clone(),
                label: c.name.clone(),
                function: Err(only_checked_outside()),
                file,
                line: c.line,
                inputs: c.inputs.clone(),
                requires: named(&c.requires),
                ensures: named(&c.ensures),
                may_fail: c.may_panic.as_ref().map(|t| rule("may panic", t)),
                unroll: 0,
                timeout_ms: 0,
                trusted: vec![],
            }, &c.id, &mut program);
        }
        return Ok(vec![]);
    }
    p.contracts = all.iter().filter_map(|c| Some(c.proof.rsplit_once("::")?.0.to_owned())).collect();

    // A contract that isn't checked must not go unnoticed.
    for f in files.iter().filter(|f| !all.iter().any(|c| real(&c.file) == real(f))) {
        let name = f.file_stem().unwrap_or_default().to_string_lossy();
        problems.push(problem(f, s, format!("the crate has no contracts from this file. Is it missing a line such as `#[cfg(feature = \"holdsup\")] mod {name};`?")));
    }
    for f in files {
        let mut compiled: Vec<u64> = all.iter().filter(|c| real(&c.file) == real(f)).map(|c| c.line.into()).collect();
        let text = std::fs::read_to_string(f).unwrap_or_default();
        for (line, name) in text::hidden(&text).into_iter().filter(|(l, _)| !compiled.contains(l)) {
            problems.push(Problem { file: shown(f, s), line, message: format!("`{name}!` could have a contract that isn't compiled, and nobody would notice. Move it to another file, or write the contract with `contract!`") });
        }
        for (line, message) in text::contracts(&text) {
            let found = compiled.iter().position(|l| *l == line);
            if let Some(i) = found {
                compiled.swap_remove(i);
            }
            if let Some(message) = message.or_else(|| found.is_none().then(|| "this contract is not compiled, so nobody checks it. Is there a `#[cfg(...)]` that switches it off, or is it inside of a macro?".into())) {
                problems.push(Problem { file: shown(f, s), line, message });
            }
        }
    }
    // Contracts in other files are never read, and neither are those that a macro would make.
    for (f, text) in before.iter().filter(|(f, _)| !f.to_string_lossy().ends_with("_proof.rs")) {
        for (line, _) in text::contracts(text) {
            problems.push(Problem { file: shown(f, s), line, message: "nobody checks this `contract!`. Contracts belong in a file whose name ends with `_proof.rs`, and not in a macro of your own".into() });
        }
    }
    // The tests can also have contracts that aren't in the library.
    if std::env::var_os("HOLDSUP_RUST_FOLDER").is_some() {
        for (f, text) in before.iter().filter(|(f, _)| f.to_string_lossy().ends_with("_proof.rs") && cargo::home_of(f) == Some(real(dir)) && !files.iter().any(|o| real(o) == **f)) {
            for (line, _) in text::contracts(text).into_iter().filter(|(l, _)| !all.iter().any(|c| real(&c.file) == *f && u64::from(c.line) == *l)) {
                problems.push(Problem { file: shown(f, s), line, message: OUTSIDE.into() });
            }
        }
    }
    let mut mine = vec![];
    for (i, c) in all.iter().enumerate() {
        let name = shown(&c.file, s);
        let mut names: Vec<&String> = c.ensures.iter().map(|r| &r.0).collect();
        names.sort();
        let mistake = if !name.ends_with("_proof.rs") {
            "contracts belong in a file whose name ends with `_proof.rs`"
        } else if all[..i].iter().any(|o| o.id == c.id) {
            "there are two contracts with this name in this file. Give one another name: `contract!(name = function, { ... })`"
        } else if names.windows(2).any(|w| w[0] == w[1]) {
            "two rules of this contract have the same name"
        } else {
            if files.iter().any(|f| real(f) == real(&c.file)) {
                mine.push(c);
                continue;
            } else if std::env::var_os("HOLDSUP_RUST_FOLDER").is_none() {
                continue;
            }
            OUTSIDE
        };
        problems.push(Problem { file: name, line: c.line.into(), message: format!("`{}`: {mistake}", c.name) });
    }
    let Some(cmd) = &cmd else { return Ok(vec![]) };

    if p.settings {
        let why = "`Cargo.toml` has settings for Kani. They can switch its checks off or give it other code, so holdsup doesn't use Kani with them";
        return Ok(mine.iter().flat_map(|c| decide::failed(c, &shown(&c.file, s), cmd, Verdict::Unknown, why)).collect());
    }

    let mut cases: Vec<Case> = mine.iter().map(|c| Case::new(c, &shown(&c.file, s), cmd)).collect();
    let numbers = engine::inputs::numbers_in(&before.values().map(|t| format!("{t}\n")).collect::<String>());
    cases.iter_mut().for_each(|c| c.sample(s.inputs, &numbers));

    // Contracts with the same limits share one run of Kani, because every run compiles the crate again.
    let limits = |c: &Contract| (follow(c), s.timeout.map_or(c.timeout, |t| t.as_secs().max(1)));
    let mut answers: BTreeMap<String, Answer> = BTreeMap::new();
    let mut groups: BTreeMap<(u64, u64), Vec<String>> = BTreeMap::new();
    for c in cases.iter().filter(|c| c.is_open()) {
        groups.entry(limits(c.c)).or_default().push(c.c.proof.clone());
    }
    for ((unwind, seconds), names) in &groups {
        let got = match kani {
            Ok(k) => {
                let all = k.prove(&p, names, *unwind, *seconds, How::default()).0;
                // Code that Kani can't even read stops the whole run. Then only the contracts that use it get no answer.
                if names.len() > 1 && all.iter().all(|a| a.is_err()) {
                    names.iter().flat_map(|n| k.prove(&p, std::slice::from_ref(n), *unwind, *seconds, How::default()).0).collect()
                } else {
                    all
                }
            }
            Err(why) => vec![Err(why.clone()); names.len()],
        };
        answers.extend(names.iter().cloned().zip(got));
    }
    let divides = |a: &Answer| a.as_ref().is_ok_and(|c| c.iter().any(|c| c.kind == Kind::Floats { divides: true }));
    // Where Kani saw something new, ask it for the inputs.
    for c in cases.iter_mut().filter(|c| c.is_open()) {
        let (unwind, seconds) = limits(c.c);
        let (Ok(k), Some(answer)) = (kani, answers.get_mut(&c.c.proof)) else { continue };
        let again = |how| k.prove(&p, std::slice::from_ref(&c.c.proof), unwind, seconds, how);
        let exact = divides(answer);
        if exact {
            *answer = again(How { exact, values: false }).0.remove(0);
        }
        if answer.as_ref().is_ok_and(|checks| c.needs_values(checks)) {
            c.try_values(&again(How { exact, values: true }).1);
        }
        if answer.as_ref().is_ok_and(|checks| c.could_hold(checks)) {
            c.take_every_way(k.places(&p, &c.c.proof, unwind, seconds, &|v| kani::decode(c.c, v).is_some()));
        }
    }

    let assumptions = assumptions(&p);
    let none: Answer = Err("Kani was not asked".into());
    let finish = |c: Case| {
        let (proof, rounds) = (&c.c.proof, limits(c.c).0 - 1);
        c.finish(answers.get(proof).unwrap_or(&none), &assumptions, rounds)
    };
    let mut reports: Vec<Report> = cases.into_iter().flat_map(finish).collect();
    if code(&p) != before {
        reports.iter_mut().filter(|r| matches!(r.verdict, Verdict::Proven | Verdict::Bounded)).for_each(|r| {
            r.verdict = Verdict::Unknown;
            r.reason = Some("the code changed while it was checked. Run this again".into());
        });
    }
    // Places in Kani's answers and in panics start at the workspace.
    for r in reports.iter_mut().filter(|r| !Path::new(&r.file).is_absolute() && !s.root.join(&r.file).is_file()) {
        r.file = shown(&p.workspace.join(&r.file), s);
    }
    Ok(reports)
}

/// How often to follow loops. Making a list is a loop too, and to see that it ends takes one more round.
fn follow(c: &Contract) -> u64 {
    fn longest(d: &Domain) -> u64 {
        match d {
            Domain::Array { elem, max, .. } => longest(elem).max(*max as u64),
            Domain::Option(d, _) => longest(d),
            Domain::Record(fs) => fs.iter().map(|f| longest(&f.1)).max().unwrap_or(0),
            _ => 0,
        }
    }
    c.inputs.iter().map(|(_, d)| longest(d) + 1).max().unwrap_or(1).max(c.unwind + 1)
}

/// The version that Kani 0.68.0 is made for.
const RUST: &str = "1.100.0-nightly";

fn assumptions(p: &Package) -> Vec<String> {
    let release = if p.debug() {
        "this is a debug build. The code asks for that, with `debug_assert!` or `cfg!(debug_assertions)`, so a release build can behave differently"
    } else {
        "overflow checks are on, as in a debug build. No calculation overflows for these inputs, so a release build, which wraps around instead, gives the same results"
    };
    let mut out = vec![
        release.into(),
        format!("the code runs on 64-bit {} {}, built {}", std::env::consts::ARCH, std::env::consts::OS, p.about_build()),
        "every `static` and `thread_local!` still has its first value when the function is called, and no other thread changes it".into(),
        "`unsafe` code follows the rules that Kani doesn't check: aliasing, reading memory only after it was written, no impossible values such as a `bool` of 2, and what the documentation of each `unsafe` function asks for. For example, `from_raw_parts` needs a pointer that isn't null and a length that fits, `char::from_u32_unchecked` a real character, and `NonZero::new_unchecked` a number other than 0".into(),
        "there is enough memory and stack, and every request for memory succeeds, however large it is".into(),
        format!("Kani is correct, and the standard library and crates from elsewhere do the same in a release build, and in Rust {RUST}, which Kani comes with, as in your Rust {}", p.rust),
    ];
    let more = p.more_features();
    if !more.is_empty() {
        out.push(format!("these crates from elsewhere do the same with the features that they have in the user's other builds: {}", more.join(", ")));
    }
    out.extend(p.unseen());
    out
}
