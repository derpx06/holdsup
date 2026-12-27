//! Runs Kani and reads what it says.

use crate::cargo::{Package, clean, with};
use crate::decide::MOST_VALUES;
use crate::same::finds_out;
use crate::Contract;
use serde_json::Value as Json;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use vir::{Domain, mask};
use vir_interp::{Value, in_domain};

/// Its JSON output has no fixed form, so only this version will do.
pub const VERSION: &str = "0.68.0";

/// Inputs that get to the conditions in the code, how many conditions there are, and how many of them have no input.
pub type Places = Result<(Vec<Vec<Vec<u8>>>, usize, usize), String>;

/// Memory for each of Kani's programs, unless HOLDSUP_MEMORY_MB says otherwise. Its compiler needs most of this.
const MEMORY_MB: u64 = 2048;
const NO_MEMORY: &str = "Kani ran out of memory. Smaller ranges or shorter lists can help, or a higher HOLDSUP_MEMORY_MB";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Status {
    Holds,
    /// Nothing was found, but not everything was looked at.
    Unsure,
    Fails,
    Unknown,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// What must never happen: a panic, an overflow, undefined behaviour.
    Fault,
    Rule(String),
    /// `Holds` means that an allowed input gets to the rule.
    ReachesRule(String),
    /// The same for the call of the function.
    ReachesCall,
    /// Loops and recursion end within the limit.
    Unwind,
    /// Something that Kani can't follow, or gets wrong.
    Unsupported,
    /// The code calculates with floats, and maybe divides them.
    Floats { divides: bool },
    /// The code prints something.
    Prints,
    Ignore,
}

#[derive(Clone, Debug)]
pub struct Check {
    pub kind: Kind,
    pub status: Status,
    pub text: String,
    pub file: String,
    pub line: u32,
}

/// What Kani says about one proof, or why it says nothing.
pub type Answer = Result<Vec<Check>, String>;

#[derive(Clone, Copy, Default)]
pub struct How {
    /// Also say which inputs led to each problem, which takes longer.
    pub values: bool,
    /// Don't calculate with constants on the way to the proof. CBMC divides floats wrong there: `1.0 / 0.49999999999999994` is one bit
    /// off. Takes more memory.
    pub exact: bool,
}

/// Kani's own documentation lists only Linux and macOS.
pub const NOT_ON_WINDOWS: &str = "Kani, which does the proofs for Rust, does not run on Windows. In WSL (https://learn.microsoft.com/windows/wsl), the same contract can be proven";

pub struct Kani {
    program: PathBuf,
    /// Where its other programs are.
    bin: PathBuf,
    /// Where the rest of Kani is, if it isn't in the usual place.
    home: Option<PathBuf>,
    /// What Kani made of each proof, for CBMC.
    programs: RefCell<BTreeMap<String, String>>,
}

fn memory_mb() -> u64 {
    std::env::var("HOLDSUP_MEMORY_MB").ok().and_then(|m| m.parse().ok()).filter(|m| *m > 0).unwrap_or(MEMORY_MB)
}

impl Kani {
    pub fn find(holdsup: &Path) -> Result<Self, String> {
        if cfg!(windows) {
            return Err(NOT_ON_WINDOWS.into());
        }
        let install = format!("Install it with `cargo install --locked kani-verifier --version {VERSION}` and `cargo kani setup`");
        let own = holdsup.join(".tools/kani");
        let (program, home) = if let Some(p) = std::env::var_os("HOLDSUP_KANI") {
            (p.into(), None)
        } else if own.join("root/bin/cargo-kani").is_file() {
            (own.join("root/bin/cargo-kani"), Some(own.join("home")))
        } else {
            (sys::find("cargo-kani").ok_or_else(|| format!("Kani is not installed. It does the proofs for Rust, and is free. {install}, or set HOLDSUP_KANI to where `cargo-kani` is"))?, None)
        };
        // Kani would start a large download on its own.
        let usual = || std::env::var_os("KANI_HOME").map(PathBuf::from).or_else(|| Some(std::env::home_dir()?.join(".kani")));
        let bin = home.clone().or_else(usual).map(|h| h.join(format!("kani-{VERSION}/bin"))).filter(|b| b.is_dir());
        let bin = bin.ok_or_else(|| format!("Kani {VERSION} is not set up. {install}"))?;
        let k = Kani { program, bin, home, programs: RefCell::default() };
        let o = k.output(k.command().args(["kani", "--version"])).map_err(|e| format!("can't start `{}`: {e}", k.program.display()))?;
        // `Kani Rust Verifier 0.68.0 (cargo plugin)`
        let said = String::from_utf8_lossy(&o.stdout);
        let first = said.lines().next().unwrap_or("nothing that says its version");
        if !first.split_whitespace().any(|w| w == VERSION) {
            return Err(format!("holdsup needs Kani {VERSION}, and this is {first}. {install}"));
        }
        Ok(k)
    }

