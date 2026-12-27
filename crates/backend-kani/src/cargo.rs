//! Builds the user's crate the normal way, and a program that runs its contracts.

use crate::Contract;
use crate::same::Crates;
use crate::tested::{self, Built, Tested, Vars};
use backends::{Problem, Settings};
use engine::runner::{Runner, RunnerCommand};
use serde_json::Value as Json;
use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::Duration;

const DEPENDENCY: &str = "`Cargo.toml` needs this under [dependencies]: holdsup = { version = \"0.1\", optional = true }";

pub struct Package {
    pub name: String,
    /// The folder of its `Cargo.toml`.
    pub dir: PathBuf,
    /// Paths in compiler messages start here.
    pub workspace: PathBuf,
    /// Everything that is built for holdsup.
    pub target: PathBuf,
    /// The real folder of the crate `holdsup`.
    holdsup: PathBuf,
    /// Whether `Cargo.toml` has settings for Kani, which can switch its checks off.
    pub settings: bool,
    /// What the normal build made of the library.
    normal: PathBuf,
    crates: OnceCell<Result<Crates, String>>,
    /// The folders with the code of all packages that are here and not in a registry, without links.
    pub local: Vec<PathBuf>,
    /// The folders of all other packages, except for holdsup. Whatever isn't in this list counts as the user's.
    foreign: Vec<PathBuf>,
    /// The names of these packages, and of others that can change.
    here: Vec<String>,
    /// The modules that contracts made, such as `price_proof::apply_discount`.
    pub contracts: Vec<String>,
    /// Features that packages only have when the whole workspace is built, by name and version.
    pub more: BTreeMap<String, Vec<String>>,
    /// Packages with a build script, and packages of the user, in the same form.
    pub scripted: Vec<String>,
    pub mine: Vec<String>,
    /// Settings for Cargo that only count in the folder of one member.
    configs: Vec<PathBuf>,
    /// The version of the user's compiler.
    pub rust: String,
    /// Held as long as this package is checked.
    lock: Option<std::fs::File>,
    /// The build of the tests that use `holdsup::check`. An ordinary `holdsup check` is for what `cargo build` makes.
    tested: Option<Tested>,
    vars: Vars,
    /// Names of variables that look like secrets.
    pub withheld: Vec<String>,
    /// Packages from here with code that runs while they are compiled.
    scripts: Vec<String>,
    /// The same for all packages that this one is made of.
    makers: Vec<String>,
    /// Cargo's option for this package, if it leaves it out otherwise.
    pick: Vec<String>,
    /// What stands between Cargo and the compiler in the user's own builds.
    wrappers: Vec<String>,
}

/// Whether the tests are for this machine. The standard library doesn't say the whole name of a platform.
fn is_for_here(dir: &Path) -> Result<(), String> {
    let Ok(target) = std::env::var("HOLDSUP_RUST_TARGET") else { return Ok(()) };
    let o = run(clean("rustc").args(["--print", "cfg"]).current_dir(dir))?;
    let said = String::from_utf8_lossy(&o.stdout).into_owned();
    match target.split_whitespace().find(|t| !said.contains(&format!("{t:?}"))) {
        Some(t) => Err(format!("these tests were built for another platform ({t}), and holdsup only checks the code for this one")),
        None => Ok(()),
    }
}

/// Whether a variable looks like a secret. The code that is checked gets all others, as from Cargo, because they can change what it means.
fn is_secret(name: &str) -> bool {
    let name = name.to_uppercase();
    ["TOKEN", "SECRET", "PASSWORD", "PASSWD", "PASSPHRASE", "KEY", "CREDENTIAL", "PRIVATE"].iter().any(|w| name.contains(w))
}

/// What a build for the proof doesn't take over from the user: it is always a debug build for this machine with checks for overflow.
fn is_replaced(name: &str) -> bool {
    name.ends_with("RUSTFLAGS") || name.starts_with("CARGO_PROFILE_") || name.starts_with("KANI") || ["CARGO_BUILD_TARGET", "RUSTC_BOOTSTRAP"].contains(&name)
}

/// The variables that holdsup itself sets for every build, for its own reasons.
const OWN: &[(&str, &str)] = &[
    // Without this, rustup downloads gigabytes when a toolchain is missing.
    ("RUSTUP_AUTO_INSTALL", "0"),
    // A second program around the compiler, from `.cargo/config.toml`.
    ("RUSTC_WORKSPACE_WRAPPER", ""),
    // `CLICOLOR_FORCE`, or a setting for Cargo, puts colors into what is read here.
    ("CARGO_TERM_COLOR", "never"),
];

/// Starts a tool that has nothing to do with the user's code, with few variables.
pub fn clean(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut c = sys::clean(program, &["HOME", "CARGO_HOME", "CARGO_BUILD_JOBS", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "KANI_HOME", "HTTP_PROXY", "HTTPS_PROXY", "http_proxy", "https_proxy", "ALL_PROXY"]);
    // Without this, rustup downloads gigabytes when a toolchain is missing.
    c.env("RUSTUP_AUTO_INSTALL", "0");
    c
}

