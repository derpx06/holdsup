//! Finds and runs other programs, with a time and a memory limit.

use crate::decide::{Item, Kind, Status};
use serde_json::Value as Json;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

/// A folder that is deleted at the end.
pub struct WorkDir(pub PathBuf);

impl WorkDir {
    pub fn new() -> std::io::Result<Self> {
        static N: AtomicU32 = AtomicU32::new(0);
        loop {
            let n = N.fetch_add(1, Ordering::Relaxed);
            let d = std::env::temp_dir().join(format!("holdsup-{}-{n}", std::process::id()));
            // Never one that is there already: someone else could have made it, or a check that was killed. In containers, process ids repeat.
            match std::fs::create_dir(&d) {
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && n < 10_000 => {}
                made => return made.map(|()| WorkDir(d)),
            }
        }
    }
}
impl Drop for WorkDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub use sys::find as on_path;

/// CBMC or JBMC.
pub fn prover(name: &str, home: &Path) -> Result<PathBuf, String> {
    let var = format!("HOLDSUP_{}", name.to_uppercase());
    if let Some(p) = std::env::var_os(&var).map(PathBuf::from) {
        return if p.is_file() { Ok(p) } else { Err(format!("{var} says `{}`, but there is no such file", p.display())) };
    }
    let own = [home.join("bin"), home.join(".tools/cbmc/usr/bin")];
    own.iter().find_map(|d| sys::in_folder(d, name)).or_else(|| on_path(name)).ok_or_else(|| {
        format!(
            "`{name}` is not installed. It does the proofs for this language. Get version 6.11 or newer from \
             https://github.com/diffblue/cbmc/releases (it is free, and cbmc and jbmc come together), \
             then put it on your PATH or set {var} to where it is"
        )
    })
}

pub struct Output {
    pub code: Option<i32>,
    pub out: String,
    pub err: String,
}

pub enum Stopped {
    Late,
    CantStart(String),
}

/// Runs a program in `cwd`. `memory_mb` limits how much memory each of its processes may write to, 0 for no limit.
pub fn run(program: &Path, args: &[String], cwd: &Path, limit: Duration, memory_mb: u64) -> Result<Output, Stopped> {
    let o = sys::output(sys::clean(program, &["HOME", "JAVA_HOME"]).args(args).current_dir(cwd), memory_mb, Some(limit));
    let o = o.map_err(|e| Stopped::CantStart(format!("can't start `{}`: {e}", program.display())))?.ok_or(Stopped::Late)?;
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    Ok(Output { code: o.status.code(), out: text(&o.stdout), err: text(&o.stderr) })
}

/// Memory for a prover, 1 GB unless HOLDSUP_MEMORY_MB says otherwise. One that runs out gives no answer, and that is never a proof.
pub fn memory_mb() -> u64 {
    std::env::var("HOLDSUP_MEMORY_MB").ok().and_then(|m| m.parse().ok()).filter(|m| *m > 0).unwrap_or(1024)
}

/// Asks CBMC or JBMC, which share their output format. `kind` says what each property is about.
/// Whatever is not a clear answer is an `Err`, in words for the user.
pub fn prove(program: &Path, args: &[String], cwd: &Path, limit: Duration, kind: &dyn Fn(&str, &str) -> Kind) -> Result<Vec<Item>, String> {
    let name = program.file_name().unwrap_or_default().to_string_lossy().to_uppercase();
    let o = run(program, args, cwd, limit, memory_mb()).map_err(|e| match e {
        Stopped::Late => format!("{name} did not finish within {} seconds. Smaller ranges, shorter lists or a longer time limit can help", limit.as_secs()),
        Stopped::CantStart(e) => e,
    })?;
    let Ok(Json::Array(messages)) = serde_json::from_str::<Json>(&o.out) else {
        return Err(format!("{name} stopped without an answer, probably because it ran out of memory. Smaller ranges or shorter lists can help, or a higher HOLDSUP_MEMORY_MB"));
    };
    let mut items = Vec::new();
    let mut verdict = None;
    for m in &messages {
        let text = m["messageText"].as_str().unwrap_or("");
        match m["messageType"].as_str() {
            Some("ERROR") => return Err(format!("{name} can't check this: {}", text.trim())),
            Some("WARNING") if !HARMLESS.iter().any(|h| text.contains(h)) => return Err(format!("{name} is not sure about this code: {}", text.trim())),
            _ => {}
        }
        if let Some(v) = m["cProverStatus"].as_str() {
            verdict = Some(v == "success");
        }
        for r in m["result"].as_array().into_iter().flatten() {
            let (id, text) = (r["property"].as_str().unwrap_or(""), r["description"].as_str().unwrap_or(""));
            let at = &r["sourceLocation"];
            items.push(Item {
                kind: kind(id, text),
                status: match r["status"].as_str() {
                    Some("SUCCESS") => Status::Holds,
                    Some("FAILURE") => Status::Fails,
                    _ => Status::Unknown,
                },
                text: text.to_owned(),
                file: at["file"].as_str().unwrap_or("").to_owned(),
                line: at["line"].as_str().and_then(|l| l.parse().ok()).unwrap_or(0),
                trace: r["trace"].as_array().map(|t| inputs(t)).unwrap_or_default(),
            });
        }
    }
    // The three ways in which the prover says how it went have to agree.
    let all = items.iter().all(|i| i.status == Status::Holds);
    match (o.code, verdict) {
        (Some(0), Some(true)) if all && !items.is_empty() => Ok(items),
        (Some(10), Some(false)) if !all => Ok(items),
        _ => Err(format!("{name} stopped without a clear answer (exit code {})", o.code.map_or("none".into(), |c| c.to_string()))),
    }
}

/// JBMC's own models of these classes replace the ones that it warns about.
const HARMLESS: &[&str] = &["stub class symbol java::java.lang.Object already exists"];

/// The values that the harness announced, in order: a name, and the bits.
/// For Java the name is `#` and the number of the parameter, from the arguments of `Holdsup.input(number, value)`.
fn inputs(trace: &[Json]) -> Vec<(String, u64)> {
    let bits = |v: &Json| v["binary"].as_str().and_then(|b| u64::from_str_radix(b, 2).ok()).or_else(|| v["data"].as_bool().map(u64::from));
    let mut out = Vec::new();
    let mut number = None;
    for s in trace {
        if s["stepType"] == "input" {
            out.extend(s["inputID"].as_str().zip(bits(&s["values"][0])).map(|(n, b)| (n.to_owned(), b)));
        } else if s["assignmentType"] == "actual-parameter" && s["sourceLocation"]["function"].as_str().is_some_and(|f| f.contains("HoldsupHarness.")) {
            match s["lhs"].as_str() {
                Some("holdsupNumber") => number = bits(&s["value"]),
                Some("holdsupValue") => out.extend(number.take().zip(bits(&s["value"])).map(|(n, b)| (format!("#{n}"), b))),
                _ => {}
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_that_was_left_behind_is_not_in_the_way() {
        let first = WorkDir::new().unwrap();
        let (start, n) = first.0.to_str().unwrap().rsplit_once('-').unwrap();
        let n: u32 = n.parse().unwrap();
        let old: Vec<PathBuf> = (n + 1..n + 9).map(|n| format!("{start}-{n}").into()).filter(|d: &PathBuf| std::fs::create_dir(d).is_ok()).collect();
        let next = WorkDir::new().unwrap();
        assert!(next.0.is_dir() && !old.is_empty() && !old.contains(&next.0));
        old.iter().for_each(|d| std::fs::remove_dir(d).unwrap());
    }
}
