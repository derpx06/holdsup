//! How Cargo built the test that asked for this check, with `holdsup::check`.
//!
//! `cargo test` has many ways to change what the code means: features of any package, profiles, variables, `--config`. So holdsup gives
//! the same command to Cargo once more, with a compiler that refuses to do anything. If Cargo then says that everything is up to date and
//! names the program that is running, the command was the right one, and Cargo's list says how each package was built.

use serde_json::Value as Json;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Command;

pub type Vars = Vec<(OsString, OsString)>;

pub struct Tested {
    pub packages: Vec<Built>,
    /// What Cargo itself saw of the environment.
    pub vars: Vars,
    /// The test is part of the library, which is built with `cfg(test)` for it.
    pub unit: bool,
}

/// One library that the tests use. A package can be there more than once, with other settings.
#[derive(Clone, PartialEq)]
pub struct Built {
    /// The folder of its `Cargo.toml`.
    pub home: PathBuf,
    pub is_macro: bool,
    pub features: Vec<String>,
    /// The compiler's options that can change what the code means, as far as Cargo's list has them.
    pub settings: Vec<String>,
    /// `RUSTFLAGS` and the like.
    pub flags: Vec<String>,
    /// Variables that only the compiler got: from the build script, and from `[env]` in `.cargo/config.toml`.
    pub vars: Vec<(String, String)>,
    /// Where the compiler was started, and its name for the first file.
    pub dir: PathBuf,
    pub source: String,
    /// The compiler's own list of what it read.
    pub notes: PathBuf,
    /// The library.
    pub made: PathBuf,
}

impl Built {
    /// A file that is no longer what it was when this was built. Cargo only goes by the date of a file, and `mv`, `cp -p` or `rsync -a` can
    /// put one there with an old date. Then the tests go on with the old code.
    /// `seen` is the start of a path for a list of files that were fine before.
    #[cfg(unix)]
    pub fn changed(&self, seen: &Path) -> Option<PathBuf> {
        use std::os::unix::fs::MetadataExt;
        let library = std::fs::read(&self.made).unwrap_or_default();
        let built = self.notes.metadata().map_or((0, 0), |m| (m.mtime(), m.mtime_nsec()));
        // Nobody can set this date.
        let is_older = |f: &Path| f.metadata().is_ok_and(|m| (m.ctime(), m.ctime_nsec()) <= built);
        let text = std::fs::read_to_string(&self.notes).unwrap_or_default();
        let mut list = seen.as_os_str().to_owned();
        list.push(hex(&md5(&library)));
        let (before, mut new) = (std::fs::read_to_string(&list).unwrap_or_default(), String::new());
        let changed = text.lines().filter_map(listed).map(|f| self.dir.join(f)).find(|f| {
            // The library has a hash of each file with code that it was made from. It has none of files that are empty or not Rust, and only
            // the date of these and of the folders on the way there can tell. Other rights or a new file next to it change that too, so
            // it is enough if this was fine once.
            let Ok(hash) = std::fs::read(f).map(|t| md5(&t)) else { return true };
            let line = format!("{} {}", hex(&hash), f.display());
            if library.windows(16).any(|w| w == hash) || before.lines().any(|l| l == line) {
                return false;
            }
            let is_same = is_older(f) && f.ancestors().skip(1).take_while(|d| d.starts_with(&self.home) && *d != self.home).all(is_older);
            if is_same {
                new += &(line + "\n");
            }
            !is_same
        });
        if !new.is_empty() {
            let _ = std::fs::write(list, before + &new);
        }
        changed
    }

    #[cfg(not(unix))]
    pub fn changed(&self, _: &Path) -> Option<PathBuf> {
        None
    }
}