/// The same for the user's crate and its dependencies. It wins over the profile, and over `rustflags` in `.cargo/config.toml`.
const FLAGS: &str = "-Coverflow-checks=on\x1f-Cdebug-assertions=on";

fn run(c: &mut Command) -> Result<Output, String> {
    c.output().map_err(|e| format!("can't start `{}`: {e}. Rust itself is needed too, see https://rustup.rs", c.get_program().display()))
}

/// A path without links. The compiler gets to see the one, and Cargo the other.
pub fn real(p: &Path) -> PathBuf {
    p.canonicalize().unwrap_or_else(|_| p.to_owned())
}

/// Features that a package only gets when the whole workspace is built, because another part of it asks for them. `me` is the package in `dir`,
/// as in `shop v0.1.0`.
fn more_features(dir: &Path, me: &str, pick: &[String], vars: &Vars, own: &[String]) -> Result<BTreeMap<String, Vec<String>>, String> {
    let list = |args: &[&str], more: &[String]| -> Result<BTreeMap<String, Vec<Vec<String>>>, String> {
        let o = run(with("cargo", vars).args(["tree", "--prefix", "none", "--format", "{p}\t{f}"]).args(args).args(more).current_dir(dir))?;
        if !o.status.success() {
            return Err(format!("Cargo can't list the features in this workspace: {}", String::from_utf8_lossy(&o.stderr).trim()));
        }
        let mut out: BTreeMap<String, Vec<Vec<String>>> = BTreeMap::new();
        // `rates v0.1.0 (/home/me/shop/rates)`, a tab and `default,fast`, with ` (*)` at the end of a line that was there before.
        for (p, f) in String::from_utf8_lossy(&o.stdout).lines().filter_map(|l| l.split_once('\t')) {
            let name = p.split(' ').take(2).collect::<Vec<_>>().join(" ");
            out.entry(name).or_default().push(f.trim_end_matches(" (*)").split(',').filter(|f| !f.is_empty() && *f != "holdsup").map(str::to_owned).collect());
        }
        Ok(out)
    };
    let (own, all) = (list(&["--edges", "normal,build"], &[pick, own].concat())?, list(&["--workspace", "--edges", "normal,build,dev"], &[])?);
    // Without this, a list that nobody can read here would look like one without new features.
    if !own.contains_key(me) || !all.contains_key(me) {
        return Err(format!("can't read which features this workspace has: `cargo tree` doesn't list `{me}`"));
    }
    // A package can be there twice, once for the programs that run while others are compiled.
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (name, builds) in own {
        let new = all.get(&name).into_iter().flatten().flatten().filter(|f| !builds.iter().all(|b| b.contains(f)));
        let new: std::collections::BTreeSet<String> = new.cloned().collect();
        if !new.is_empty() {
            out.insert(name, new.into_iter().collect());
        }
    }
    Ok(out)
}

/// The folder of the package that a file belongs to.
pub fn home_of(file: &Path) -> Option<PathBuf> {
    file.ancestors().skip(1).find(|d| d.join("Cargo.toml").is_file()).map(Path::to_path_buf)
}

