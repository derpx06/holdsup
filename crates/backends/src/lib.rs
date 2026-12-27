//! Languages whose proofs come from an existing verifier: C and C++ through CBMC, Java through JBMC.
//!
//! The verifier gets the real code. holdsup decides what its answer is worth: `PROVEN` needs a complete run without any
//! part that the verifier skips or models loosely, and `BROKEN` needs the real program to fail on the same input.

mod allowed;
mod c;
mod classes;
mod cpp;
mod decide;
mod effects;
mod java;
mod look;
pub mod made;
mod order;
mod own;
mod places;
mod text;
mod tool;

pub use c::second_run;
pub use tool::WorkDir;
pub use decide::{only_checked_outside, rule};
use engine::Report;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub struct Problem {
    pub file: String,
    pub line: u64,
    pub message: String,
}

pub struct Settings<'a> {
    pub root: &'a Path,
    /// Where holdsup's own files are.
    pub home: &'a Path,
    /// How many inputs to run on the real code before asking the verifier.
    pub inputs: usize,
    /// Overrides every contract's own time limit.
    pub timeout: Option<Duration>,
    /// Gets every contract, the name that the program knows it by, and the program, instead of a proof.
    pub visit: Option<&'a Visit<'a>>,
}

pub type Visit<'a> = dyn Fn(&vir::Contract, &str, &mut dyn engine::runner::Program) + Sync + 'a;

/// Checks the proof files of one language, named by its folder under `frontends/`. `None` if it is not one of ours.
pub fn check(language: &str, files: &[PathBuf], s: &Settings) -> Option<(Vec<Report>, Vec<Problem>)> {
    let one: fn(&Path, &Settings, &Path) -> Result<Vec<Report>, Problem> = match language {
        // ponytail: `runner.c` needs `fork`, and it is linked with `--wrap`, which Apple's linker doesn't have. Rename `malloc` in
        // `run.h` instead for macOS, and then run the suites there before anyone trusts it.
        "c" if !cfg!(target_os = "linux") => |f, s, _| {
            let instead = if cfg!(windows) { "WSL (https://learn.microsoft.com/windows/wsl)" } else { "a Linux container" };
            Err(Problem::at(f, s, format!("holdsup can only check C and C++ on Linux so far, because it needs that system's linker and sanitizers to run the code. {instead} works, too")))
        },
        "c" => c::check_file,
        "java" => java::check_file,
        _ => return None,
    };
    let (mut reports, mut problems) = (vec![], vec![]);
    for f in files {
        let done = tool::WorkDir::new().map_err(|e| Problem::at(f, s, format!("can't make a temporary folder: {e}"))).and_then(|w| one(f, s, &w.0));
        match done {
            Ok(r) => reports.extend(r),
            Err(p) => problems.push(p),
        }
    }
    Some((reports, problems))
}

/// What each contract of a proof file is made of, for a language that has a function for that.
pub fn made_of(language: &str, file: &Path, s: &Settings) -> Result<made::Made, String> {
    let work = WorkDir::new().map_err(|e| format!("can't make a temporary folder: {e}"))?;
    match language {
        "c" => c::made(file, s, &work.0),
        _ => Err("this version can't read them".into()),
    }
}

impl Problem {
    fn at(file: &Path, s: &Settings, message: String) -> Self {
        Problem { file: relative(file, s.root), line: 1, message }
    }
}

fn relative(file: &Path, root: &Path) -> String {
    sys::slashed(file.strip_prefix(root).unwrap_or(file))
}