/// `src/a file.rs` in the line `src/a\ file.rs:`, which the compiler writes for each file that it read.
fn listed(l: &str) -> Option<String> {
    l.strip_suffix(':').map(|f| f.replace("\\ ", " "))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// What the compiler calls a file by, as in RFC 1321. It isn't a protection from anybody here.
fn md5(text: &[u8]) -> [u8; 16] {
    const TURNS: [[u32; 4]; 4] = [[7, 12, 17, 22], [5, 9, 14, 20], [4, 11, 16, 23], [6, 10, 15, 21]];
    let mut all = text.to_vec();
    all.push(0x80);
    all.resize((all.len() + 8).next_multiple_of(64) - 8, 0);
    all.extend((text.len() as u64).wrapping_mul(8).to_le_bytes());
    let mut sum = [0x6745_2301_u32, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476];
    for part in all.chunks_exact(64) {
        let [mut a, mut b, mut c, mut d] = sum;
        for i in 0..64 {
            let (f, at) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), 7 * i % 16),
            };
            let word = u32::from_le_bytes([0, 1, 2, 3].map(|n| part[4 * at + n]));
            let constant = (((i + 1) as f64).sin().abs() * 4_294_967_296.0) as u32;
            let turned = a.wrapping_add(f).wrapping_add(constant).wrapping_add(word).rotate_left(TURNS[i / 16][i % 4]);
            (a, d, c, b) = (d, c, b, b.wrapping_add(turned));
        }
        for (s, n) in sum.iter_mut().zip([a, b, c, d]) {
            *s = s.wrapping_add(n);
        }
    }
    let mut out = [0; 16];
    out.chunks_exact_mut(4).zip(sum).for_each(|(o, s)| o.copy_from_slice(&s.to_le_bytes()));
    out
}

const UNSEEN: &str = "can't see how these tests were built, so a proof could be about other code. Run them with `cargo test`, or use `holdsup check`, which works without them";

/// `None` if no test asked, and on Windows.
pub fn find(target: &Path) -> Result<Option<Tested>, String> {
    let var = |n: &str| std::env::var_os(n);
    let Some(package) = var("HOLDSUP_RUST_PACKAGE") else { return Ok(None) };
    // Kani doesn't run there, so nothing is proven that could be about other code.
    if cfg!(windows) {
        return Ok(None);
    }
    let program = var("HOLDSUP_RUST_PROGRAM").map(PathBuf::from).ok_or(UNSEEN)?;
    let refuses = target.join("refuses.sh");
    let text = include_str!("refuses.sh");
    // Another check could be starting it right now. No system starts a file while somebody writes to it.
    let write = || {
        let own = target.join(format!("refuses-{}", std::process::id()));
        std::fs::write(&own, text).and_then(|_| can_run(&own)).and_then(|_| std::fs::rename(&own, &refuses))
    };
    let is_there = std::fs::read_to_string(&refuses).is_ok_and(|t| t == text);
    (if is_there { Ok(()) } else { write() }).map_err(|e| format!("can't write to {}: {e}", target.display()))?;
    let own: Vars = std::env::vars_os().collect();
    let cargo = var("CARGO").unwrap_or_else(|| "cargo".into());
    for (dir, vars, args) in ways(Path::new(&package), &program, &own) {
        let mut c = Command::new(&cargo);
        c.current_dir(dir).env_clear().envs(vars.iter().map(|(k, v)| (k, v))).envs([("RUSTC_WRAPPER", refuses.as_os_str()), ("CARGO_CACHE_RUSTC_INFO", OsStr::new("0"))]);
        let Ok(o) = c.args(args).args(["--no-run", "--message-format", "json"]).output() else { continue };
        let list: Vec<Json> = String::from_utf8_lossy(&o.stdout).lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
        let mut made = list.iter().filter(|m| m["reason"] == "compiler-artifact");
        let real = |p: &Path| p.canonicalize().ok();
        let is_it = |m: &Json| m["executable"].as_str().is_some_and(|e| real(Path::new(e)).is_some_and(|e| Some(e) == real(&program)));
        if o.status.success() && made.clone().any(is_it) && made.all(|m| m["fresh"] == true) {
            let packages = packages(&list, &from_config(&own, &vars)).ok_or(UNSEEN)?;
            let unit = list.iter().filter(|m| is_it(m)).any(|m| m["target"]["kind"].as_array().is_some_and(|k| k.iter().any(|k| k != "test")));
            return Ok(Some(Tested { packages, vars, unit }));
        }
    }
    Err(UNSEEN.into())
}

pub fn can_run(file: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    std::fs::set_permissions(file, std::os::unix::fs::PermissionsExt::from_mode(0o755))?;
    let _ = file;
    Ok(())
}