impl Package {
    pub fn read(dir: &Path, s: &Settings) -> Result<Self, String> {
        is_for_here(dir)?;
        let target = s.root.join(".holdsup/rust");
        std::fs::create_dir_all(&target).map_err(|e| format!("can't write to {}: {e}", target.display()))?;
        let tested = tested::find(&target)?;
        let mut vars = tested.as_ref().map_or_else(|| std::env::vars_os().collect(), |t| t.vars.clone());
        let mut withheld = vec![];
        vars.retain(|(k, _)| match k.to_str() {
            Some(k) if is_secret(k) => {
                withheld.push(k.to_owned());
                false
            }
            k => !k.is_some_and(|k| k.starts_with("HOLDSUP_RUST_")),
        });
        withheld.sort();
        // Tests can also ask for a package that they don't use themselves.
        let tested = tested.filter(|t| t.packages.iter().any(|b| real(&b.home) == real(dir)));
        let about = run(clean("rustc").arg("-vV").current_dir(dir))?;
        let about = String::from_utf8_lossy(&about.stdout).into_owned();
        let line = |k: &str| about.lines().find_map(|l| l.strip_prefix(k)).unwrap_or("").trim().to_owned();
        let mut c = with("cargo", &vars);
        c.args(["metadata", "--format-version", "1", "--filter-platform", &line("host:")]).args(features(of(&tested, dir), "holdsup")).current_dir(dir);
        let o = run(&mut c)?;
        if !o.status.success() {
            let e = String::from_utf8_lossy(&o.stderr).trim().to_owned();
            return Err(if e.contains("does not contain this feature") || e.contains("do not contain this feature") { DEPENDENCY.into() } else { format!("Cargo can't read this package: {e}") });
        }
        let j: Json = serde_json::from_slice(&o.stdout).map_err(|e| format!("Cargo printed invalid JSON: {e}"))?;
        let folder = |p: &Json| Path::new(p["manifest_path"].as_str().unwrap_or("")).parent().map(real).unwrap_or_default();
        let packages: Vec<&Json> = j["packages"].as_array().into_iter().flatten().collect();
        let me = packages.iter().find(|p| p["source"].is_null() && real(&folder(p)) == real(dir)).ok_or("Cargo doesn't know the package in this folder")?;

        // The contracts mean what this crate makes of them, so it has to be the real one.
        let ours = real(&s.home.join("frontends/rust"));
        for p in packages.iter().filter(|p| p["name"] == "holdsup") {
            if !p["source"].as_str().map_or_else(|| real(&folder(p)) == ours, |s| s.starts_with("registry+https://github.com/rust-lang/crates.io-index")) {
                return Err(format!("the crate `holdsup` in {} is not the one that belongs to this program", folder(p).display()));
            }
        }
        if me["features"]["holdsup"] != serde_json::json!(["dep:holdsup"]) {
            return Err("the feature `holdsup` may only switch on the dependency `holdsup`. With anything else, the code that is checked is not the code that runs later".into());
        }
        let kinds = |t: &Json| t["kind"].as_array().into_iter().flatten().filter_map(Json::as_str).map(str::to_owned).collect::<Vec<_>>();
        let mut targets = me["targets"].as_array().into_iter().flatten();
        if !targets.any(|t| kinds(t).iter().any(|k| k.ends_with("lib"))) {
            return Err("only the code of a library can be checked. Move it from `src/main.rs` to `src/lib.rs`, and use it from there".into());
        }
        // `[target.'cfg(kani)'.dependencies]` gives Kani another crate than everybody else.
        let mut needs = packages.iter().filter(|p| p["source"].is_null()).flat_map(|p| p["dependencies"].as_array().into_iter().flatten());
        let other_crates = needs.any(|d| d["target"].as_str().is_some_and(|t| t.contains("kani")));
        // Kani also reads the table `[kani]`, see `build`.
        let version = |p: &Json| format!("{} v{}", p["name"].as_str().unwrap_or(""), p["version"].as_str().unwrap_or(""));
        let has = |p: &Json, kind: &str| p["targets"].as_array().into_iter().flatten().any(|t| kinds(t).iter().any(|k| k == kind));
        // `[lib] path` can lead out of the folder of its package.
        let library = |p: &Json| p["targets"].as_array().into_iter().flatten().find(|t| kinds(t).iter().any(|k| k.ends_with("lib") || k == "proc-macro")).and_then(|t| Some(real(Path::new(t["src_path"].as_str()?).parent()?)));
        let mine = || packages.iter().filter(|p| p["source"].is_null() && p["name"] != "holdsup");
        let local: Vec<PathBuf> = mine().flat_map(|p| [folder(p)].into_iter().chain(library(p).filter(|l| !l.starts_with(folder(p))))).collect();
        let workspace = real(Path::new(j["workspace_root"].as_str().unwrap_or("")));
        // As `default-members` says. `cargo build` in this folder doesn't build this package then, but whoever asks for it does.
        let is_left_out = j["workspace_default_members"].as_array().is_some_and(|m| !m.contains(&me["id"]));
        let pick = if is_left_out { vec!["--package".to_owned(), me["name"].as_str().unwrap_or("").to_owned()] } else { vec![] };
        // All that this package is made of, or that runs for it, without what only tests need.
        let (mut used, mut todo) = (BTreeSet::new(), vec![&me["id"]]);
        while let Some(id) = todo.pop() {
            if packages.iter().any(|p| p["id"] == *id && p["name"] != "holdsup") && used.insert(id.as_str()) {
                let node = j["resolve"]["nodes"].as_array().into_iter().flatten().find(|n| n["id"] == *id);
                let needs = node.and_then(|n| n["deps"].as_array()).into_iter().flatten();
                todo.extend(needs.filter(|d| d["dep_kinds"].as_array().is_none_or(|k| k.iter().any(|k| k["kind"] != "dev"))).map(|d| &d["pkg"]));
            }
        }
        let runs = |p: &Json| has(p, "custom-build") || has(p, "proc-macro");
        let makers: BTreeSet<String> = packages.iter().filter(|p| runs(p) && used.contains(&p["id"].as_str())).filter_map(|p| p["name"].as_str().map(str::to_owned)).collect();
        let package = Package {
            pick: pick.clone(),
            makers: makers.into_iter().collect(),
            contracts: vec![],
            more: if j["workspace_members"].as_array().is_some_and(|m| m.len() > 1) { more_features(dir, &version(me), &pick, &vars, &features(of(&tested, dir), ""))? } else { BTreeMap::new() },
            scripted: packages.iter().filter(|p| has(p, "custom-build")).map(|p| version(p)).collect(),
            mine: mine().map(|p| version(p)).collect(),
            configs: local.iter().filter(|d| **d != workspace && d.starts_with(&workspace)).flat_map(|d| [d.join(".cargo/config.toml"), d.join(".cargo/config")]).filter(|f| f.is_file()).collect(),
            rust: line("release:"),
            lock: None,
            scripts: packages.iter().filter(|p| p["source"].is_null() && runs(p)).filter_map(|p| p["name"].as_str().map(str::to_owned)).collect(),
            wrappers: wrappers(dir, &vars),
            tested,
            withheld,
            settings: other_crates || !me["metadata"]["kani"].is_null() || !j["metadata"]["kani"].is_null(),
            name: me["name"].as_str().unwrap_or("").to_owned(),
            dir: dir.to_owned(),
            holdsup: packages.iter().find(|p| p["name"] == "holdsup").map(|p| folder(p)).unwrap_or(ours),
            normal: PathBuf::new(),
            crates: OnceCell::new(),
            workspace,
            target,
            local,
            foreign: packages.iter().filter(|p| !p["source"].is_null()).map(|p| folder(p)).collect(),
            // Somebody can change copies of other people's code too, see `cargo vendor`. Nobody does that in Cargo's own folder.
            here: packages.iter().filter(|p| p["source"].is_null() || !cargo_home(&vars).is_some_and(|h| real(&folder(p)).starts_with(real(&h)))).filter_map(|p| p["name"].as_str().map(str::to_owned)).collect(),
            vars,
        };
        Ok(package)
    }

