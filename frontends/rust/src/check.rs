//! Runs holdsup's engine from an ordinary test. See `protocol/LIBRARIES.md`.

use crate::Json;
use std::fmt::Write as _;
use std::process::Command;

/// What [`check`] lets pass although it isn't proven. A broken rule never passes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accept {
    /// It holds as long as no loop runs more often than `unwind` says.
    Bounded,
    /// No answer.
    Unknown,
}

/// The third part of a platform's name. The standard library doesn't say it.
const ENV: &str = if cfg!(target_env = "gnu") {
    "gnu"
} else if cfg!(target_env = "musl") {
    "musl"
} else if cfg!(target_env = "msvc") {
    "msvc"
} else {
    ""
};

/// Whether Windows starts this file itself. It gives `holdsup.cmd` to `cmd.exe`, also with dots or spaces at the end, and that reads the
/// arguments again: a folder called `x&calc&y` would start `calc`. Rust adds `.exe` to a name without an ending, and finds no scripts on `PATH`.
fn is_program(engine: &str) -> bool {
    let name = engine.rsplit(['/', '\\']).next().unwrap_or("").to_lowercase();
    name.ends_with(".exe") || !name.is_empty() && !name.contains('.')
}

/// Proves the contracts in every `*_proof.rs` under `path`, a file or a folder. Use it in a test:
///
/// ```no_run
/// // tests/contracts.rs
/// #[test]
/// fn contracts() {
///     holdsup::check("src", &[]);
/// }
/// ```
///
/// It needs holdsup's engine, on `PATH` or where the environment variable `HOLDSUP_BIN` says, and
/// [Kani](https://model-checking.github.io/kani/install-guide.html). Proofs take time, about 5 to 20 seconds for a function.
///
/// # Panics
///
/// If a rule is not proven, if there are no contracts or this package has more of them outside of the folder `path`, if the engine is
/// missing, if the tests don't run with `cargo test`, or if they are built for another platform or with settings that make other code. The
/// message has every rule that didn't pass.
#[track_caller]
pub fn check(path: &str, accept: &[Accept]) {
    let engine = std::env::var_os("HOLDSUP_BIN").unwrap_or_else(|| "holdsup".into());
    if cfg!(windows) && !is_program(&engine.to_string_lossy()) {
        panic!("HOLDSUP_BIN has to be holdsup.exe itself, not a script");
    }
    let mut c = Command::new(engine);
    c.args(["check", "--json", "--language", "rust"]);
    // A proof has to be about the code that these tests are built with: `cargo test --features fast` makes other code.
    let Some(package) = std::env::var_os("CARGO_MANIFEST_DIR") else {
        panic!("can't see how these tests were built, so a proof could be about other code. Run them with `cargo test`");
    };
    c.env("HOLDSUP_RUST_PACKAGE", package);
    c.env("HOLDSUP_RUST_TARGET", format!("{} {} {}", std::env::consts::ARCH, std::env::consts::OS, ENV));
    // holdsup asks Cargo how it built this program.
    if let Ok(program) = std::env::current_exe() {
        c.env("HOLDSUP_RUST_PROGRAM", program);
    }
    #[cfg(unix)]
    c.env("HOLDSUP_RUST_PARENT", std::os::unix::process::parent_id().to_string());
    // Then every contract in this package has to be in there.
    let path = if path.is_empty() || path.starts_with('-') { format!("./{path}") } else { path.into() };
    if std::path::Path::new(&path).is_dir() {
        c.env("HOLDSUP_RUST_FOLDER", "1");
    }
    for a in accept {
        c.args(["--accept", if *a == Accept::Bounded { "BOUNDED" } else { "UNKNOWN" }]);
    }
    c.arg(path);
    let out = c.output().unwrap_or_else(|e| panic!("holdsup's engine was not found. Get it with `pip install holdsup` or `npm install -g holdsup`, or set HOLDSUP_BIN to where it is.\n{e}"));
    let text = String::from_utf8_lossy(&out.stdout);
    let Some(report) = Json::read(&text) else { panic!("holdsup stopped without a result: {}", String::from_utf8_lossy(&out.stderr).trim()) };
    assert!(*report.get("schema") == Json::Number("1".into()), "this version of holdsup prints results that this crate can't read");
    let list = |name: &str| if let Json::List(l) = report.get(name) { l.clone() } else { vec![] };

    let mut wrong = String::new();
    for e in list("errors") {
        let line = if let Json::Number(n) = e.get("line") { n.as_str() } else { "0" };
        let _ = write!(wrong, "\n{}:{line}: {}\n", e.get("file").as_str(), e.get("message").as_str());
    }
    let results = list("results");
    if results.is_empty() {
        wrong += "\nholdsup found no contracts\n";
    }
    for r in &results {
        let (id, message) = (r.get("id").as_str(), r.get("message").as_str());
        if *r.get("ok") == Json::Bool(true) {
            println!("ok {id}\n{message}\n");
        } else {
            let _ = write!(wrong, "\n{id}\n{message}\n");
        }
    }
    assert!(wrong.is_empty(), "{wrong}");
}

#[cfg(test)]
mod tests {
    use super::is_program;

    #[test]
    fn starts_no_scripts() {
        for good in ["holdsup", "holdsup.exe", "C:\\npm.cmd\\holdsup", "C:/tools 1.2/Holdsup.EXE"] {
            assert!(is_program(good), "{good}");
        }
        for bad in ["holdsup.cmd", "C:\\npm\\holdsup.CMD", "holdsup.bat. .", "holdsup.cmd ", "x/holdsup.bat", "holdsup.exe.cmd", "holdsup.cmd::$DATA", "C:\\npm\\holdsup.cmd\\", ""] {
            assert!(!is_program(bad), "{bad}");
        }
    }
}