/// Commands that may have built `program`, each with its folder and its variables.
fn ways(package: &Path, program: &Path, own: &Vars) -> Vec<(PathBuf, Vars, Vec<OsString>)> {
    // On Linux, the command itself can be read.
    #[cfg(target_os = "linux")]
    if let Some(w) = std::env::var("HOLDSUP_RUST_PARENT").ok().and_then(|p| command_of(&Path::new("/proc").join(p))) {
        return vec![w];
    }
    // Elsewhere, or if something else than Cargo started the program, the usual commands. A wrong one does no harm, see `find`.
    let guess = || -> Option<Vec<OsString>> {
        // `target/debug/deps/contracts-0123456789abcdef`, or `target/x86_64-unknown-linux-gnu/debug/deps/...`
        let made = program.parent()?.parent()?;
        let mut target = made.parent()?;
        let mut args: Vec<OsString> = vec!["test".into()];
        if !target.join("CACHEDIR.TAG").is_file() {
            args.extend(["--target".into(), target.file_name()?.into()]);
            target = target.parent()?;
        }
        args.extend(["--target-dir".into(), target.into()]);
        match made.file_name()?.to_str()? {
            "debug" => {}
            "release" => args.push("--release".into()),
            other => args.extend(["--profile".into(), other.into()]),
        }
        let (name, _) = program.file_stem()?.to_str()?.rsplit_once('-')?;
        // The name of a test can have a `-` where its program has a `_`.
        if package.join("tests").is_dir() && std::fs::read_dir(package.join("tests")).ok()?.flatten().any(|f| f.path().file_stem().is_some_and(|s| s.to_string_lossy().replace('-', "_") == name)) {
            args.extend(["--test".into(), name.replace('_', "?").into()]);
        } else {
            args.push("--lib".into());
        }
        Some(args)
    };
    let Some(args) = guess() else { return vec![] };
    let vars: Vars = own.iter().filter(|(k, _)| !k.to_str().is_some_and(is_from_cargo)).cloned().collect();
    let mut features = args.clone();
    if let Some(f) = note(program).and_then(|n| serde_json::from_str::<Vec<String>>(n["features"].as_str()?).ok()) {
        features.extend(["--no-default-features".into(), "--features".into(), f.join(",").into()]);
    }
    let everything = args.iter().cloned().chain(["--workspace".into()]).collect();
    [args, features, everything].into_iter().map(|a| (package.to_owned(), vars.clone(), a)).collect()
}

/// The folder, the variables and the arguments of a running Cargo.
#[cfg(target_os = "linux")]
fn command_of(process: &Path) -> Option<(PathBuf, Vars, Vec<OsString>)> {
    use std::os::unix::ffi::OsStringExt;
    if std::fs::read_link(process.join("exe")).ok()?.file_name()? != "cargo" {
        return None;
    }
    let list = |f: &str| Some(std::fs::read(process.join(f)).ok()?.split(|b| *b == 0).map(|w| OsString::from_vec(w.to_vec())).collect::<Vec<_>>());
    let vars = list("environ")?.into_iter().filter_map(|v| {
        let v = v.into_vec();
        let at = v.iter().position(|b| *b == b'=')?;
        Some((OsString::from_vec(v[..at].to_vec()), OsString::from_vec(v[at + 1..].to_vec())))
    });
    let mut args = vec![];
    let mut words = list("cmdline")?.into_iter().skip(1).take_while(|w| w != "--").filter(|w| !w.is_empty());
    while let Some(w) = words.next() {
        if w == "--message-format" {
            words.next();
        } else if !w.to_string_lossy().starts_with("--message-format=") {
            args.push(w);
        }
    }
    Some((std::fs::read_link(process.join("cwd")).ok()?, vars.collect(), args))
}

/// Whether Cargo gives this variable to the programs that it starts.
fn is_from_cargo(name: &str) -> bool {
    ["CARGO_PKG_", "CARGO_MANIFEST_", "CARGO_BIN_", "CARGO_CRATE_", "HOLDSUP_RUST_"].iter().any(|p| name.starts_with(p))
        || ["CARGO", "OUT_DIR", "CARGO_TARGET_TMPDIR", "CARGO_PRIMARY_PACKAGE", "RUST_RECURSION_COUNT", "LD_LIBRARY_PATH", "DYLD_LIBRARY_PATH", "DYLD_FALLBACK_LIBRARY_PATH", "PWD", "OLDPWD"].contains(&name)
}

/// The variables that this program has and Cargo didn't.
fn from_config(own: &Vars, cargo: &Vars) -> Vec<(String, String)> {
    let new = own.iter().filter(|v| !cargo.contains(v)).filter_map(|(k, v)| Some((k.to_str()?.to_owned(), v.to_str()?.to_owned())));
    new.filter(|(k, _)| !is_from_cargo(k)).collect()
}