    /// Waits until no other holdsup works on this package. Two at once would read each other's answers.
    fn wait_for_others(&mut self) -> std::io::Result<()> {
        let f = std::fs::File::create(self.target.join("lock"))?;
        f.lock()?;
        self.lock = Some(f);
        Ok(())
    }

    fn write_wrapper(&self) -> std::io::Result<()> {
        // `rustc.sh` gives the code the values that these have for the user.
        let own = OWN.iter().map(|v| v.0).chain(["RUSTC_WRAPPER", "CARGO_BUILD_BUILD_DIR"]);
        let line = |k: &str| match self.vars.iter().find(|v| v.0 == k) {
            Some((_, v)) => format!("export {k}='{}'\n", v.to_string_lossy().replace('\'', "'\\''")),
            None => format!("unset {k}\n"),
        };
        std::fs::write(self.target.join("environment.sh"), own.map(line).collect::<String>())?;
        std::fs::write(self.wrapper(), include_str!("rustc.sh"))?;
        tested::can_run(&self.wrapper())
    }

    /// Makes Cargo compile the user's own packages again. It goes by the times of files, which an older version of a file can also have,
    /// and doesn't know everything that a build script reads. All that Cargo knows about a build is in `.fingerprint/shop-0123456789abcdef`,
    /// or in `build/shop/0123456789abcdef/fingerprint` for the newer one that Kani uses.
    fn forget(&self) -> std::io::Result<()> {
        let folders = |d: &Path| std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).filter(|d| d.is_dir()).collect::<Vec<_>>();
        let is_here = |name: &str| self.here.iter().any(|o| o == name);
        // `debug`, `release/debug`, `x86_64-unknown-linux-gnu/debug` or `release/x86_64-unknown-linux-gnu/debug`
        let mut all = vec![self.target.clone()];
        for _ in 0..3 {
            let below: Vec<PathBuf> = all.iter().filter(|d| !d.join(".fingerprint").is_dir()).flat_map(|d| folders(d)).collect();
            all.extend(below);
        }
        all.sort();
        all.dedup();
        for d in all {
            for d in folders(&d.join(".fingerprint")) {
                if d.file_name().unwrap_or_default().to_string_lossy().rsplit_once('-').is_none_or(|(n, _)| is_here(n)) {
                    std::fs::remove_dir_all(&d)?;
                }
            }
            for d in folders(&d.join("build")).iter().filter(|d| is_here(&d.file_name().unwrap_or_default().to_string_lossy())) {
                std::fs::remove_dir_all(d)?;
            }
        }
        Ok(())
    }

    /// Whether this file was made during this check, if it belongs to a package that is always compiled again.
    pub fn is_new(&self, package: &str, made: &Path) -> bool {
        // `write_wrapper` writes the one, right before the first build, and `rustc.sh` the other.
        let time = |f: &Path| f.metadata().and_then(|m| m.modified()).ok();
        let (start, made) = (time(&self.target.join("environment.sh")), time(&made.with_extension("args")));
        !self.here.iter().any(|h| h == package) || start.is_some() && made >= start
    }

    /// Which characters are letters, and their capitals, stands in tables that change once a year.
    pub fn other_letters(&self, program: &str) -> Option<String> {
        if !crate::mir::knows_letters(program) {
            return None;
        }
        let source = self.target.join("letters.rs");
        let same = std::fs::write(&source, "const _: () = assert!(matches!(char::UNICODE_VERSION, (17, 0, 0)));").is_ok()
            && run(clean("rustc").args(["--crate-type=lib", "--emit=metadata", "--out-dir"]).arg(&self.target).arg(&source).current_dir(&self.dir)).is_ok_and(|o| o.status.success());
        (!same).then(|| format!("letters outside of ASCII, for example in `is_alphabetic` or `to_uppercase`: it has Unicode 17, and your Rust {} has another version. The functions with `ascii` in their names work", self.rust))
    }

    /// Builds the library, and a program that serves the contracts in it. `None` if it has no contracts.
    pub fn build(&mut self) -> Result<Option<RunnerCommand>, Problem> {
        let plain = |message: String| Problem { file: "Cargo.toml".into(), line: 1, message };
        let args = ["rustc", "--lib", "--crate-type", "rlib", "--message-format", "json", "--target-dir"];
        self.wait_for_others().and_then(|_| self.write_wrapper()).and_then(|_| self.forget()).map_err(|e| plain(format!("can't write to {}: {e}", self.target.display())))?;
        let mut c = self.cargo(true);
        c.args(args).arg(&self.target).args(self.features_with("holdsup")).env("CARGO_ENCODED_RUSTFLAGS", FLAGS);
        let o = run(&mut c).map_err(plain)?;
        // Cargo doesn't know the table `[kani]`, and only says so when it builds.
        self.settings |= String::from_utf8_lossy(&o.stderr).contains("unused manifest key: kani");
        let messages = messages(&o);
        if !o.status.success() {
            let error = messages.iter().map(|m| &m["message"]).find(|m| m["level"] == "error");
            let Some(e) = error else { return Err(plain(format!("Cargo can't build this package: {}", String::from_utf8_lossy(&o.stderr).trim()))) };
            let at = e["spans"].as_array().into_iter().flatten().find(|s| s["is_primary"] == true).unwrap_or(&Json::Null);
            // An error inside of a macro is at the place that uses the macro.
            let mut at = at;
            while at["expansion"]["span"].is_object() {
                at = &at["expansion"]["span"];
            }
            let text = e["rendered"].as_str().unwrap_or("").trim().to_owned();
            let hint = if ["E0277", "E0599"].iter().any(|c| e["code"]["code"] == *c) && text.contains("Debug") { ". holdsup shows inputs and results in its messages, so their types need `#[derive(Debug)]`" } else { "" };
            return Err(Problem { file: at["file_name"].as_str().unwrap_or("Cargo.toml").into(), line: at["line_start"].as_u64().unwrap_or(1), message: format!("this doesn't compile{hint}: {text}") });
        }

        let file_of = |mine: &dyn Fn(&Json) -> bool| -> Option<String> {
            let m = messages.iter().rfind(|m| m["reason"] == "compiler-artifact" && mine(m))?;
            m["filenames"].as_array()?.iter().filter_map(Json::as_str).find(|f| f.ends_with(".rlib")).map(str::to_owned)
        };
        let lib = file_of(&|m| self.is_library(m)).ok_or_else(|| plain("Cargo did not say where it put the library".into()))?;
        let holdsup = file_of(&|m| m["target"]["name"] == "holdsup" && is_lib(m)).ok_or_else(|| plain(DEPENDENCY.into()))?;

        // Without notes, `crates` refuses.
        self.normal = self.noted(&messages).unwrap_or_default();

        let names = contracts_in(&std::fs::read(&lib).map_err(|e| plain(format!("can't read {lib}: {e}")))?);
        if names.is_empty() {
            return Ok(None);
        }
        let main = self.target.join(format!("contracts-{}.rs", self.name));
        let out = main.with_extension(std::env::consts::EXE_EXTENSION);
        let declared: String = names.iter().enumerate().map(|(i, n)| format!("    #[link_name = {n:?}] fn c{i}() -> holdsup::Contract;\n")).collect();
        let list: Vec<String> = (0..names.len()).map(|i| format!("c{i}()")).collect();
        let source = format!("extern crate code as _;\nunsafe extern \"Rust\" {{\n{declared}}}\nfn main() {{\n    holdsup::serve(&unsafe {{ [{}] }});\n}}\n", list.join(", "));
        std::fs::write(&main, source).map_err(|e| plain(format!("can't write {}: {e}", main.display())))?;
        let mut c = clean("rustc");
        c.args(["--edition", "2021", "-o"]).arg(&out).arg(&main).args(["--extern", &format!("holdsup={holdsup}"), "--extern", &format!("code={lib}")]);
        // Since Cargo 1.100, each library has a folder of its own.
        let made = messages.iter().filter(|m| m["reason"] == "compiler-artifact").filter_map(|m| m["filenames"].as_array()).flatten().filter_map(Json::as_str);
        for d in made.filter_map(|f| Path::new(f).parent()).collect::<BTreeSet<_>>() {
            c.arg("-L").arg(format!("dependency={}", d.display()));
        }
        c.current_dir(&self.dir);
        // Libraries in other languages that the crate's dependencies build.
        for p in messages.iter().filter_map(|m| m["linked_paths"].as_array()).flatten().filter_map(Json::as_str) {
            c.args(["-L", p]);
        }
        let o = run(&mut c).map_err(plain)?;
        if !o.status.success() {
            let e = String::from_utf8_lossy(&o.stderr);
            return Err(plain(if e.contains("E0461") {
                "this package is built for another platform, probably because of `target` in `.cargo/config.toml`, and holdsup only checks the code for this one".into()
            } else if e.contains("only metadata stub found") {
                "this version of Cargo stores libraries in a new way that holdsup doesn't know yet. Use the stable version of Rust for now".into()
            } else {
                format!("could not make a program that runs the contracts: {}", e.trim())
            }));
        }
        // See `serve` in frontends/rust.
        Ok(Some(RunnerCommand {
            limit_memory: true,
            apart: true,
            program: out,
            args: vec![],
            cwd: self.dir.clone(),
            env: vec![],
            timeout: Duration::from_secs(5),
            setup: None,
        }))
    }

    /// Cargo's options for the features that this check is for, and one more.
    pub fn features_with(&self, more: &str) -> Vec<String> {
        [&*self.pick, &features(of(&self.tested, &self.dir), more)].concat()
    }

    /// What a proof says about the build.
    pub fn about_build(&self) -> String {
        let how = match &self.tested {
            Some(t) if t.unit => "for other programs that use it (without `cfg(test)`, which is on in the test that asked for this)",
            Some(_) => "as these tests are built",
            None => "as `cargo build` builds it",
        };
        let own = of(&self.tested, &self.dir).map(|f| f.join(", ")).filter(|f| f != "default" && !f.is_empty());
        own.map_or(format!("{how}, with the crate's default features"), |f| format!("{how}, with the features {f}"))
    }

    /// What can't be compared, and so has to be assumed.
    pub fn unseen(&self) -> Vec<String> {
        let mut out = vec![];
        if !self.withheld.is_empty() && !self.scripts.is_empty() {
            out.push(format!("the build scripts and macros of {} don't use these variables, which look like secrets, so holdsup doesn't pass them on: {}", self.scripts.join(", "), self.withheld.join(", ")));
        }
        if !self.makers.is_empty() {
            out.push(format!("the build scripts and macros of {} make the same code in every build, wherever Cargo puts its results", self.makers.join(", ")));
        }
        if !self.configs.is_empty() {
            let names: Vec<String> = self.configs.iter().map(|c| sys::slashed(c.strip_prefix(&self.workspace).unwrap_or(c))).collect();
            out.push(format!("Cargo is started in the same folder as for this check. It only reads these settings in their own folders: {}", names.join(", ")));
        }
        if !self.wrappers.is_empty() {
            out.push(format!("these do nothing but call the compiler: {}", self.wrappers.join(", ")));
        }
        out
    }

    /// How the tests are built that this check is for, or `None` if it isn't for tests. Cargo can build a package in several ways.
    pub fn tested(&self, home: &Path) -> Option<Vec<&Built>> {
        let real = |p: &Path| p.canonicalize().ok();
        self.tested.as_ref().map(|t| t.packages.iter().filter(|b| real(&b.home) == real(home)).collect())
    }

    /// What Cargo saw of the environment, without secrets.
    pub fn vars(&self) -> &Vars {
        &self.vars
    }

    /// The first of these names that a library of the platform has too. Then its code can be the user's in the real program, and
    /// Kani's or the platform's in the proof.
    pub fn of_platform(&self, names: &[String]) -> Result<Option<String>, String> {
        // Rust's own names.
        if let Some(n) = names.iter().find(|n| n.is_empty() || ["_R", "_ZN", "__rust", "rust_", "__rdl", "__rg"].iter().any(|p| n.starts_with(p))) {
            return Ok(Some(n.clone()));
        }
        if names.is_empty() {
            return Ok(None);
        }
        // The linker finds a name only there, because this program has nothing else.
        let declared: String = names.iter().enumerate().map(|(i, n)| format!("#[link_name = {n:?}] fn f{i}();\n")).collect();
        let used: String = (0..names.len()).map(|i| format!("println!(\"{{:?}}\", f{i} as *const ());\n")).collect();
        let (main, out) = (self.target.join("names.rs"), self.target.join("names"));
        std::fs::write(&main, format!("unsafe extern \"C\" {{\n{declared}}}\nfn main() {{\n{used}}}\n")).map_err(|e| e.to_string())?;
        let o = run(clean("rustc").args(["--edition", "2024", "-o"]).arg(&out).arg(&main).current_dir(&self.dir))?;
        let said = String::from_utf8_lossy(&o.stderr);
        // `undefined reference to `total'`, or `undefined symbol: total`, or on macOS `"_total", referenced from`.
        let missing = |n: &&String| !o.status.success() && said.contains("ndefined") && said.split(|c: char| c.is_whitespace() || "`'\",".contains(c)).any(|w| w == n.as_str() || w.strip_prefix('_') == Some(n));
        Ok(names.iter().find(|n| !missing(n)).cloned())
    }

    /// Asks the program which contracts it has.
    pub fn describe(&self, cmd: &RunnerCommand) -> Result<Vec<Contract>, String> {
        let j = Runner::new(cmd.clone()).describe().map_err(|e| format!("can't load the contracts: {e}"))?;
        if j["protocol"] != 1 {
            return Err(format!("the crate `holdsup` in this package doesn't fit this program: {j}"));
        }
        j["contracts"].as_array().into_iter().flatten().map(|c| self.contract(c)).collect()
    }

    fn contract(&self, c: &Json) -> Result<Contract, String> {
        let text = |j: &Json, k: &str| j[k].as_str().map(str::to_owned).ok_or_else(|| format!("`{k}` is missing in {j}"));
        let rules = |k: &str| c[k].as_array().into_iter().flatten().map(|r| Ok((text(r, "name")?, text(r, "text")?))).collect::<Result<Vec<_>, String>>();
        let inputs = c["inputs"].as_array().into_iter().flatten().map(|p| {
            let name = p[0].as_str().unwrap_or("");
            Ok((name.to_owned(), vir::parse_domain(&p[1]).map_err(|e| format!("the range for `{name}` in {}: {e}", c["label"]))?))
        });
        Ok(Contract {
            id: text(c, "id")?,
            name: text(c, "label")?,
            proof: text(c, "path")?.split_once("::").map(|p| format!("{}::proof", p.1)).ok_or("a contract without a crate")?,
            file: self.workspace.join(text(c, "file")?),
            line: c["line"].as_u64().unwrap_or(1) as u32,
            inputs: inputs.collect::<Result<_, String>>()?,
            requires: rules("requires")?,
            ensures: rules("ensures")?,
            may_panic: c["may_fail"].as_str().map(str::to_owned),
            unwind: c["unwind"].as_u64().unwrap_or(16),
            timeout: c["timeout"].as_u64().unwrap_or(60),
        })
    }

    /// Whether the package in this folder is the user's. If nobody knows it, it is.
    pub fn is_local(&self, home: &Path) -> bool {
        !self.foreign.contains(&real(home))
    }

    pub fn is_holdsup(&self, source: &Path) -> bool {
        source.starts_with(&self.holdsup)
    }

    /// Compares what the three builds compile. `made` is a file that Kani made of this package.
    pub fn crates(&self, made: &Path) -> Result<&Crates, String> {
        self.crates.get_or_init(|| Crates::compare(self, made, &self.normal, &self.without_holdsup(true)?, self.tested.is_none().then(|| self.without_holdsup(false)).transpose()?)).as_ref().map_err(Clone::clone)
    }

    pub fn more_features(&self) -> Vec<String> {
        self.crates.get().and_then(|c| c.as_ref().ok()).map(|c| c.more_features.clone()).unwrap_or_default()
    }

    /// Whether the code asks if this is a debug build.
    pub fn debug(&self) -> bool {
        matches!(self.crates.get(), Some(Ok(c)) if c.debug)
    }

    /// Looks at the package as `cargo build` or `cargo build --release` would build it, and returns a file that this makes.
    fn without_holdsup(&self, release: bool) -> Result<PathBuf, String> {
        let mut c = self.cargo(false);
        c.args(["check", "--lib", "--message-format", "json", "--target-dir"]).arg(self.target.join("release")).args(self.features_with("")).args(release.then_some("--release"));
        if let Some(b) = self.tested(&self.dir).unwrap_or_default().first() {
            c.env("CARGO_ENCODED_RUSTFLAGS", b.flags.join("\x1f"));
        }
        let how = if release { "a release build" } else { "a build" };
        let o = run(&mut c)?;
        if !o.status.success() {
            return Err(format!("the package doesn't compile in {how} without the feature `holdsup`, so nothing shows that it is the same code there"));
        }
        self.noted(&messages(&o)).ok_or_else(|| format!("Cargo did not say what {how} consists of"))
    }

    /// The library of this package in a build of the whole workspace. Another part of it doesn't have to compile.
    pub fn whole_workspace(&self) -> Option<PathBuf> {
        let mut c = self.cargo(false);
        c.args(["check", "--workspace", "--keep-going", "--message-format", "json", "--target-dir"]).arg(self.target.join("release")).args(features(of(&self.tested, &self.dir), ""));
        self.noted(&messages(&run(&mut c).ok()?))
    }

    /// Cargo, with `rustc.sh` around the compiler, see `same.rs`. `proof` is for the builds that a proof is made from.
    fn cargo(&self, proof: bool) -> Command {
        let mut c = with("cargo", &self.vars);
        // The notes are only for comparing with Kani, which doesn't run on Windows.
        c.env("RUSTC_WRAPPER", if cfg!(windows) { PathBuf::new() } else { self.wrapper() }).current_dir(&self.dir);
        self.prepare(&mut c, proof);
        c
    }

    /// The variables for every build. Kani uses Cargo too.
    pub fn prepare(&self, c: &mut Command, proof: bool) {
        // Otherwise, a setting could make Cargo put its results into the user's own folder.
        c.env("CARGO_BUILD_BUILD_DIR", if proof { self.target.clone() } else { self.target.join("release") });
        if proof {
            for (name, _) in self.vars.iter().filter(|v| v.0.to_str().is_some_and(is_replaced)) {
                c.env_remove(name);
            }
            // Whatever the profile in `Cargo.toml` says.
            c.envs([("CARGO_PROFILE_DEV_OVERFLOW_CHECKS", "true"), ("CARGO_PROFILE_DEV_DEBUG_ASSERTIONS", "true"), ("CARGO_PROFILE_DEV_PANIC", "unwind")]);
        }
    }

    pub fn wrapper(&self) -> PathBuf {
        self.target.join("rustc.sh")
    }

    /// The file that the compiler made of this package's library, next to the notes about how it was called.
    fn noted(&self, messages: &[Json]) -> Option<PathBuf> {
        let mine = messages.iter().filter(|m| self.is_library(m)).filter_map(|m| m["filenames"].as_array()).flatten();
        mine.filter_map(Json::as_str).map(PathBuf::from).find(|f| f.with_extension("args").is_file())
    }

    /// Whether this message of Cargo is about the library of this package.
    fn is_library(&self, m: &Json) -> bool {
        let real = |p: &Path| p.canonicalize().ok();
        m["reason"] == "compiler-artifact" && is_lib(m) && m["manifest_path"].as_str().is_some_and(|p| real(Path::new(p)) == real(&self.dir.join("Cargo.toml")))
    }
}