    fn command(&self) -> std::process::Command {
        let mut c = clean(&self.program);
        // Kani also links build scripts. The linker starts many threads, and without this each reserves a lot of memory.
        c.env("MALLOC_ARENA_MAX", "1").env_remove("RUSTUP_TOOLCHAIN");
        if let Some(h) = &self.home {
            c.env("KANI_HOME", h).env("RUSTUP_HOME", h.with_file_name("rustup"));
        }
        c
    }

    fn output(&self, c: &mut std::process::Command) -> std::io::Result<std::process::Output> {
        Ok(sys::output(c, memory_mb(), None)?.expect("no time limit"))
    }

    /// Runs the proofs with these names. All follow loops equally often and get the same time.
    pub fn prove(&self, p: &Package, proofs: &[String], unwind: u64, seconds: u64, how: How) -> (Vec<Answer>, Vec<Vec<Vec<u8>>>) {
        let json = p.target.join("kani.json");
        let _ = std::fs::remove_file(&json);
        let mut c = self.command();
        c.args(["kani", "--lib"]).args(p.features_with("holdsup"));
        c.args(["-Z", "unstable-options", "-Z", "stubbing", "--output-format", "regular", "--verbose", "--exact"]);
        c.arg("--target-dir").arg(&p.target).arg("--export-json").arg(&json);
        c.args(["--unwind", &unwind.to_string(), "--harness-timeout", &format!("{seconds}s")]);
        c.args(proofs.iter().flat_map(|h| ["--harness", h]));
        if how.values {
            c.args(["-Z", "concrete-playback", "--concrete-playback", "print"]);
        }
        if how.exact {
            // Everything after `--cbmc-args` is for CBMC.
            c.args(["--cbmc-args", "--no-simplify"]);
        }
        let mut all = with(c.get_program(), p.vars());
        p.prepare(&mut all, true);
        // What Kani itself needs comes last, and wins.
        all.args(c.get_args()).env_remove("RUSTUP_TOOLCHAIN").envs(c.get_envs().filter_map(|(k, v)| Some((k, v?))));
        let o = match self.output(all.current_dir(&p.dir).env("RUSTC_WRAPPER", p.wrapper())) {
            Ok(o) => o,
            Err(e) => return (vec![Err(format!("can't start Kani: {e}")); proofs.len()], vec![]),
        };
        let said = String::from_utf8_lossy(&o.stdout).into_owned() + "\n" + &String::from_utf8_lossy(&o.stderr);
        if std::env::var_os("HOLDSUP_DEBUG").is_some() {
            eprintln!("{said}");
        }
        let j: Option<Json> = std::fs::read(&json).ok().and_then(|b| serde_json::from_slice(&b).ok());
        // Its folder can have spaces in its name.
        let runs = said.replace(&p.target.display().to_string(), "");
        let answers = match (j, usual_options(&runs, unwind, proofs.len())) {
            (Some(_), Err(why)) => vec![Err(why); proofs.len()],
            (Some(j), Ok(())) => proofs.iter().map(|h| read(&j, h, seconds, &p.workspace).and_then(|c| self.look_inside(p, &j, h, c))).collect(),
            (None, _) => vec![Err(no_result(&said)); proofs.len()],
        };
        (answers, concrete_values(&said))
    }