/// Cargo's own note about something that it built: `debug/.fingerprint/shop-0123456789abcdef/lib-shop.json` for `debug/deps/libshop-0123456789abcdef.rlib`.
fn note(made: &Path) -> Option<Json> {
    let (_, hash) = made.file_stem()?.to_str()?.rsplit_once('-')?;
    let notes = std::fs::read_dir(made.parent()?.with_file_name(".fingerprint")).ok()?;
    let mine = notes.flatten().find(|d| d.file_name().to_string_lossy().ends_with(&format!("-{hash}")))?;
    let note = std::fs::read_dir(mine.path()).ok()?.flatten().map(|f| f.path()).find(|f| f.extension().is_some_and(|e| e == "json"))?;
    serde_json::from_slice(&std::fs::read(note).ok()?).ok()
}

fn packages(list: &[Json], config: &[(String, String)]) -> Option<Vec<Built>> {
    let texts = |j: &Json| j.as_array().map(|l| l.iter().filter_map(Json::as_str).map(str::to_owned).collect::<Vec<_>>());
    let mut out: Vec<Built> = vec![];
    for m in list.iter().filter(|m| m["reason"] == "compiler-artifact") {
        let kinds = texts(&m["target"]["kind"])?;
        let is_macro = kinds.iter().any(|k| k == "proc-macro");
        if !is_macro && !kinds.iter().any(|k| k.ends_with("lib")) {
            continue;
        }
        let made = texts(&m["filenames"])?.into_iter().map(PathBuf::from).find(|f| f.parent().is_some_and(|d| d.ends_with("deps")))?;
        let note = note(&made)?;
        let source = Path::new(m["target"]["src_path"].as_str()?);
        // `deps/shop-0123456789abcdef.d`, where the compiler names files as Cargo named the first one.
        let name = made.file_stem()?.to_str()?;
        let notes = [name, name.strip_prefix("lib").unwrap_or(name)].iter().map(|n| made.with_file_name(format!("{n}.d"))).find(|f| f.is_file())?;
        let text = std::fs::read_to_string(&notes).ok()?;
        let first = text.lines().filter_map(listed).find(|f| source.ends_with(f))?;
        let dir = if Path::new(&first).is_absolute() { source.parent()?.to_owned() } else { source.ancestors().nth(Path::new(&first).components().count())?.to_owned() };
        let on = |k: &str| if m["profile"][k] == true { "on" } else { "off" };
        let features = texts(&m["features"])?;
        let basic = [format!("--edition={}", m["target"]["edition"].as_str()?), format!("-Cdebug-assertions={}", on("debug_assertions"))];
        // A package can also have several runs of its build script. Then each counts for each.
        let mut scripts: Vec<&Json> = list.iter().filter(|s| s["reason"] == "build-script-executed" && s["package_id"] == m["package_id"]).collect();
        if scripts.is_empty() {
            scripts.push(&Json::Null);
        }
        for s in scripts {
            let cfgs = features.iter().map(|f| format!("feature={f:?}")).chain(texts(&s["cfgs"]).unwrap_or_default());
            let pairs = s["env"].as_array().into_iter().flatten().filter_map(|p| Some((p[0].as_str()?.to_owned(), p[1].as_str()?.to_owned())));
            let b = Built {
                home: Path::new(m["manifest_path"].as_str()?).parent()?.to_owned(),
                is_macro,
                features: features.clone(),
                settings: basic.iter().cloned().chain(cfgs.flat_map(|c| ["--cfg".into(), c])).collect(),
                flags: texts(&note["rustflags"])?,
                vars: config.iter().cloned().chain(pairs).chain(s["out_dir"].as_str().map(|d| ("OUT_DIR".into(), d.into()))).collect(),
                dir: dir.clone(),
                source: first.clone(),
                notes: notes.clone(),
                made: made.clone(),
            };
            if !out.contains(&b) {
                out.push(b);
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_hashes() {
        let of = |t: &str| hex(&md5(t.as_bytes()));
        assert_eq!((&*of(""), &*of("message digest")), ("d41d8cd98f00b204e9800998ecf8427e", "f96b697d7cb7938d525a2f31aaf161d0"));
        assert_eq!(of(&"1234567890".repeat(8)), "57edf4a22be3c955ac49da2e2107b67a");
    }

    #[test]
    fn knows_what_only_cargo_sets() {
        let vars = |l: &[&str]| l.iter().filter_map(|v| v.split_once('=')).map(|(k, v)| (k.into(), v.into())).collect::<Vars>();
        let own = vars(&["A=1", "B=2", "SHOP=eu", "CARGO_PKG_NAME=x", "OUT_DIR=/x", "HOLDSUP_RUST_PARENT=7"]);
        assert_eq!(from_config(&own, &vars(&["A=1", "B=1"])), [("B".to_owned(), "2".to_owned()), ("SHOP".into(), "eu".into())]);
    }
}