/// A program with these variables, and the ones that holdsup sets.
pub fn with(program: impl AsRef<std::ffi::OsStr>, vars: &Vars) -> Command {
    let mut c = sys::command(program);
    c.env_clear().envs(vars.iter().map(|(k, v)| (k, v))).envs(OWN.iter().copied());
    c
}

/// The features of the package in `dir`, as the tests use it.
fn of<'a>(tested: &'a Option<Tested>, dir: &Path) -> Option<&'a [String]> {
    let real = |p: &Path| p.canonicalize().ok();
    tested.as_ref()?.packages.iter().find(|b| real(&b.home) == real(dir)).map(|b| &b.features[..])
}

fn features(given: Option<&[String]>, more: &str) -> Vec<String> {
    let all: Vec<&str> = given.unwrap_or_default().iter().map(String::as_str).filter(|f| *f != "holdsup").chain([more]).filter(|f| !f.is_empty()).collect();
    let mut out: Vec<String> = given.iter().map(|_| "--no-default-features".to_owned()).collect();
    if !all.is_empty() {
        out.extend(["--features".to_owned(), all.join(",")]);
    }
    out
}

fn cargo_home(vars: &Vars) -> Option<PathBuf> {
    vars.iter().find(|v| v.0 == "CARGO_HOME").map(|v| PathBuf::from(&v.1)).or_else(|| Some(std::env::home_dir()?.join(".cargo")))
}