    /// Asks for an input for each condition in the user's code that can be true or false, so that the real code can take that way too. A
    /// line that Kani misreads would otherwise only be noticed if one of the usual inputs gets there. Returns the values, how many
    /// conditions there are, and for how many of them there is no input. `is_input` says whether values are inside of the ranges.
    pub fn places(&self, p: &Package, proof: &str, unwind: u64, seconds: u64, is_input: &dyn Fn(&[Vec<u8>]) -> bool) -> Places {
        let program = self.programs.borrow().get(proof).cloned().ok_or("Kani did not keep its program")?;
        let ask = |more: &[&str]| -> Option<Json> {
            let mut c = clean(self.bin.join("cbmc"));
            c.arg(&program).args(["--no-standard-checks", "--no-malloc-may-fail", "--object-bits", "16", "--sat-solver", "cadical", "--json-ui"]);
            // Kani adds failing assertions to see what can be reached. Without the option, nothing after them counts as reachable.
            c.args(["--cover", "condition", "--cover-failed-assertions", "--unwind", &unwind.to_string()]).args(more);
            let o = sys::output(&mut c, memory_mb(), Some(std::time::Duration::from_secs(seconds))).ok()??;
            serde_json::from_slice(&o.stdout).ok()
        };
        let part = |j: &Json, name: &str| j.as_array().into_iter().flatten().find_map(|m| m[name].as_array().cloned());
        // Conditions in the standard library are for its authors, and there are thousands.
        let all = ask(&["--show-properties"]).as_ref().and_then(|j| part(j, "properties")).ok_or("CBMC could not list the conditions in this code")?;
        // The other two are about the memory of variables and Kani's own questions.
        let is_own = |g: &&Json| g["description"].as_str().is_some_and(|d| d.starts_with("condition") && !d.contains("__CPROVER_dead_object") && !d.contains("NONDET("));
        let mine = |g: &&Json| is_own(g) && g["sourceLocation"]["file"].as_str().is_some_and(|f| !f.is_empty() && !Path::new(f).is_absolute() && p.workspace.join(f).is_file());
        let mine: Vec<String> = all.iter().filter(mine).filter_map(|g| g["name"].as_str().map(str::to_owned)).collect();
        if mine.is_empty() {
            return Ok((vec![], 0, 0));
        }
        let only: Vec<&str> = mine.iter().flat_map(|m| ["--property", m]).chain(["--show-test-suite", "--trace"]).collect();
        // With `--slice-formula`, inputs that don't matter for a condition are missing. But without it, very large requests for memory stop CBMC.
        let sliced: Vec<&str> = only.iter().copied().chain(["--slice-formula"]).collect();
        let Some(answer) = ask(&only).and_then(|j| if gave_up(&j) { ask(&sliced).filter(|j| !gave_up(j)) } else { Some(j) }) else { return Ok((vec![], mine.len(), mine.len())) };
        let tests: Vec<(Json, Vec<Vec<u8>>)> = part(&answer, "tests").unwrap_or_default().iter().map(|t| (t["coveredGoals"].clone(), picked(t))).filter(|t| is_input(&t.1)).take(MOST_VALUES).collect();
        // The proof itself has conditions, and an allowed input gets there.
        if tests.is_empty() {
            return Err(format!("CBMC found no way through this function. If a loop in it runs more than {} times, a higher `unwind` in the contract helps", unwind - 1));
        }
        let run = |g: &Json| tests.iter().any(|(goals, _)| goals.as_array().is_some_and(|l| l.contains(g)));
        // The contract's own conditions include the ranges, which are also false for some values.
        let known = |g: &&Json| g["status"] == "failed" || (g["status"] == "satisfied" && (run(&g["goal"]) || g["sourceLocation"]["file"].as_str().is_some_and(|f| f.ends_with("_proof.rs"))));
        let known = part(&answer, "goals").unwrap_or_default().iter().filter(known).count();
        Ok((tests.into_iter().map(|t| t.1).collect(), mine.len(), mine.len().saturating_sub(known)))
    }

