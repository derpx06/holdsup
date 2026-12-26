//! How Cargo built the test that asked for this check, with `holdsup::check`.
//!
//! `cargo test` has many ways to change what the code means: features of any package, profiles, variables, `--config`. So holdsup gives
//! the same command to Cargo once more, with a compiler that refuses to do anything. If Cargo then says that everything is up to date and
//! names the program that is running, the command was the right one, and Cargo's list says how each package was built.

use serde_json::Value as Json;
use std::collections::{BTreeMap, HashMap};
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
    /// The other libraries that it was built with, by the names that it uses for them. `None` if that isn't known.
    pub uses: Option<BTreeMap<String, PathBuf>>,
    /// The folders with all libraries of this build. A newer Cargo has one for each.
    pub folders: Vec<PathBuf>,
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
        // Nobody can set this date. A link can lead to other files that are old too, so each one on the way counts.
        let is_older = |f: &Path| {
            let mut todo = vec![f.to_owned()];
            let mut left = 100;
            while let Some(p) = todo.pop() {
                for a in p.ancestors().filter(|a| !a.as_os_str().is_empty()) {
                    let Ok(m) = a.symlink_metadata() else { return false };
                    let counts = m.is_symlink() || a == f || a.starts_with(&self.home) && a != self.home;
                    left -= 1;
                    if left == 0 || counts && (m.ctime(), m.ctime_nsec()) > built {
                        return false;
                    }
                    if m.is_symlink() {
                        let Ok(to) = std::fs::read_link(a) else { return false };
                        todo.push(a.with_file_name(to));
                    }
                }
            }
            f.metadata().is_ok_and(|m| (m.ctime(), m.ctime_nsec()) <= built)
        };
        let text = std::fs::read_to_string(&self.notes).unwrap_or_default();
        let mut list = seen.as_os_str().to_owned();
        list.push(hex(&md5(&library)));
        let (before, mut new) = (std::fs::read_to_string(&list).unwrap_or_default(), String::new());
        let real = self.dir.canonicalize().unwrap_or_default();
        let changed = text.lines().filter_map(listed).find_map(|name| {
            let f = self.dir.join(&name);
            // The library has a hash of each file with code that it was made from, right behind its name. It has none of files that are empty
            // or not Rust, and only the date of these and of the folders on the way there can tell. Other rights or a new file next to
            // it change that too, so it is enough if this was fine once.
            let Ok(hash) = std::fs::read(&f).map(|t| md5(&t)) else { return Some(f) };
            let line = format!("{} {}", hex(&hash), f.display());
            if has(&library, &hash, &[&f, &real.join(&name)]) || before.lines().any(|l| l == line) {
                return None;
            }
            if !is_older(&f) {
                return Some(f);
            }
            new += &(line + "\n");
            None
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

    /// Whether macros and the like still make the same code as when this was built. A macro can read a file without telling Cargo.
    /// `code` is what they make now. `reads` says whether a macro here reads anything, for a library that this can't be known of.
    pub fn is_same(&self, code: &str, seen: &Path, reads: &dyn Fn() -> bool) -> bool {
        let library = std::fs::read(&self.made).unwrap_or_default();
        let mut list = seen.as_os_str().to_owned();
        list.push(hex(&md5(&library)));
        let before = std::fs::read_to_string(&list).unwrap_or_default();
        let key = format!("code {} ", hex(&md5(format!("{:?}", (&self.settings, &self.flags, &self.vars)).as_bytes())));
        let now = hex(&md5(code.as_bytes()));
        if let Some(then) = before.lines().find_map(|l| l.strip_prefix(&key)) {
            return then == now;
        }
        // Then this Cargo has just built it.
        let is_new = || Some(self.made.metadata().ok()?.modified().ok()? >= started()?);
        let is_same = is_new().unwrap_or(false) || !reads();
        if is_same {
            let _ = std::fs::write(list, format!("{before}{key}{now}\n"));
        }
        is_same
    }
}

/// When the Cargo that runs the tests was started.
fn started() -> Option<std::time::SystemTime> {
    let id = std::env::var("HOLDSUP_RUST_PARENT").ok()?;
    let ago = if cfg!(target_os = "linux") {
        let read = |f: &str| std::fs::read_to_string(Path::new("/proc").join(f)).ok();
        let stat = read(&format!("{id}/stat"))?;
        // `4711 (cargo) S ...`, where the 22nd is the time after the start of the computer, in hundredths of a second.
        let (name, rest) = stat.split_once('(')?.1.rsplit_once(')')?;
        let at: f64 = rest.split_whitespace().nth(19).filter(|_| name.starts_with("cargo"))?.parse().ok()?;
        read("uptime")?.split_whitespace().next()?.parse::<f64>().ok()? - at / 100.0
    } else {
        let o = Command::new("ps").args(["-o", "etime=", "-o", "comm=", "-p", &id]).output().ok()?;
        let text = String::from_utf8(o.stdout).ok()?;
        // `1-02:03:04 /usr/bin/cargo`
        let (time, name) = text.trim().split_once(' ')?;
        Path::new(name.trim()).file_name().filter(|n| n.to_string_lossy().starts_with("cargo"))?;
        let (days, time) = time.split_once('-').unwrap_or(("0", time));
        let seconds = time.split(':').try_fold(0.0, |s, p| Some(s * 60.0 + p.parse::<f64>().ok()?))?;
        days.parse::<f64>().ok()? * 86_400.0 + seconds + 1.0
    };
    std::time::SystemTime::now().checked_sub(std::time::Duration::try_from_secs_f64(ago).ok()?)
}

/// Whether a library names one of these files and then this hash. The compiler writes three bytes in between.
#[cfg(unix)]
fn has(library: &[u8], hash: &[u8; 16], names: &[&Path]) -> bool {
    let ends = |i: usize| (i.saturating_sub(8)..=i).any(|e| names.iter().any(|n| library[..e].ends_with(n.as_os_str().as_encoded_bytes())));
    library.windows(16).enumerate().any(|(i, w)| w == hash && ends(i))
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
            // Only these notes have the `RUSTFLAGS`. Cargo's own list doesn't, and nothing else that Cargo promises does.
            let mut packages = packages(&list, &from_config(&own, &vars)).ok_or_else(|| unknown(&cargo))?;
            // A package can also be built for macros and build scripts, with other settings. What the tests don't use says nothing about them.
            let id = |b: &Built| Some(b.made.file_stem()?.to_str()?.rsplit_once('-')?.1.to_owned());
            let macros: Vec<String> = packages.iter().filter(|b| b.is_macro).filter_map(id).collect();
            let mut folders: Vec<PathBuf> = packages.iter().filter_map(|b| Some(b.made.parent()?.to_owned())).collect();
            folders.sort();
            folders.dedup();
            packages.iter_mut().for_each(|b| b.folders = folders.clone());
            if let Some(used) = used(&program, &macros) {
                let is_used = |b: &Built| id(b).is_some_and(|i| used.contains_key(&i));
                let homes: Vec<PathBuf> = packages.iter().filter(|b| is_used(b)).map(|b| b.home.clone()).collect();
                packages.retain(|b| b.is_macro || is_used(b) || !homes.contains(&b.home));
                let made: HashMap<String, PathBuf> = packages.iter().filter_map(|b| Some((id(b)?, b.made.clone()))).collect();
                for b in &mut packages {
                    b.uses = id(b).and_then(|i| used.get(&i)).and_then(|u| u.iter().map(|(name, id)| Some((name.clone(), made.get(id)?.clone()))).collect());
                }
            }
            let unit = list.iter().filter(|m| is_it(m)).any(|m| m["target"]["kind"].as_array().is_some_and(|k| k.iter().any(|k| k != "test")));
            return Ok(Some(Tested { packages, vars, unit }));
        }
    }
    Err(UNSEEN.into())
}

