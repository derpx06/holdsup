//! Runs the suites under `tests/`. `tests/README.md` says what each folder promises.
//!
//! `HOLDSUP_LANG` limits it to one language. `HOLDSUP_EXPECT` names the ones that must not be skipped.

use serde_json::Value as Json;
use std::path::{Path, PathBuf};
use std::process::Command;

fn check(dir: &Path) -> Result<Json, String> {
    let out = Command::new(env!("CARGO_BIN_EXE_holdsup")).args(["check", "--json"]).current_dir(dir).output().unwrap();
    serde_json::from_slice(&out.stdout).map_err(|_| format!("{}: {}", dir.display(), String::from_utf8_lossy(&out.stderr)))
}

fn wrong(suite: &str, r: &Json, has_rules: bool) -> bool {
    let (rule, verdict) = (r["rule"].as_str().unwrap(), r["verdict"].as_str().unwrap());
    let builtin = rule == engine::check::NEVER_FAILS || rule == engine::check::FAILS_AS_ALLOWED;
    let confirmed = verdict != "BROKEN" || r["replayed"] == true;
    let good = match suite {
        "must_prove" => verdict == "PROVEN",
        "must_pass" => verdict == "TESTED",
        _ if rule.starts_with("empty:") => verdict == "VACUOUS",
        _ if rule.starts_with("ok:") => ["PROVEN", "TESTED"].contains(&verdict),
        // About failing: only pinned down when it is the point of the contract.
        _ if builtin && (has_rules || suite == "must_refuse") => ["PROVEN", "TESTED", "BROKEN", "UNKNOWN"].contains(&verdict),
        // It never ends for odd numbers. Nobody can see that from outside: it could also just be slow. So holdsup must not call it broken.
        "must_break" if builtin && r["id"].as_str().unwrap().to_lowercase().contains("countdown") => verdict == "UNKNOWN" && r["reason"].as_str().is_some_and(|w| w.contains("did not finish in time")),
        "must_break" => verdict == "BROKEN",
        "must_refuse" => verdict == "UNKNOWN",
        _ => unreachable!("unknown suite"),
    };
    !good || !confirmed || r.get("tool_bug").is_some()
}

/// The first program named in `needs`, a file in the language's folder, that isn't on `PATH` or where our scripts put it.
fn missing(lang: &Path) -> Option<String> {
    let needs = std::fs::read_to_string(lang.join("needs")).ok()?;
    let path = std::env::var_os("PATH").unwrap_or_default();
    let own = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../.tools/cbmc/usr/bin"));
    let found = |program: &str| std::env::split_paths(&path).chain([own.clone()]).any(|d| d.join(program).is_file() || d.join(format!("{program}.exe")).is_file());
    needs.split_whitespace().find(|p| !found(p)).map(str::to_owned)
}

#[test]
fn suites() {
    let root = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests"));
    let only = std::env::var("HOLDSUP_LANG").ok();
    // Otherwise a typing error would test nothing, and pass.
    assert!(only.as_ref().is_none_or(|o| !o.is_empty() && root.join(o).is_dir()), "HOLDSUP_LANG is {only:?}, but has to be one folder in tests/");
    let expected = std::env::var("HOLDSUP_EXPECT").unwrap_or_default();
    let (mut bad, mut seen) = (Vec::new(), 0);
    for lang in std::fs::read_dir(&root).unwrap().flatten().filter(|e| e.path().is_dir()) {
        if only.as_ref().is_some_and(|o| lang.file_name() != o.as_str()) {
            continue;
        }
        let name = lang.file_name().to_string_lossy().into_owned();
        // CBMC can be there, too, because JBMC comes with it.
        let linux = (!cfg!(target_os = "linux") && ["c", "cpp"].contains(&&*name)).then(|| "it needs Linux".to_owned());
        if let Some(why) = linux.or_else(|| missing(&lang.path()).map(|p| format!("`{p}` is not installed"))) {
            println!("skipped {name}: {why}");
            if expected.split_whitespace().any(|e| e == name) {
                bad.push(format!("{name} has to run here, but {why}"));
            }
            continue;
        }
        for suite in ["must_prove", "must_pass", "must_break", "must_refuse"] {
            let dir = lang.path().join(suite);
            if !dir.is_dir() {
                continue;
            }
            // One that fails doesn't hide what is wrong with the others.
            let j = match check(&dir) {
                Ok(j) => j,
                Err(e) => {
                    bad.push(e);
                    continue;
                }
            };
            let name = format!("{}/{suite}", lang.file_name().to_string_lossy());
            bad.extend(j["errors"].as_array().unwrap().iter().map(|e| format!("{name}: {e}")));
            let results = j["results"].as_array().unwrap();
            if results.is_empty() {
                bad.push(format!("{name} is empty"));
            }
            for r in results {
                seen += 1;
                let contract = |r: &Json| r["id"].as_str().unwrap().rsplit_once('/').unwrap().0.to_owned();
                let bad_rule = |o: &Json| {
                    let n = o["rule"].as_str().unwrap();
                    !n.starts_with("ok:") && !n.starts_with("empty:") && n != engine::check::NEVER_FAILS && n != engine::check::FAILS_AS_ALLOWED
                };
                let has_rules = results.iter().any(|o| contract(o) == contract(r) && bad_rule(o));
                if wrong(suite, r, has_rules) {
                    bad.push(format!("{name}: {} is {} {} {}", r["id"], r["verdict"], r["input"], r["reason"]));
                }
            }
        }
    }
    println!("{seen} rules checked");
    assert!(bad.is_empty(), "{} wrong:\n{}", bad.len(), bad.join("\n"));
}

/// Kani, which does the proofs for Rust, has no version for Windows. The real code still runs there.
#[test]
#[cfg_attr(not(windows), ignore = "only for Windows")]
fn rust_without_kani() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/rust");
    let verdicts = |suite: &str| -> Vec<String> { check(&dir.join(suite)).unwrap()["results"].as_array().unwrap().iter().map(|r| r["verdict"].as_str().unwrap().to_owned()).collect() };
    let (good, bad) = (verdicts("must_prove"), verdicts("must_break"));
    assert!(good.iter().any(|v| v == "TESTED") && good.iter().all(|v| v == "TESTED" || v == "UNKNOWN"), "{good:?}");
    assert!(bad.iter().any(|v| v == "BROKEN") && bad.iter().all(|v| v != "PROVEN"), "{bad:?}");
}