    /// Adds what only shows in the program that Kani made of the code.
    fn look_inside(&self, p: &Package, j: &Json, proof: &str, mut checks: Vec<Check>) -> Answer {
        let about = j["harness_metadata"].as_array().into_iter().flatten().find(|h| h["pretty_name"] == proof).unwrap_or(&Json::Null);
        let goto_file = about["goto_file"].as_str().unwrap_or("");
        let file = goto_file.replace(".symtab.out", ".out");
        let program = clean(self.bin.join("goto-instrument")).arg("--show-goto-functions").arg(&file).output().ok();
        self.programs.borrow_mut().insert(proof.to_owned(), file);
        let program = program.filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).into_owned());
        // The proof itself has to be in there, or this is not its program.
        let Some(program) = program.filter(|p| about["mangled_name"].as_str().is_some_and(|n| p.contains(n))) else { return Err("can't read what Kani made of this code".into()) };
        // `folder/shop-0123__name.symtab.out`, next to `libshop-0123.rmeta`.
        let made = Path::new(goto_file);
        let name = made.file_name().unwrap_or_default().to_string_lossy();
        let made = made.with_file_name(format!("lib{}.rmeta", name.split("__").next().unwrap_or("")));
        let crates = p.crates(&made)?;
        // `rustc.sh` asks for this file.
        let mir = std::fs::read_to_string(goto_file.replace(".symtab.out", ".symtab.kani.mir")).unwrap_or_default();
        if let Some(why) = crates.objection(&program, &mir) {
            return Err(why);
        }
        if let Some(name) = p.of_platform(&crates.exports)? {
            return Err(format!("the code has a function for the linker called `{name}`, and so has the platform. The real program can use the one and Kani the other"));
        }
        let found = |kind, text| Check { kind, status: Status::Unknown, text, file: String::new(), line: 0 };
        checks.extend(misread(&program, &crates.exports).or_else(|| finds_out(&program, &mir, crates.aligned)).or_else(|| p.other_letters(&program)).map(|m| found(Kind::Unsupported, m)));
        if program.contains("floatbv[") {
            checks.push(found(Kind::Floats { divides: program.contains(" / ") }, String::new()));
        }
        if crates.prints(&program) {
            checks.push(found(Kind::Prints, String::new()));
        }
        Ok(checks)
    }
}

/// What Kani 0.68.0 gets wrong without saying so, found by comparing it with real runs of 681 operations. `program` is what it made
/// of the code, with everything that the proof can get to. `own` are the names of functions in Rust that don't have the usual form.
fn misread(program: &str, own: &[String]) -> Option<String> {
    // The functions of C that are exact there. Others are not: its `sqrt(3.0)` is 1.7320508075688774 instead of 1.7320508075688772,
    // and `powi`, `sin` or `exp` are further off.
    const EXACT: &[&str] = &[
        "malloc", "calloc", "free", "memcpy", "memmove", "memset", "memcmp", "__errno_location", "trunc", "truncf", "floor",
        "floorf", "ceil", "ceilf", "round", "roundf", "roundeven", "roundevenf", "rint", "rintf", "nearbyint", "nearbyintf", "fabs", "fabsf",
        "copysign", "copysignf",
    ];
    if program.contains("floatbv_mod") || program.contains("floatbv_rem") {
        return Some("`%` for floats, which is also inside of `rem_euclid` and `div_euclid`: it calculates them wrong".into());
    }
    if program.contains("imum_number_nsz_f") {
        return Some("this way to get to `min` or `max` of floats: it doesn't look at both zeros".into());
    }
    // Compared for all characters, see tests/rust/library/same.rs. For newer versions of Rust, there is `other_letters` too.
    if program.contains("16escape_debug_ext") {
        return Some("showing text with `{:?}` or `escape_debug`: it escapes other characters than your Rust".into());
    }
    // The standard library stores them before `main`.
    if program.contains("4unix3imp4ARG") {
        return Some("the arguments of the program: it always sees none".into());
    }
    // `CALL result := name(...)`. Names from Rust start with `_R`, and calls through a pointer with `*` or `(`.
    let calls = program.lines().filter_map(|l| l.split_once("CALL ")).map(|(_, c)| c.split_once(" := ").map_or(c, |c| c.1));
    let mut names = calls.map(|c| c.split('(').next().unwrap_or("").trim()).filter(|n| n.starts_with(|c: char| c.is_alphabetic() || c == '_'));
    // Kani itself reports the ones that end with `_ffi_shim`, but only if the proof gets there.
    let known = |n: &str| ["_R", "__rust_", "__CPROVER_", "__KANI_"].iter().any(|p| n.starts_with(p)) || n.ends_with("_ffi_shim") || EXACT.contains(&n) || own.iter().any(|o| o == n);
    names.find(|n| !known(n)).map(|n| format!("the function `{}`: it only knows roughly what that does", n.trim_start_matches("__builtin_")))
}