/// The command was the right one, but Cargo's notes aren't where the versions that holdsup knows have them.
fn unknown(cargo: &OsStr) -> String {
    let version = Command::new(cargo).arg("--version").output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned()).unwrap_or_default();
    format!("holdsup can't read the notes of this Cargo (`{version}`) about how it built these tests, so a proof could be about other code. holdsup is tested with Cargo 1.93 and 1.100. Use one of these, or `holdsup check`, which works without the notes")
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
        let made = profile(program)?;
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
    let vars: Vars = own.iter().filter(|(k, _)| !k.to_str().is_some_and(is_from_cargo)).cloned().collect();
    // `ps` has the options that nobody can guess, such as `--config`. The shell's folder is the one that Cargo was started in.
    let started = std::env::var("HOLDSUP_RUST_PARENT").ok().and_then(|p| Command::new("ps").args(["-ww", "-o", "args=", "-p", &p]).output().ok());
    let dir = std::env::var_os("PWD").map(PathBuf::from).filter(|d| d.is_dir()).unwrap_or(package.to_owned());
    // Half of a name with a space in it, and Cargo would make that folder.
    let is_there = |a: &Vec<OsString>| target_of(a).is_none_or(|t| dir.join(t).is_dir());
    let shown = started.and_then(|o| shown_by_ps(&String::from_utf8_lossy(&o.stdout))).filter(is_there);
    let mut all: Vec<_> = shown.map(|a| (dir, vars.clone(), a)).into_iter().collect();
    let Some(args) = guess() else { return all };
    let mut features = args.clone();
    if let Some(f) = note(program).and_then(|n| serde_json::from_str::<Vec<String>>(n["features"].as_str()?).ok()) {
        features.extend(["--no-default-features".into(), "--features".into(), f.join(",").into()]);
    }
    let everything = args.iter().cloned().chain(["--workspace".into()]).collect();
    all.extend([args, features, everything].map(|a| (package.to_owned(), vars.clone(), a)));
    all
}

