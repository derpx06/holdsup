//! Runs the suites under `tests/`. `tests/README.md` says what each folder promises.
//!
//! `HOLDSUP_LANG` limits it to one language. `HOLDSUP_EXPECT` names the ones that must not be skipped.

use serde_json::Value as Json;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

fn check(dir: &Path, more: &[&str]) -> Result<Json, String> {
    let out = Command::new(env!("CARGO_BIN_EXE_holdsup")).args(["check", "--json"]).args(more).current_dir(dir).output().unwrap();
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

/// All that is wrong with these results, and whether a slow machine can be the reason.
fn faults<'a>(suite: &str, results: &'a [Json]) -> Vec<(&'a Json, bool)> {
    let contract = |r: &'a Json| r["id"].as_str().unwrap().rsplit_once('/').unwrap().0;
    let bad_rule = |o: &Json| {
        let n = o["rule"].as_str().unwrap();
        !n.starts_with("ok:") && !n.starts_with("empty:") && n != engine::check::NEVER_FAILS && n != engine::check::FAILS_AS_ALLOWED
    };
    let has_rules = |r: &'a Json| results.iter().any(|o| contract(o) == contract(r) && bad_rule(o));
    results.iter().filter(|r| wrong(suite, r, has_rules(r))).map(|r| (r, late(suite, r, has_rules(r)))).collect()
}

/// `BOUNDED` counts only where `PROVEN` is right: then there was no time to find out that no loop runs that often. Where a rule is
/// wrong, it can be a mistake of holdsup, as any other verdict.
fn late(suite: &str, r: &Json, has_rules: bool) -> bool {
    let mut proven = r.clone();
    proven["verdict"] = "PROVEN".into();
    r.get("tool_bug").is_none()
        && match r["verdict"].as_str().unwrap() {
            "BOUNDED" => !wrong(suite, &proven, has_rules),
            "UNKNOWN" => r["reason"].as_str().is_some_and(|w| w.contains("time limit")),
            _ => false,
        }
}

fn shown(name: &str, r: &Json) -> String {
    format!("{name}: {} is {} {} {}", r["id"], r["verdict"], r["input"], r["reason"])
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
            let j = match check(&dir, &[]) {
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
            seen += results.len();
            let (slow, rest): (Vec<_>, Vec<_>) = faults(suite, results).into_iter().partition(|f| f.1);
            bad.extend(rest.iter().map(|(r, _)| shown(&name, r)));
            // Each file once more, alone and with more time. Then everything in it has to be right.
            let files: BTreeSet<&str> = slow.iter().map(|(r, _)| r["id"].as_str().unwrap().split_once('#').unwrap().0).collect();
            for file in files {
                let mine: Vec<&Json> = slow.iter().map(|f| f.0).filter(|r| r["id"].as_str().unwrap().split_once('#').unwrap().0 == file).collect();
                println!("once more with a time limit of 60 seconds, because time ran out:");
                mine.iter().for_each(|r| println!("  {}", shown(&name, r)));
                let j = match check(&dir, &["--timeout", "60", file]) {
                    Ok(j) => j,
                    Err(e) => {
                        bad.push(e);
                        continue;
                    }
                };
                let results = j["results"].as_array().unwrap();
                bad.extend(j["errors"].as_array().unwrap().iter().map(|e| format!("{name}: {e}")));
                bad.extend(mine.iter().filter(|r| !results.iter().any(|o| o["id"] == r["id"])).map(|r| format!("{name}: {} is gone", r["id"])));
                bad.extend(faults(suite, results).iter().map(|(r, _)| format!("{}, also with more time", shown(&name, r))));
            }
        }
    }
    println!("{seen} rules checked");
    assert!(bad.is_empty(), "{} wrong:\n{}", bad.len(), bad.join("\n"));
}

/// A second try is only for what a slow machine can cause.
#[test]
fn only_time_gets_a_second_try() {
    let late = |suite: &str, rule: &str, verdict: &str, reason: &str| late(suite, &serde_json::json!({"id": "a#f/r", "rule": rule, "verdict": verdict, "reason": reason}), true);
    assert!(late("must_prove", "r", "UNKNOWN", "the solver could not decide this (time limit)"));
    assert!(late("must_prove", "r", "BOUNDED", "") && late("must_break", "ok: r", "BOUNDED", "") && late("must_break", engine::check::NEVER_FAILS, "BOUNDED", ""));
    assert!(!late("must_break", "r", "BOUNDED", "") && !late("must_refuse", "r", "BOUNDED", ""));
    assert!(!late("must_prove", "r", "UNKNOWN", "holdsup does not know this"));
    for verdict in ["PROVEN", "BROKEN", "TESTED", "VACUOUS", "ERROR"] {
        assert!(!late("must_break", "r", verdict, "time limit"));
    }
}

/// Kani, which does the proofs for Rust, has no version for Windows. The real code still runs there.
#[test]
#[cfg_attr(not(windows), ignore = "only for Windows")]
fn rust_without_kani() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/rust");
    let verdicts = |suite: &str| -> Vec<String> { check(&dir.join(suite), &[]).unwrap()["results"].as_array().unwrap().iter().map(|r| r["verdict"].as_str().unwrap().to_owned()).collect() };
    let (good, bad) = (verdicts("must_prove"), verdicts("must_break"));
    assert!(good.iter().any(|v| v == "TESTED") && good.iter().all(|v| v == "TESTED" || v == "UNKNOWN"), "{good:?}");
    assert!(bad.iter().any(|v| v == "BROKEN") && bad.iter().all(|v| v != "PROVEN"), "{bad:?}");
}