/// Why Kani stopped before it proved anything.
fn no_result(said: &str) -> String {
    let lines = said.lines().skip_while(|l| !l.trim_start().starts_with("error"));
    let text: Vec<&str> = lines.take_while(|l| !l.trim().is_empty()).take(12).collect();
    if said.contains("Kani unexpectedly panicked") {
        "Kani crashed on something that this code uses. Threads, files, environment variables and `catch_unwind` do that".into()
    } else if text.is_empty() || said.contains("memory allocation of") {
        NO_MEMORY.into()
    } else {
        format!("Kani can't read this crate: {}", text.join("\n"))
    }
}

/// Whether CBMC, the program that does the proofs for Kani, ran with the usual options and no others. Another one could come from a
/// setting that holdsup doesn't know, and mean that something is no longer checked.
fn usual_options(said: &str, unwind: u64, proofs: usize) -> Result<(), String> {
    const USUAL: &[&str] = &[
        "--no-malloc-may-fail", "--no-undefined-shift-check", "--no-signed-overflow-check", "--nan-check", "--no-self-loops-to-assumptions",
        "--no-pointer-primitive-check", "--object-bits", "16", "--unwind", "--sat-solver", "cadical", "--slice-formula", "--trace", "--compact-trace",
        "--verbosity", "9", "--json-ui", "--no-simplify",
    ];
    let unwind = unwind.to_string();
    let runs = said.lines().filter_map(|l| l.strip_prefix("[Kani] Running: `cbmc "));
    let odd = |w: &&str| !USUAL.contains(w) && *w != unwind && !w.trim_matches(['"', '\'']).ends_with(".out");
    if let Some(o) = runs.clone().flat_map(|l| l.trim_end_matches('`').split_whitespace()).find(odd) {
        return Err(format!("Kani ran with `{o}`, which holdsup did not ask for, so its answers don't count"));
    }
    if runs.count() != proofs {
        return Err("Kani did not say how it did each proof, so its answers don't count".into());
    }
    Ok(())
}

fn read(j: &Json, proof: &str, seconds: u64, workspace: &Path) -> Answer {
    let of = |k: &str| j[k].as_array().into_iter().flatten().filter(|h| h["harness_id"] == proof).collect::<Vec<_>>();
    let all: Vec<&Json> = j["verification_results"]["results"].as_array().into_iter().flatten().filter(|h| h["harness_id"] == proof).collect();
    let [one] = all[..] else { return Err("Kani did not run this proof".into()) };
    let list = one["checks"].as_array().filter(|c| !c.is_empty());
    let Some(list) = list else {
        return Err(match of("error_details").first().and_then(|e| e["exit_status"].as_str()) {
            Some("timeout") => format!("Kani did not finish within {seconds} seconds. Smaller ranges, shorter lists or a larger `timeout` can help"),
            Some("out_of_memory") => NO_MEMORY.into(),
            _ => "Kani stopped without an answer, probably because it ran out of memory. Smaller ranges or shorter lists can help, or a higher HOLDSUP_MEMORY_MB".into(),
        });
    };
    if list.iter().any(|c| c["status"] == "Error") {
        return Err(NO_MEMORY.into());
    }
    let mut checks: Vec<Check> = list.iter().map(|c| check(c, proof)).collect();
    // Places in the standard library or in Kani itself help nobody.
    checks.iter_mut().filter(|c| Path::new(&c.file).is_absolute() || !workspace.join(&c.file).is_file()).for_each(|c| c.line = 0);
    // The two ways in which Kani says how it went have to agree.
    let failed = list.iter().any(|c| c["status"] == "Failure");
    if (one["status"] == "Failure") != failed || !["Success", "Failure"].iter().any(|s| one["status"] == *s) {
        return Err("Kani stopped without a clear answer".into());
    }
    Ok(checks)
}