/// Programs that the user's settings put between Cargo and the compiler. holdsup leaves them out.
fn wrappers(dir: &Path, vars: &Vars) -> Vec<String> {
    let var = |n: &str| vars.iter().find(|v| v.0 == n).map(|v| v.1.to_string_lossy().into_owned());
    let mut out: Vec<String> = ["RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "CARGO_BUILD_RUSTC_WRAPPER", "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER"].iter().filter_map(|n| var(n)).collect();
    let files = dir.ancestors().map(|d| d.join(".cargo")).chain(cargo_home(vars)).flat_map(|d| [d.join("config.toml"), d.join("config")]);
    for text in files.filter_map(|f| std::fs::read_to_string(f).ok()) {
        let named = text.lines().filter_map(|l| l.split_once('=')).filter(|(k, _)| k.trim().trim_matches('"').ends_with("-wrapper"));
        out.extend(named.map(|(_, v)| v.trim().trim_matches(['"', '\'']).to_owned()));
    }
    out.retain(|w| !w.is_empty());
    out.sort();
    out.dedup();
    out
}

fn is_lib(m: &Json) -> bool {
    m["target"]["kind"].as_array().into_iter().flatten().any(|k| k.as_str().is_some_and(|k| k.ends_with("lib")))
}

fn messages(o: &Output) -> Vec<Json> {
    String::from_utf8_lossy(&o.stdout).lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
}

/// The names that `contract!` exports, found in the compiled library.
fn contracts_in(lib: &[u8]) -> Vec<String> {
    const MARK: &[u8] = b"holdsup!";
    let mut out: Vec<String> = vec![];
    for i in (0..lib.len().saturating_sub(MARK.len())).filter(|i| lib[*i..].starts_with(MARK)) {
        let rest = &lib[i + MARK.len()..];
        // `a::r#match` is a name too.
        let end = rest.iter().position(|b| !(b.is_ascii_alphanumeric() || b"_:#".contains(b) || *b >= 0x80)).unwrap_or(rest.len());
        if rest.get(end) == Some(&b'!') && end > 0 {
            out.extend(String::from_utf8(lib[i..i + MARK.len() + end + 1].to_vec()));
        }
    }
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_exported_names() {
        let lib = b"\0holdsup!a::b::f!\0.text.holdsup!a::b::f!\0holdsup!{} \"holdsup!\"holdsup!a::g!xholdsup!a::r#match!";
        assert_eq!(contracts_in(lib), ["holdsup!a::b::f!", "holdsup!a::g!", "holdsup!a::r#match!"]);
    }
}