/// The arguments in `/Users/me/.cargo/bin/cargo test --config a=1`. One with a space in it is cut in two here, and then Cargo refuses the command
/// or says that it is another one.
fn shown_by_ps(line: &str) -> Option<Vec<OsString>> {
    let mut words = line.split_whitespace().skip_while(|w| Path::new(w).file_name() != Some(OsStr::new("cargo")));
    words.next()?;
    Some(asked(words.map(OsString::from)))
}

/// The folder in `--target-dir a` or `--target-dir=a`.
fn target_of(args: &[OsString]) -> Option<&Path> {
    let at = args.iter().position(|a| a.to_string_lossy().starts_with("--target-dir"))?;
    args[at].to_str().and_then(|a| a.strip_prefix("--target-dir=")).map(Path::new).or_else(|| args.get(at + 1).map(Path::new))
}

/// What Cargo was asked for, without how it should print it and what is for the tests themselves.
fn asked(words: impl Iterator<Item = OsString>) -> Vec<OsString> {
    let mut args = vec![];
    let mut words = words.take_while(|w| w != "--").filter(|w| !w.is_empty());
    while let Some(w) = words.next() {
        if w == "--message-format" {
            words.next();
        } else if !w.to_string_lossy().starts_with("--message-format=") {
            args.push(w);
        }
    }
    args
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
    Some((std::fs::read_link(process.join("cwd")).ok()?, vars.collect(), asked(list("cmdline")?.into_iter().skip(1))))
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

/// Whether this is `debug/build/shop/0123456789abcdef/out/libshop-0123456789abcdef.rlib`, as newer versions of Cargo have it.
fn has_own_folder(made: &Path) -> bool {
    let id = made.file_stem().and_then(|n| n.to_str()?.rsplit_once('-')).map(|(_, id)| id);
    made.parent().is_some_and(|d| d.ends_with("out") && id.is_some() && d.parent().and_then(|d| d.file_name()?.to_str()) == id)
}

/// The folder `debug` that this was built in. In older versions of Cargo it is `debug/deps/libshop-0123456789abcdef.rlib`.
fn profile(made: &Path) -> Option<&Path> {
    made.ancestors().nth(if has_own_folder(made) { 5 } else { 2 })
}

/// All folders with Cargo's own notes about what it built together with this, each with its `0123456789abcdef`:
/// `debug/.fingerprint/shop-0123456789abcdef`, or `debug/build/shop/0123456789abcdef/fingerprint`.
fn notes(made: &Path) -> Option<Vec<(String, PathBuf)>> {
    let list = |d: &Path| Some(std::fs::read_dir(d).ok()?.flatten().map(|f| f.path()).collect::<Vec<_>>());
    let name = |d: &Path| Some(d.file_name()?.to_str()?.to_owned());
    if has_own_folder(made) {
        let all = list(&profile(made)?.join("build"))?.into_iter().filter_map(|d| list(&d)).flatten();
        return Some(all.filter_map(|d| Some((name(&d)?, d.join("fingerprint")))).filter(|(_, d)| d.is_dir()).collect());
    }
    Some(list(&profile(made)?.join(".fingerprint"))?.into_iter().filter_map(|d| Some((name(&d)?.rsplit_once('-')?.1.to_owned(), d))).collect())
}

/// The note about something that Cargo built, `lib-shop.json` in its folder.
fn note(made: &Path) -> Option<Json> {
    let (_, hash) = made.file_stem()?.to_str()?.rsplit_once('-')?;
    let (_, mine) = notes(made)?.into_iter().find(|(id, _)| id == hash)?;
    let note = std::fs::read_dir(mine).ok()?.flatten().map(|f| f.path()).find(|f| f.extension().is_some_and(|e| e == "json"))?;
    serde_json::from_slice(&std::fs::read(note).ok()?).ok()
}

/// The `0123456789abcdef` of every library that is part of this program, each with the names and the `0123456789abcdef` of what it uses, from
/// Cargo's notes. `None` if they can't be read. In these, each build names the others by a number that stands in a file next to their
/// notes, as in `4e233ad3dbdd796d`.
fn used(program: &Path, macros: &[String]) -> Option<BTreeMap<String, Vec<(String, String)>>> {
    let mut all: HashMap<u64, (String, Json)> = HashMap::new();
    for (id, d) in notes(program)? {
        for f in std::fs::read_dir(d).ok()?.flatten().map(|f| f.path()).filter(|f| f.extension().is_some_and(|e| e == "json")) {
            let number = std::fs::read_to_string(f.with_extension("")).ok().and_then(|t| u64::from_str_radix(&t, 16).ok());
            let note = std::fs::read(&f).ok().and_then(|t| serde_json::from_slice(&t).ok());
            if let (Some(n), Some(note)) = (number, note) {
                all.insert(n.swap_bytes(), (id.clone(), note));
            }
        }
    }
    let mut out = BTreeMap::new();
    let mut todo = vec![(program.file_stem()?.to_str()?.rsplit_once('-')?.1.to_owned(), note(program)?)];
    while let Some((id, n)) = todo.pop() {
        let mut uses = vec![];
        for d in n["deps"].as_array()?.iter().filter(|d| d[1] != "build_script_build") {
            // With `--target`, macros are in another folder.
            let (id, note) = all.get(&d[3].as_u64()?).map_or_else(Default::default, |(id, note)| (id.clone(), note.clone()));
            uses.push((d[1].as_str()?.to_owned(), id.clone()));
            if !id.is_empty() && !macros.contains(&id) && !out.contains_key(&id) {
                todo.push((id, note));
            }
        }
        out.insert(id, uses);
    }
    Some(out)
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
        let made = texts(&m["filenames"])?.into_iter().map(PathBuf::from).find(|f| f.parent().is_some_and(|d| d.ends_with("deps")) || has_own_folder(f))?;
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
                uses: None,
                folders: vec![],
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
    fn knows_where_cargo_keeps_things() {
        let of = |p: &str| (has_own_folder(Path::new(p)), profile(Path::new(p)).map(|p| p.display().to_string()));
        assert_eq!(of("t/debug/deps/libshop-0123456789abcdef.rlib"), (false, Some("t/debug".into())));
        assert_eq!(of("t/debug/build/shop/0123456789abcdef/out/libshop-0123456789abcdef.rlib"), (true, Some("t/debug".into())));
        assert!(!has_own_folder(Path::new("t/debug/libshop.rlib")) && !has_own_folder(Path::new("t/debug/build/shop/fedcba9876543210/out/libshop-0123456789abcdef.rlib")));
    }

    #[test]
    fn reads_what_ps_shows() {
        let of = |l: &str| shown_by_ps(l).map(|a| a.join(OsStr::new("|")));
        assert_eq!(of("/Users/a b/.cargo/bin/cargo --config build.rustflags=[\"--cfg\",\"fast\"] test --message-format json --lib -- --nocapture\n"), Some("--config|build.rustflags=[\"--cfg\",\"fast\"]|test|--lib".into()));
        assert_eq!((of("sh -c cargo-nextest run"), of("")), (None, None));
        let target = |l: &str| shown_by_ps(l).and_then(|a| target_of(&a).map(Path::to_owned));
        assert_eq!([target("cargo test --target-dir a b"), target("cargo test --target-dir=a b"), target("cargo test")], [Some("a".into()), Some("a".into()), None]);
    }

    #[test]
    fn knows_what_only_cargo_sets() {
        let vars = |l: &[&str]| l.iter().filter_map(|v| v.split_once('=')).map(|(k, v)| (k.into(), v.into())).collect::<Vars>();
        let own = vars(&["A=1", "B=2", "SHOP=eu", "CARGO_PKG_NAME=x", "OUT_DIR=/x", "HOLDSUP_RUST_PARENT=7"]);
        assert_eq!(from_config(&own, &vars(&["A=1", "B=1"])), [("B".to_owned(), "2".to_owned()), ("SHOP".into(), "eu".into())]);
    }
}