fn check(c: &Json, proof: &str) -> Check {
    let (text, category) = (c["description"].as_str().unwrap_or(""), c["category"].as_str().unwrap_or(""));
    let cover = category == "cover";
    let rule = |p: &str| text.strip_prefix(p).map(str::to_owned);
    let kind = if cover {
        match rule("holdsup|reach|").filter(|_| c["function"] == proof) {
            Some(n) => Kind::ReachesRule(n),
            None if text == "holdsup|call" && c["function"] == proof => Kind::ReachesCall,
            None => Kind::Ignore,
        }
    } else if let Some(n) = rule("holdsup|rule|").filter(|_| c["function"] == proof) {
        // Only the proof itself has rules. The text alone could be from a `panic!` in the code.
        Kind::Rule(n)
    } else if category == "unwind" || category == "recursion" || text.contains("unwinding assertion") {
        Kind::Unwind
    } else if category == "unsupported_construct" || text.contains("is not currently supported by Kani") || text.contains("with missing definition is unreachable") {
        Kind::Unsupported
    } else if category == "NaN" {
        // A calculation that gives NaN is no error in Rust.
        Kind::Ignore
    } else {
        Kind::Fault
    };
    let status = match c["status"].as_str() {
        Some("Success") if !cover => Status::Holds,
        // There is no way to get there.
        Some("Unreachable") => if cover { Status::Fails } else { Status::Holds },
        Some("Satisfied") if cover => Status::Holds,
        Some("Unsatisfiable") if cover => Status::Fails,
        Some("Failure") => Status::Fails,
        Some("Undetermined") => Status::Unsure,
        _ => Status::Unknown,
    };
    let at = &c["location"];
    Check { kind, status, text: text.to_owned(), file: at["file"].as_str().unwrap_or("").to_owned(), line: at["line"].as_str().and_then(|l| l.parse().ok()).unwrap_or(0) }
}

/// The bytes of every value that one of CBMC's test cases picks, in the order in which the proof asks for them.
fn picked(test: &Json) -> Vec<Vec<u8>> {
    let steps = test["trace"].as_array().into_iter().flatten();
    // This is also where Kani itself reads them.
    let values = steps.filter(|s| s["stepType"] == "assignment" && s["lhs"].as_str().is_some_and(|l| l.starts_with("goto_symex$$return_value") && l.contains("4kani16any_raw_internal")));
    let bits = values.filter_map(|s| s["value"]["binary"].as_str());
    bits.map(|b| b.as_bytes().rchunks(8).map(|b| b.iter().fold(0, |n, b| n << 1 | u8::from(*b == b'1'))).collect()).collect()
}

/// Whether CBMC stopped before the end. When it runs out of memory, it still ends well, and says that no condition can be reached.
fn gave_up(answer: &Json) -> bool {
    let all = || answer.as_array().into_iter().flatten();
    all().any(|m| m["messageType"] == "ERROR") || !all().any(|m| m["goals"].is_array())
}

/// The bytes of every value that Kani picked, one list for each problem that it found.
fn concrete_values(said: &str) -> Vec<Vec<Vec<u8>>> {
    let mut out: Vec<Vec<Vec<u8>>> = vec![];
    let mut inside = false;
    for l in said.lines().map(str::trim) {
        if l.starts_with("let concrete_vals: Vec<Vec<u8>> = vec![") {
            out.push(vec![]);
            inside = true;
        } else if l == "];" {
            inside = false;
        } else if let Some(v) = l.strip_prefix("vec![").and_then(|l| l.strip_suffix("],")).filter(|_| inside) {
            let bytes = v.split(',').map(str::trim).filter(|b| !b.is_empty()).filter_map(|b| b.parse().ok()).collect();
            out.last_mut().expect("just pushed").push(bytes);
        }
    }
    out.dedup();
    out
}

/// Builds inputs from Kani's values, which come in the order in which `Domain::any` in frontends/rust asks for them.
pub fn decode(c: &Contract, values: &[Vec<u8>]) -> Option<Vec<Value>> {
    let mut left = values.iter();
    let vs = c.inputs.iter().map(|(_, d)| one(d, &mut left)).collect::<Option<Vec<_>>>()?;
    vs.iter().zip(&c.inputs).all(|(v, (_, d))| in_domain(d, v)).then_some(vs)
}

fn one<'a>(d: &Domain, left: &mut impl Iterator<Item = &'a Vec<u8>>) -> Option<Value> {
    let mut number = || -> Option<u128> {
        let b = left.next()?;
        let mut all = [0; 16];
        all.get_mut(..b.len())?.copy_from_slice(b);
        Some(u128::from_le_bytes(all))
    };
    Some(match d {
        Domain::BvRange { bits, .. } => Value::Bv(mask(number()? as u64, *bits)),
        // Only for 128 bits. Whether they have a sign shows in the range, except where it makes no difference.
        Domain::IntRange(lo, hi) => {
            let n = number()?;
            let unsigned = Value::Int(n.into());
            if in_domain(&Domain::IntRange(lo.clone(), hi.clone()), &unsigned) { unsigned } else { Value::Int((n as i128).into()) }
        }
        Domain::BoolAny => Value::Bool(number()? != 0),
        Domain::F64Any | Domain::F64Range(..) => Value::F64(f64::from_bits(number()? as u64)),
        Domain::Option(d, _) => Value::Option(if number()? != 0 { Some(Box::new(one(d, left)?)) } else { None }),
        Domain::Record(fs) => Value::Record(fs.iter().map(|f| one(&f.1, left)).collect::<Option<_>>()?),
        Domain::Array { elem, min, max, .. } => {
            let size = if min == max { *min } else { number()? as usize };
            // Kani always fills the whole list, and then cuts it.
            let mut all = (0..*max).map(|_| one(elem, left)).collect::<Option<Vec<_>>>()?;
            all.truncate(size);
            Value::Array(all)
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notices_options_that_it_did_not_ask_for() {
        let run = |o: &str| format!("x\n[Kani] Running: `goto-cc --a`\n[Kani] Running: `cbmc --nan-check --object-bits 16 --unwind 5{o} --sat-solver cadical /a/b.out --verbosity 9 --json-ui`\n");
        assert_eq!(usual_options(&run(""), 5, 1), Ok(()));
        assert!(usual_options(&run(" --no-unwinding-assertions"), 5, 1).unwrap_err().contains("--no-unwinding-assertions"));
        assert!(usual_options(&run(""), 6, 1).is_err());
        assert!(usual_options(&run(""), 5, 2).is_err());
    }

    #[test]
    fn notices_that_cbmc_gave_up() {
        let goals = serde_json::json!({"goals": [{"goal": "f.coverage.1", "status": "failed"}]});
        assert!(!gave_up(&serde_json::json!([{"messageType": "STATUS-MESSAGE", "messageText": "x"}, goals])));
        assert!(gave_up(&serde_json::json!([{"messageType": "ERROR", "messageText": "Solver ran out of memory during propositional reduction."}, goals])));
        assert!(gave_up(&serde_json::json!([{"messageType": "STATUS-MESSAGE", "messageText": "x"}])) && gave_up(&Json::Null));
    }

    #[test]
    fn believes_only_the_proof_about_rules() {
        let one = |function: &str| check(&serde_json::json!({"function": function, "description": "holdsup|rule|a", "category": "assertion", "status": "Failure"}), "it_proof::f::proof").kind;
        assert_eq!((one("it_proof::f::proof"), one("f")), (Kind::Rule("a".into()), Kind::Fault));
    }

    #[test]
    fn reads_values_of_test_cases() {
        let step = |lhs: &str| serde_json::json!({"stepType": "assignment", "lhs": lhs, "value": {"binary": "000000010000001011111111"}});
        let test = serde_json::json!({"trace": [step("goto_symex$$return_value$$_RINvCs7f_4kani16any_raw_internaltEB2_"), step("goto_symex$$return_value$$_RINvCs7f_4kani3anytECs4_1f")]});
        assert_eq!(picked(&test), [vec![255, 2, 1]]);
    }

    #[test]
    fn reads_concrete_values() {
        let said = "fn a() {\n    let concrete_vals: Vec<Vec<u8>> = vec![\n        // -2\n        vec![254, 255, 255, 255],\n        // 1\n        vec![1],\n    ];\n";
        assert_eq!(concrete_values(said), [[vec![254, 255, 255, 255], vec![1]]]);
    }
}
