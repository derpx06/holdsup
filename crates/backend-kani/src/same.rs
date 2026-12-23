//! Whether Kani proves something about the code that runs, and not about other code.
//!
//! Code can find out who compiles it: with `cfg(kani)`, a variable, a build script, a macro that runs while it is compiled. Searching
//! for words does not find all of that. So `rustc.sh` notes how Cargo calls the compiler, once for Kani, once for the runs of the real
//! code and once for a release build without holdsup. Each build has to consist of the same crates. Then the same compiler expands
//! every crate with the settings of each. That resolves all macros and conditions, and the results have to be the same.
//!
//! Kani also has a compiler of its own, which is newer. So the user's compiler and Kani's both say how they read each function that a
//! proof gets to, see `differences` in `mir.rs`.
//!
//! Code can also find out while it runs. Kani's memory has other addresses than real memory, and it skips the code behind `println!`.
//! That shows in the MIR too.

use crate::cargo::{Package, real};
use crate::tested::{Built, Vars};
use crate::mir::{OWN, address, asks_about_overflow, changes, differences, is_basic, is_plain, orders_bools, parameters, reached, with_std, words};
use std::cell::OnceCell;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;

const ADDRESS: &str = "looks at an address in memory, and those are different in Kani";
const DIFFERENT: &str = "so the code that runs later may not be the code that was checked";

/// One call of the compiler, as `rustc.sh` wrote it down.
#[derive(Clone)]
struct Call {
    dir: PathBuf,
    program: String,
    args: Vec<Arg>,
    env: Vec<(String, String)>,
    /// The compiler's own list of what it read.
    notes: PathBuf,
}

/// `--cfg x`, `--cfg=x`, `-C x` or `-Cx`, or a word of its own.
#[derive(Clone, PartialEq)]
struct Arg {
    key: String,
    value: String,
}

impl Arg {
    /// Whether it can change what the code means.
    fn is_setting(&self) -> bool {
        const CODEGEN: &[&str] = &["panic", "overflow-checks", "debug-assertions", "opt-level", "target-cpu", "target-feature"];
        ["--cfg", "--edition", "--target", "--remap-path-prefix", "-O"].contains(&&*self.key) || (self.key == "-C" && CODEGEN.contains(&self.name()))
    }

    /// Whether it says nothing about what the code means. For all that is neither this nor a setting, nobody knows.
    fn is_harmless(&self) -> bool {
        const OTHER: &[&str] = &[
            "--allow", "--cap-lints", "--check-cfg", "--color", "--crate-name", "--crate-type", "--deny", "--diagnostic-width", "--emit", "--error-format", "--extern",
            "--forbid", "--force-warn", "--json", "--out-dir", "--test", "--verbose", "--warn", "-A", "-D", "-F", "-L", "-W", "-g", "-l", "-v",
        ];
        const CODEGEN: &[&str] = &[
            "ar", "codegen-units", "collapse-macro-debuginfo", "debuginfo", "default-linker-libraries", "dwarf-version", "embed-bitcode", "extra-filename", "force-frame-pointers", "force-unwind-tables",
            "incremental", "inline-threshold", "instrument-coverage", "linker", "linker-flavor", "linker-plugin-lto", "lto", "metadata", "no-prepopulate-passes", "no-redzone", "no-vectorize-loops",
            "no-vectorize-slp", "prefer-dynamic", "profile-generate", "profile-use", "relocation-model", "relro-level", "rpath", "save-temps", "split-debuginfo", "strip", "symbol-mangling-version",
        ];
        // The linker can also take other functions than the code names.
        const LINKER: &[&str] = &["-fuse-ld=", "-pthread", "-Wl,-rpath", "-Wl,-z", "-Wl,-O", "-Wl,--as-needed", "-Wl,--build-id", "-Wl,--gc-sections", "-Wl,--icf"];
        let of_linker = || self.value.split_once('=').is_some_and(|(_, v)| v.split_whitespace().all(|v| LINKER.iter().any(|l| v.starts_with(l))));
        OTHER.contains(&&*self.key) || self.is_source() || (self.key == "-C" && (CODEGEN.contains(&self.name()) || (self.name().starts_with("link-arg") && of_linker())))
    }

    /// The first file of the crate.
    fn is_source(&self) -> bool {
        self.value.is_empty() && self.key.ends_with(".rs") && !self.key.starts_with('-')
    }

    /// `opt-level` in `-C opt-level=3`.
    fn name(&self) -> &str {
        self.value.split('=').next().unwrap_or("")
    }
}

/// Reads the words of a command.
fn args(mut words: impl Iterator<Item = String>) -> Option<Vec<Arg>> {
    let mut args = vec![];
    while let Some(w) = words.next() {
        const WITH_VALUE: &[&str] = &[
            "--allow", "--cap-lints", "--cfg", "--check-cfg", "--codegen", "--color", "--crate-name", "--crate-type", "--deny", "--diagnostic-width", "--edition", "--emit", "--error-format", "--extern",
            "--forbid", "--force-warn", "--json", "--out-dir", "--remap-path-prefix", "--sysroot", "--target", "--warn",
        ];
        let short = w.len() >= 2 && w.is_char_boundary(2) && ["-C", "-L", "-Z", "-A", "-W", "-D", "-F", "-l"].contains(&&w[..2]);
        let (key, value) = if WITH_VALUE.contains(&&*w) || (short && w.len() == 2) {
            (w, words.next()?)
        } else if short {
            (w[..2].to_owned(), w[2..].to_owned())
        } else {
            match w.split_once('=') {
                Some((k, v)) if WITH_VALUE.contains(&k) => (k.to_owned(), v.to_owned()),
                _ => (w, String::new()),
            }
        };
        args.push(Arg { key: if key == "--codegen" { "-C".into() } else { key }, value });
    }
    Some(args)
}

impl Call {
    /// `made` is a file that the call made.
    fn of(made: &Path) -> Option<Self> {
        let text = std::fs::read_to_string(made.with_extension("args")).ok()?;
        let mut words = text.lines().map(str::to_owned);
        let (dir, program) = (words.next()?.into(), words.next()?);
        let args = args(words)?;
        let env = std::fs::read(made.with_extension("env")).ok()?;
        let notes = made.file_stem()?.to_str()?;
        let notes = made.with_file_name(format!("{}.d", notes.strip_prefix("lib").unwrap_or(notes)));
        let env = env.split(|b| *b == 0).filter_map(|v| std::str::from_utf8(v).ok()?.split_once('=')).map(|(k, v)| (k.to_owned(), v.to_owned())).collect();
        Some(Call { dir, program, args, env, notes })
    }

    /// The same call as Cargo made it for the user's tests.
    fn as_tested(&self, b: &Built, vars: &Vars) -> Option<Self> {
        let source = self.args.iter().filter(|a| !a.is_setting()).map(|a| if a.is_source() { Arg { key: b.source.clone(), value: String::new() } } else { a.clone() });
        let settings = args(b.settings.iter().chain(&b.flags).cloned())?;
        // Cargo tells the compiler about the package. The rest is what Cargo itself got.
        let package = self.env.iter().filter(|(k, _)| k.starts_with("CARGO_PKG_") || k.starts_with("CARGO_MANIFEST_") || k.starts_with("CARGO_CRATE_")).cloned();
        let given = vars.iter().filter_map(|(k, v)| Some((k.to_str()?.to_owned(), v.to_str()?.to_owned())));
        Some(Call { dir: b.dir.clone(), program: self.program.clone(), args: source.chain(settings).collect(), env: given.chain(package).chain(b.vars.iter().cloned()).collect(), notes: b.notes.clone() })
    }

    /// The same call with more features.
    fn with_features(&self, more: &[String]) -> Self {
        let mut c = self.clone();
        c.args.extend(more.iter().map(|f| Arg { key: "--cfg".into(), value: format!("feature={f:?}") }));
        c
    }

    /// An option that nobody knows anything about here.
    fn unknown_option(&self) -> Option<String> {
        self.args.iter().find(|a| !a.is_setting() && !a.is_harmless()).map(|a| format!("{} {}", a.key, a.value).trim_end().to_owned())
    }

    /// A variable from this list that the code reads while it is compiled.
    fn reads(&self, names: &[String]) -> Option<String> {
        let text = std::fs::read_to_string(&self.notes).ok()?;
        let read = text.lines().filter_map(|l| l.strip_prefix("# env-dep:")).map(|l| l.split('=').next().unwrap_or(l));
        read.into_iter().find(|n| names.iter().any(|o| o == n)).map(str::to_owned)
    }

    /// The settings that say which code is compiled, without what every build has another value for.
    fn choices(&self) -> Vec<(&str, &str)> {
        let same = |a: &&Arg| a.is_setting() && !(a.key == "-O" || a.key == "-C" && ["opt-level", "overflow-checks"].contains(&a.name()));
        let on = |a: &Arg| a.key == "-C" && ["debug-assertions=on", "debug-assertions=yes", "debug-assertions=true", "debug-assertions=y", "debug-assertions"].contains(&&*a.value);
        let mut out: Vec<(&str, &str)> = self.args.iter().filter(same).filter(|a| a.name() != "debug-assertions" && a.value != "feature=\"holdsup\"").map(|a| (&*a.key, &*a.value)).collect();
        // Without the option, it depends on whether the code is optimized. The last one counts.
        let optimized = self.args.iter().rfind(|a| a.key == "-O" || a.name() == "opt-level").is_some_and(|a| a.key == "-O" || a.value != "opt-level=0");
        if self.args.iter().rfind(|a| a.key == "-C" && a.name() == "debug-assertions").map_or(!optimized, on) {
            out.push(("-C", "debug-assertions"));
        }
        out.sort();
        out.dedup();
        out
    }

    fn values<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a str> {
        self.args.iter().filter(move |a| a.key == key).map(|a| a.value.as_str())
    }

    fn name(&self) -> &str {
        self.values("--crate-name").next().unwrap_or("")
    }

    fn source(&self) -> PathBuf {
        real(&self.dir.join(self.args.iter().find(|a| a.is_source()).map_or("", |a| &a.key)))
    }

    /// The other crates that it uses, by name. The ones that Kani adds have no counterpart.
    fn uses(&self) -> BTreeMap<String, PathBuf> {
        let named = self.values("--extern").filter_map(|e| e.split_once('='));
        named.map(|(n, p)| (n.rsplit(':').next().unwrap_or(n).to_owned(), PathBuf::from(p))).filter(|(n, _)| n != "std").collect()
    }

    /// Which crate this is, and how it was asked for.
    fn identity(&self) -> (PathBuf, Vec<&str>, Vec<&str>) {
        let mut features: Vec<&str> = self.values("--cfg").filter_map(|c| c.strip_prefix("feature=")).filter(|f| *f != "\"holdsup\"").collect();
        features.sort();
        (self.source(), ["CARGO_PKG_NAME", "CARGO_PKG_VERSION", "CARGO_MANIFEST_DIR"].iter().filter_map(|v| self.var(v)).collect(), features)
    }

    /// What the compiler that was called makes of the crate, in MIR.
    fn mir(&self, scratch: &Path) -> Option<String> {
        const OUTPUT: &[&str] = &["--emit", "--out-dir", "--json", "--error-format"];
        let mut c = Command::new(&self.program);
        for a in self.args.iter().filter(|a| !OUTPUT.contains(&&*a.key) && !a.value.starts_with("incremental=")) {
            c.arg(&a.key);
            if !a.value.is_empty() {
                c.arg(&a.value);
            }
        }
        // Like Kani: without the code that cleans up after a panic, and with full names. The compiler's own checks of addresses are not
        // the user's.
        c.args(["-Zunpretty=mir", "-Zmir-opt-level=0", "-Cpanic=abort", "-Ztrim-diagnostic-paths=no", "-Zmir-enable-passes=-RemoveStorageMarkers,-CheckAlignment,-CheckNull,-CheckEnums"]);
        c.arg("--out-dir").arg(scratch).env_clear().envs(self.env.iter().map(|(k, v)| (k, v))).env("RUSTC_BOOTSTRAP", "1");
        let o = c.current_dir(&self.dir).output().ok()?;
        o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
    }

    /// This crate, with the same other crates, but with the settings of another call. Overflow always counts as a failure in a proof.
    fn like(&self, like: &Call) -> Self {
        let own = self.args.iter().filter(|a| !a.is_setting() && !a.is_source());
        let checked = Arg { key: "-C".into(), value: "overflow-checks=on".into() };
        let args = own.chain(like.args.iter().filter(|a| a.is_setting() || a.is_source())).cloned().chain([checked]).collect();
        Call { program: self.program.clone(), args, ..like.clone() }
    }

    fn var(&self, name: &str) -> Option<&str> {
        self.env.iter().find(|v| v.0 == name).map(|v| v.1.as_str())
    }

    /// Shows a crate that Kani compiled as it is with the settings of another call.
    fn show(&self, how: &str, like: &Call, scratch: &Path) -> Option<String> {
        // Kani's own compiler switches on `cfg(kani)` without being asked. This is the one that it is made from.
        let mut c = Command::new(Path::new(&self.program).ancestors().nth(2)?.join("toolchain/bin/rustc"));
        const OUTPUT: &[&str] = &["--emit", "--out-dir", "--json", "--error-format", "--kani-compiler"];
        let own = self.args.iter().filter(|a| !a.is_setting() && !a.is_source() && !OUTPUT.contains(&&*a.key) && !["incremental=", "llvm-args="].iter().any(|v| a.value.starts_with(v)));
        for a in own.chain(like.args.iter().filter(|a| a.is_setting() || a.is_source())) {
            c.arg(&a.key);
            if !a.value.is_empty() {
                c.arg(&a.value);
            }
        }
        // The compiler's own checks of addresses are not the user's.
        c.arg("--out-dir").arg(scratch).arg(format!("-Zunpretty={how}")).arg("-Zmir-enable-passes=-RemoveStorageMarkers,-CheckAlignment,-CheckNull,-CheckEnums");
        c.env_clear().envs(like.env.iter().map(|(k, v)| (k, v))).envs(["LD_LIBRARY_PATH", "DYLD_LIBRARY_PATH", "DYLD_FALLBACK_LIBRARY_PATH"].iter().filter_map(|k| Some((*k, self.var(k)?))));
        let o = c.current_dir(&like.dir).output().ok()?;
        o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
    }
}

/// One crate that is part of the checked code.
struct Seen {
    name: String,
    /// Its code is here, and not in a registry.
    local: bool,
    kani: Call,
    normal: Call,
    /// Other ways in which the user builds it, each with its name. Every function that a proof gets to has to be the same there.
    others: Vec<(String, Call)>,
    /// Why a proof about it says nothing about the real code.
    differs: Option<String>,
    tells: OnceCell<Vec<Tell>>,
    /// Functions that print something. Kani leaves that out.
    prints: OnceCell<Vec<String>>,
}

/// A function that does something that comes out differently in Kani.
#[derive(Debug)]
struct Tell {
    function: String,
    what: String,
}

pub struct Crates {
    all: Vec<Seen>,
    scratch: PathBuf,
    /// The names of all `union`s. They show the same memory as different types.
    unions: Vec<String>,
    /// See `taken`. Also the crates that the code uses, which can have any name.
    names: Vec<String>,
    /// Other names of the standard library, each with the crate that uses it: `extern crate core as other;`
    aliases: Vec<(String, String)>,
    /// What a proof must not depend on, wherever it gets.
    everywhere: Option<String>,
    /// Functions that the code gives to the linker under these names.
    pub exports: Vec<String>,
    /// Paths of the modules that contracts made.
    contracts: Vec<String>,
    /// The code asks whether this is a debug build.
    pub debug: bool,
    /// Crates that only run while others are compiled, with features that Kani's build doesn't have.
    pub more_features: Vec<String>,
}

const TESTS: &str = "in the build of these tests";
const PLAIN: &str = "in a build with `cargo build`";

impl Crates {
    /// The first four are files that belong to the user's crate in the builds. `plain` is what `cargo build` makes, unless this check is
    /// for tests. Then what Cargo built for them counts.
    pub fn compare(p: &Package, kani: &Path, normal: &Path, release: &Path, plain: Option<PathBuf>) -> Result<Self, String> {
        let mut c = Crates {
            all: vec![], scratch: p.target.join("scratch"), unions: vec![], names: vec![], aliases: vec![], everywhere: None, exports: vec![], contracts: p.contracts.clone(), debug: false, more_features: vec![],
        };
        let _ = std::fs::create_dir_all(&c.scratch);
        // The builds without holdsup.
        let real: Vec<PathBuf> = std::iter::once(release.to_owned()).chain(plain).collect();
        let mut todo = vec![(kani.to_owned(), normal.to_owned(), real)];
        let (mut done, mut known) = (vec![], vec![]);
        while let Some((k, n, real)) = todo.pop() {
            if done.contains(&k) {
                continue;
            }
            done.push(k.clone());
            let read = |f: &Path| Call::of(f).ok_or_else(|| format!("can't find how {} was compiled. Deleting the folder {} can help", f.display(), p.target.display()));
            let (kc, nc) = (read(&k)?, read(&n)?);
            if [&k, &n].into_iter().chain(&real).any(|f| !p.is_new(kc.var("CARGO_PKG_NAME").unwrap_or(""), f)) {
                return Err(format!("Cargo didn't compile `{}` again, so this could be about older code. Deleting the folder {} can help", kc.name(), p.target.display()));
            }
            if p.is_holdsup(&kc.source()) && p.is_holdsup(&nc.source()) {
                continue;
            }
            let mut calls = real.iter().map(|f| read(f)).collect::<Result<Vec<_>, _>>()?;
            if calls.iter().chain([&nc]).any(|c| c.identity() != kc.identity()) {
                return Err(format!("Kani's build has another version of the crate `{}` than a normal build, {DIFFERENT}", kc.name()));
            }
            let mut others = (nc.uses(), calls.iter().map(Call::uses).collect::<Vec<_>>());
            c.names.extend(kc.uses().into_keys().filter(|n| n != "holdsup"));
            for (name, k) in kc.uses() {
                let ours = Call::of(&k).is_some_and(|c| p.is_holdsup(&c.source()));
                let n = others.0.remove(&name).ok_or_else(|| format!("only Kani's build uses the crate `{name}`, {DIFFERENT}"))?;
                // Only the user's crate uses holdsup, and not without the feature.
                let each = others.1.iter_mut().map(|o| if ours { Some(n.clone()) } else { o.remove(&name) }).collect::<Option<_>>();
                todo.push((k, n, each.ok_or_else(|| format!("a build without holdsup doesn't use the crate `{name}`, {DIFFERENT}"))?));
            }
            if let Some(name) = others.0.keys().chain(others.1.iter().flat_map(|o| o.keys())).next() {
                return Err(format!("Kani's build doesn't use the crate `{name}`, {DIFFERENT}"));
            }
            let home = kc.var("CARGO_MANIFEST_DIR").unwrap_or("").to_owned();
            let local = p.is_local(Path::new(&home));
            let id = format!("{} v{}", kc.var("CARGO_PKG_NAME").unwrap_or(""), kc.var("CARGO_PKG_VERSION").unwrap_or(""));
            // A copy without its features would leave out what these make of the build script or the macros.
            let more = p.more.get(&id).filter(|_| !kc.values("--cfg").any(|c| c == "kani") || p.scripted.contains(&id));
            if let Some(more) = more {
                c.runs_with(&id, more, local)?;
            }
            known.push(id.clone());
            let release = calls.remove(0);
            let mut exact: Vec<(String, Call)> = calls.into_iter().map(|c| (PLAIN.to_owned(), c)).collect();
            if let Some(builds) = p.tested(Path::new(&home)) {
                if builds.is_empty() {
                    return Err(format!("these tests don't use this version of the crate `{}`, {DIFFERENT}", kc.name()));
                }
                for b in builds {
                    if let Some(f) = Some(b).filter(|_| local).and_then(|b| b.changed(&p.target.join("files-"))) {
                        return Err(format!("these tests were built from another version of {}, and Cargo doesn't notice because the date of the file is an old one. Run `touch` on it, and then the tests again", f.display()));
                    }
                    exact.push((TESTS.to_owned(), nc.as_tested(b, p.vars()).ok_or("can't read the options that these tests were compiled with")?));
                }
            }
            for call in exact.iter().map(|e| &e.1).chain([&nc, &release]) {
                if let Some(o) = call.unknown_option() {
                    return Err(format!("`{}` is compiled with `{o}`, and holdsup doesn't know what that does", kc.name()));
                }
                if let Some(v) = call.reads(&p.withheld) {
                    return Err(format!("`{}` uses the variable `{v}` while it is compiled. Its name looks like a secret, so holdsup doesn't pass it on, {DIFFERENT}", kc.name()));
                }
            }
            if kc.values("--crate-type").any(|t| t == "proc-macro") || !kc.values("--cfg").any(|c| c == "kani") {
                // It runs while the code is compiled. Nearly every macro uses `proc_macro2`, which looks for a nightly Rust to say more
                // exactly where a mistake is.
                if let Some(why) = c.differs(&kc, &nc).filter(|_| local || kc.name() != "proc_macro2") {
                    return Err(why);
                }
                let choices = |c: &Call| c.choices().into_iter().filter(|(_, v)| *v != "debug-assertions").map(|(k, v)| (k.to_owned(), v.to_owned())).collect::<Vec<_>>();
                for (how, e) in exact.iter().filter(|(_, e)| choices(e) != choices(&nc)) {
                    if local || kc.values("--crate-type").any(|t| t == "proc-macro") {
                        return Err(format!("the macros in `{}` have other settings {how}, {DIFFERENT}", kc.name()));
                    }
                    let own = choices(&nc);
                    let new: Vec<String> = choices(e).into_iter().filter(|c| !own.contains(c)).map(|c| c.1).collect();
                    c.more_features.push(format!("`{}` ({})", kc.name(), new.join(", ")));
                }
                continue;
            }
            let mut seen = Seen { name: kc.name().to_owned(), local, others: vec![], differs: c.differs(&kc, &nc), tells: OnceCell::new(), prints: OnceCell::new(), kani: kc, normal: nc };
            c.against(&mut seen, &release, exact);
            if let Some(more) = p.more.get(&id) {
                let call = seen.normal.with_features(more);
                seen.others.push((format!("when the whole workspace is built, because another part of it asks for the feature {}", more.join(", ")), call));
            }
            c.all.push(seen);
        }
        // The rest are the crates that build scripts use.
        for (id, more) in p.more.iter().filter(|(id, _)| !known.contains(id)) {
            c.runs_with(id, more, p.mine.contains(id))?;
        }
        Ok(c)
    }

    /// Something that runs while the code is compiled gets more features in a build of the whole workspace, and nobody made that build.
    fn runs_with(&mut self, id: &str, more: &[String], local: bool) -> Result<(), String> {
        let more = more.join(", ");
        if local {
            return Err(format!("another part of the workspace asks for the feature {more} of `{id}`, which has code that runs while this crate is compiled. A build of the whole workspace can make other code of it, {DIFFERENT}. Ask for the same feature here"));
        }
        self.more_features.push(format!("`{id}` ({more})"));
        Ok(())
    }

    /// Whether Kani saw the same code as the build that the real runs use.
    fn differs(&mut self, kani: &Call, normal: &Call) -> Option<String> {
        let name = kani.name();
        let expand = |like: &Call| kani.show("expanded", like, &self.scratch);
        let (Some(k), Some(n)) = (expand(kani), expand(normal)) else { return Some(format!("can't expand the code of `{name}` to compare it with what Kani saw")) };
        let unions = k.lines().filter_map(|l| Some(l.trim_start().split_once("union ").filter(|(before, _)| before.is_empty() || before.starts_with("pub"))?.1));
        self.unions.extend(unions.map(|u| words(u).next().unwrap_or("").to_owned()));
        self.names.extend(taken(&k));
        self.aliases.extend(k.lines().filter_map(|l| l.strip_prefix("extern crate ")?.strip_suffix(';')?.split_once(" as ")).filter(|(n, _)| ["std", "core", "alloc"].contains(n)).map(|(_, a)| (name.to_owned(), a.to_owned())));
        if let Some(l) = first_difference(&k, &n) {
            return Some(format!("`{name}` is other code for Kani than in a normal build (`{l}`), {DIFFERENT}"));
        }
        // The attribute makes these functions, and is gone then.
        if k.contains("fn __rust_alloc(") || k.contains("#[global_allocator]") {
            self.everywhere.get_or_insert(format!("`{name}` has a `#[global_allocator]`, and Kani uses its own memory instead"));
        }
        if k.contains("global_asm!(") {
            self.everywhere.get_or_insert(format!("`{name}` has a `global_asm!`, and Kani skips that"));
        }
        self.exports.extend(exports(&k));
        None
    }

    /// Compares the code with the builds that the user really makes. Only a release build may differ, and only as a release build does.
    fn against(&mut self, seen: &mut Seen, release: &Call, exact: Vec<(String, Call)>) {
        if seen.differs.is_some() {
            return;
        }
        let own = seen.normal.choices();
        if !seen.local {
            // The same code with the same settings.
            seen.others.extend(exact.into_iter().filter(|(_, e)| e.choices() != own));
            return;
        }
        let name = &seen.name;
        let expand = |like: &Call| seen.kani.show("expanded", like, &self.scratch);
        let n = expand(&seen.normal).unwrap_or_default();
        let (n, proofs) = without_proofs(&n, &self.contracts);
        if let Some(l) = changes_types(&proofs) {
            seen.differs = Some(format!("a proof file has an `impl` that can change what the real code does (`{l}`), {DIFFERENT}. Move it out of the proof file"));
            return;
        }
        for (how, e) in exact {
            // `cargo test --all-features` has the contracts too.
            match expand(&e).map(|e| without_proofs(&e, &self.contracts).0) {
                Some(e) if e == n => {}
                // Then each function is compared, see `look`.
                Some(_) if e.choices() != own => seen.others.push((how, e)),
                Some(e) => return seen.differs = Some(format!("`{name}` is other code {how} (`{}`), {DIFFERENT}", first_difference(&e, &n).unwrap_or_default())),
                None => return seen.differs = Some(format!("can't expand the code of `{name}` as {how}")),
            }
        }
        let Some(r) = expand(release) else { return seen.differs = Some(format!("can't expand the code of `{name}` as in a release build")) };
        if n != r {
            // Is it only because of `debug_assertions`?
            let is_debug = |a: &&Arg| a.key == "-C" && ["debug-assertions", "opt-level", "overflow-checks"].contains(&a.name());
            let args = release.args.iter().filter(|a| !is_debug(a)).chain(seen.normal.args.iter().filter(is_debug)).cloned().collect();
            let as_debug = expand(&Call { args, ..release.clone() });
            if let Some(l) = first_difference(&as_debug.unwrap_or_default(), &n) {
                seen.differs = Some(format!("`{name}` is other code in a release build than in the build for the proof, which has the feature `holdsup` and none of your compiler flags (`{l}`), {DIFFERENT}"));
                return;
            }
            self.debug = true;
        }
    }

    /// Why a proof can't count. `program` is what Kani made of the code, and `mir` the same in the compiler's notation. A crate from
    /// elsewhere only matters if the proof gets there.
    pub fn objection(&self, program: &str, mir: &str) -> Option<String> {
        let all = reached(mir);
        let gets_there = self.all.iter().filter(|c| c.local || program.contains(&format!("{}{}", c.name.len(), c.name)));
        let mut each = gets_there.filter_map(|c| {
            // A contract is only in its own proof. Others can have a function with the same name.
            let gets_to = |f: &String| if self.contracts.contains(f) { is_from(program, f) } else { reaches(program, &c.name, f) };
            let tell = || c.tells.get_or_init(|| self.look(c)).iter().find(|t| gets_to(&t.function)).map(|t| format!("`{}::{}` {}", c.name, t.function, t.what));
            c.differs.clone().or_else(tell)
        });
        self.everywhere.clone().or_else(|| each.next()).or_else(|| all.is_empty().then(|| format!("can't read what Kani made of this code. Deleting the folder {} can help", self.scratch.with_file_name("kani").display())))
    }

    /// Whether this proof gets to something that prints. Only known after `objection`.
    pub fn prints(&self, program: &str) -> bool {
        self.all.iter().any(|c| c.prints.get().into_iter().flatten().any(|f| reaches(program, &c.name, f)))
    }

    /// Everything in one crate that a proof must not get to.
    fn look(&self, c: &Seen) -> Vec<Tell> {
        let all = |what: &str| vec![Tell { function: String::new(), what: what.into() }];
        let aliases: Vec<&str> = self.aliases.iter().filter(|(krate, _)| *krate == c.name).map(|(_, a)| a.as_str()).collect();
        let mir = |call: &Call| call.mir(&self.scratch).map(|m| if aliases.is_empty() { m } else { with_std(&m, &aliases) });
        let (Some(real), Some(kani)) = (mir(&c.normal), mir(&c.kani)) else { return all("can't be compared between your version of Rust and Kani's") };
        let _ = c.prints.set(printers(&real));
        // Kani and the real runs start a contract in different ways.
        let in_contract = |f: &str| self.contracts.iter().find(|m| f.strip_prefix(m.as_str()).is_some_and(|r| r.starts_with("::"))).cloned();
        let tell = |why: &str, d: Vec<(String, String)>| d.into_iter().map(|(function, d)| Tell { function, what: format!("{why} ({d}), {DIFFERENT}") }).collect::<Vec<_>>();
        let mut out = tell("is other code for Kani's version of Rust than for yours", differences(&real, &kani, &self.names, &in_contract));
        // The other builds have no proof files. A module of the user's own can have such a name too.
        let in_proof = |f: &str| self.contracts.iter().filter_map(|c| c.rsplit_once("::")).any(|(m, _)| f.strip_prefix(m).is_some_and(|r| r.starts_with("::")));
        for (how, other) in &c.others {
            let like = c.normal.like(other);
            let types = |like: &Call| c.kani.show("expanded", like, &self.scratch).map(|t| types(&without_proofs(&t, &self.contracts).0));
            let (Some(m), Some(was), Some(is)) = (mir(&like), types(&c.normal), types(other)) else {
                out.extend(all(&format!("may be other code {how}, but can't be compiled alone with those settings")));
                continue;
            };
            // Nothing in a function says what a type consists of.
            if let Some((name, _)) = was.iter().find(|(name, t)| is.get(*name).is_some_and(|o| o != *t)) {
                out.extend(all(&format!("has another type `{name}` {how}, {DIFFERENT}")));
            }
            out.extend(tell(&format!("is other code {how}"), changes(&real, &m, &self.names, &in_proof)));
        }
        out.extend(tells(&kani, &self.unions));
        out
    }
}

/// The functions that call `println!`, `eprintln!` and the like.
fn printers(mir: &str) -> Vec<String> {
    let (mut out, mut function) = (vec![], "");
    for l in mir.lines() {
        if let Some(f) = l.strip_prefix("fn ") {
            function = f.split('(').next().unwrap_or("");
        } else if l.contains("::io::_print(") || l.contains("::io::_eprint(") {
            out.push(function.to_owned());
        }
    }
    out
}

/// What stands in modules that are named like a crate of the standard library, as `alloc::Width`, or only `alloc` if that isn't clear.
fn taken(code: &str) -> Vec<String> {
    let mut out = vec![];
    let mut lines = code.lines();
    while let Some(l) = lines.next() {
        // `extern crate shop as alloc;`
        if let Some((_, alias)) = l.strip_prefix("extern crate ").and_then(|l| l.trim_end_matches(';').split_once(" as ")).filter(|(n, _)| !OWN.contains(n)) {
            out.push(alias.to_owned());
        }
        let Some(name) = l.split_once("mod ").filter(|(before, _)| before.is_empty() || before.starts_with("pub")).and_then(|(_, m)| m.strip_suffix(" {")).filter(|m| OWN.contains(m)) else { continue };
        for l in lines.by_ref().take_while(|l| *l != "}") {
            match l.strip_prefix("    ").filter(|l| !l.starts_with([' ', '}', '#', '/'])) {
                Some(l) if l.contains('*') && l.contains("use ") => out.push(name.to_owned()),
                Some(l) => out.extend(words(l).map(|w| format!("{name}::{w}"))),
                None => {}
            }
        }
    }
    out
}

/// All types in expanded code by name, each with its attributes. Several can have the same name.
fn types(code: &str) -> BTreeMap<String, String> {
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    let (mut before, mut lines) = (String::new(), code.lines());
    while let Some(l) = lines.next() {
        let text = l.trim_start();
        if text.starts_with("#[") {
            before += text;
            continue;
        }
        let name = ["struct ", "enum ", "union ", "type "].iter().find_map(|k| text.split_once(k)).filter(|(b, _)| b.is_empty() || b.starts_with("pub"));
        if let Some(name) = name.and_then(|n| words(n.1).next()) {
            let t = out.entry(name.to_owned()).or_default();
            *t += &format!("{before}{text}\n");
            if !l.ends_with(';') && !l.ends_with('}') {
                let end = &l[..l.len() - text.len()];
                for l in lines.by_ref() {
                    *t += &format!("{}\n", l.trim());
                    if l.strip_prefix(end).is_some_and(|l| l.starts_with(['}', ')'])) {
                        break;
                    }
                }
            }
        }
        before.clear();
    }
    out
}

/// Whether anything that a proof gets to finds out that it runs in Kani, or can't be calculated there.
pub fn finds_out(program: &str, mir: &str) -> Option<String> {
    let all = reached(mir);
    let asks = asks_about_overflow(&all).map(|f| format!("`{f}` asks whether overflow is checked, and Kani gives another answer than a debug build"));
    let bools = || orders_bools(&all, program).map(|f| format!("`<`, `<=`, `>` or `>=` between two `bool`s, in `{f}`: it doesn't calculate that. `a.cmp(&b)` and `!a & b` work"));
    asks.or_else(|| address(&all, program).map(|(f, how)| format!("`{f}` {ADDRESS} ({how})"))).or_else(bools)
}

/// Whether this is the program for a contract, `it_proof::price`, which is `8it_proof5price` there. When in doubt, it is.
fn is_from(program: &str, contract: &str) -> bool {
    let is_usual = |m: &str| m.starts_with(|c: char| c.is_ascii_alphabetic()) && m.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    !contract.split("::").all(is_usual) || program.contains(&contract.split("::").map(|m| format!("{}{m}", m.len())).collect::<String>())
}

/// Whether a function is in Kani's program, where names look like `_RNvCs1234_4shop8discount`. When in doubt, it is.
fn reaches(program: &str, krate: &str, function: &str) -> bool {
    let name = function.split("::{").next().unwrap_or("").trim_end_matches("::promoted").rsplit("::").next().unwrap_or("");
    let usual = !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    let (krate, name) = (format!("{}{krate}", krate.len()), [format!("{}{name}", name.len()), format!("{}_{name}", name.len())]);
    // The crate comes first in a name, also where a later part refers back to it.
    let symbols = || program.split(|c: char| c != '_' && !c.is_ascii_alphanumeric()).filter(|w| w.starts_with("_R"));
    !usual || symbols().filter_map(|w| w.split_once(krate.as_str())).any(|(_, rest)| name.iter().any(|n| rest.contains(n.as_str())))
}

fn first_difference(a: &str, b: &str) -> Option<String> {
    if a == b {
        return None;
    }
    let (mut x, mut y) = (a.lines(), b.lines());
    loop {
        match (x.next(), y.next()) {
            (Some(l), Some(m)) if l == m => {}
            (l, m) => return Some(l.or(m).unwrap_or("the end").trim().chars().take(100).collect()),
        }
    }
}

/// The names that a crate gives to its functions for the linker, in expanded code. The attribute stands right before the function.
fn exports(code: &str) -> Vec<String> {
    let mut out = vec![];
    let mut lines = code.lines().map(str::trim);
    while let Some(l) = lines.next() {
        if !l.starts_with("#[") {
            continue;
        }
        if let Some((_, name)) = l.split_once("export_name") {
            out.push(name.split('"').nth(1).unwrap_or("").to_owned());
        } else if words(l).any(|w| w == "no_mangle") {
            let item = lines.clone().find(|l| !l.starts_with("#[") && !l.starts_with("//")).unwrap_or("");
            // `pub unsafe extern "C" fn floor(x: f64) -> f64 {` or `static mut errno: i32 = 0;`
            let name = item.split_once("fn ").or_else(|| item.split_once("static mut ")).or_else(|| item.split_once("static ")).map_or("", |i| i.1);
            out.push(words(name).next().unwrap_or("").to_owned());
        }
    }
    out
}

/// Expanded code without the modules that hold the contracts, which the release build doesn't have, and those modules.
fn without_proofs(code: &str, contracts: &[String]) -> (String, String) {
    let is_proof = |name: &str| name.ends_with("_proof") && contracts.iter().any(|c| c.split("::").any(|m| m == name));
    let (mut out, mut proofs): (Vec<&str>, Vec<&str>) = (vec![], vec![]);
    let mut lines = code.lines();
    while let Some(l) = lines.next() {
        let (indent, rest) = l.split_at(l.len() - l.trim_start().len());
        let words: Vec<&str> = rest.split_whitespace().collect();
        match words[..] {
            [.., "mod", name, "{"] if is_proof(name) => {
                while out.last().is_some_and(|l| l.trim_start().starts_with("#[path")) {
                    out.pop();
                }
                let end = format!("{indent}}}");
                proofs.extend(lines.by_ref().take_while(|l| *l != end));
            }
            [.., "mod", name, "{", "}"] | [.., "mod", name, "{}"] if is_proof(name) => {}
            _ => out.push(l),
        }
    }
    let text = |l: Vec<&str>| l.iter().map(|l| format!("{l}\n")).collect();
    (text(out), text(proofs))
}

/// An `impl` in a proof file that isn't derived for a type from there. With `Drop`, for example, the real code does something else.
fn changes_types(proofs: &str) -> Option<String> {
    let words = |l: &str| -> Vec<String> { words(l).map(str::to_owned).collect() };
    let mut before = "";
    let mut own: Vec<String> = vec![];
    for l in proofs.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let w = words(l);
        if let Some(i) = w.iter().position(|w| w == "struct" || w == "enum") {
            own.extend(w.get(i + 1).cloned());
        }
        if w.iter().find(|w| !["unsafe", "default"].contains(&w.as_str())).is_some_and(|w| w == "impl") {
            let derived = before == "#[automatically_derived]" && l.rsplit_once(" for ").is_some_and(|(_, t)| words(t).first().is_some_and(|t| own.contains(t)));
            if !derived || w.iter().any(|w| w == "Drop") {
                return Some(l.chars().take(100).collect());
            }
        }
        before = l;
    }
    None
}

/// What code does that comes out differently in Kani without a word about it.
fn tells(mir: &str, unions: &[String]) -> Vec<Tell> {
    const SHOWS: &str = "looks at memory as another type, which can show addresses, and those are different in Kani";
    let mut all: Vec<Tell> = vec![];
    let mut types: HashMap<&str, &str> = HashMap::new();
    let mut function = "";
    // `Arguments` that `format_args!` made, and whether something is printed that has code of its own.
    let (mut made, mut own_text): (Vec<&str>, Option<&str>) = (vec![], None);
    for line in mir.lines() {
        let l = line.trim_start();
        if line.starts_with(|c: char| !c.is_whitespace()) {
            if let (true, Some(t)) = (l.starts_with('}') && !made.is_empty(), own_text) {
                all.push(Tell { function: function.into(), what: format!("prints a `{t}`, and Kani skips the code that turns it into text") });
            }
            (types, made, own_text) = (parameters(l), vec![], None);
            function = l.strip_prefix("fn ").and_then(|f| f.split('(').next()).unwrap_or(l);
            continue;
        }
        let mut found = |what: &str| all.push(Tell { function: function.into(), what: what.into() });
        if !unions.is_empty() && words(l).any(|w| unions.iter().any(|u| u == w)) {
            found(SHOWS);
        }
        if let Some((name, t)) = l.strip_prefix("let ").and_then(|l| l.trim_start_matches("mut ").split_once(": ")) {
            types.insert(name, t.trim_end_matches(';'));
            continue;
        }
        let pointer = |t: &str| ["*const ", "*mut ", "NonNull<", "NonNull::<", "fn("].iter().any(|p| t.contains(p));
        let locals = || l.split(|c: char| c != '_' && !c.is_alphanumeric()).filter(|w| w.len() > 1 && w.starts_with('_') && w[1..].bytes().all(|b| b.is_ascii_digit()));
        let value = l.split_once(" = ").map_or("", |v| v.1);
        if value.contains("(PointerExposeProvenance)") {
            found(ADDRESS);
        }
        if let Some((from, to)) = value.strip_suffix("(Transmute);").and_then(|v| v.rsplit_once(" as ")) {
            let from = from.rsplit(' ').next().unwrap_or("");
            let from = types.get(from).copied().unwrap_or("");
            // The compiler does this in every `async fn`. The result is still a pointer.
            let is_async = from == "&mut std::task::Context<'_>" && to.trim() == "std::ptr::NonNull<std::task::Context<'_>>";
            if !(is_async || is_plain(from) && is_plain(to.trim())) {
                found("turns a value into another type with `transmute`, which can show addresses, and those are different in Kani");
            }
        }
        if value.contains("transmute_copy::<") {
            found(SHOWS);
        }
        // A pointer to one type becomes a pointer to another.
        let target = |t: &str| t.strip_prefix("*const ").or_else(|| t.strip_prefix("*mut ")).unwrap_or(t).to_owned();
        let of = |from: &str| match from.rsplit_once(": ") {
            Some((_, t)) => t.trim_end_matches(')').to_owned(),
            None => types.get(from.rsplit(' ').next().unwrap_or("")).map_or(String::new(), |t| (*t).to_owned()),
        };
        if let Some((from, to)) = value.strip_suffix(" (PtrToPtr);").and_then(|v| v.rsplit_once(" as ")) {
            let (from, to) = (target(&of(from)), target(to));
            if from.is_empty() || from != to && !(is_plain(&from) && is_plain(&to)) {
                found(SHOWS);
            }
        }
        if let Some((from, to)) = value.split_once(">::cast::<") {
            let (from, to) = (target(from.rsplit_once("impl ").or_else(|| from.rsplit_once("NonNull::<")).map_or("", |f| f.1)), to.split(">(").next().unwrap_or(""));
            if from != to && !(is_plain(&from) && is_plain(to)) {
                found(SHOWS);
            }
        }
        // Behind `dyn Debug`, for example, nothing shows any more that it is a pointer.
        if let Some((from, to)) = value.split_once(" (PointerCoercion(Unsize").and_then(|v| v.0.split_once(" as "))
            && to.contains("dyn ")
            && !to.contains("Fn")
            && pointer(&of(from))
        {
            found(ADDRESS);
        }
        // `print!` and `println!` make their text and then drop it. Everything else goes on to use it.
        let target = l.split(" = ").next().unwrap_or("");
        if value.starts_with("std::fmt::Arguments::<'_>::") || value.starts_with("core::fmt::Arguments::<'_>::") {
            made.push(target);
        } else {
            made.retain(|m| l.starts_with("Storage") || !locals().any(|w| w == *m));
        }
        if let Some((_, t)) = value.split_once("Argument::<'_>::new_").and_then(|(_, v)| v.split_once("::<")) {
            let t = t.rsplit_once(">(").map_or(t, |t| t.0);
            if !is_known_text(t) {
                own_text = Some(t);
            }
        }
    }
    all
}

/// Whether only the standard library turns this type into text.
fn is_known_text(t: &str) -> bool {
    let words = t.split(|c: char| c != '_' && c != ':' && !c.is_alphanumeric()).filter(|w| !w.is_empty());
    !t.contains("{") && words.into_iter().all(|w| is_basic(w) || ["str", "mut", "std::string::String", "std::option::Option", "std::vec::Vec", "std::result::Result"].contains(&w))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_the_program_of_a_contract() {
        let program = "/* _RNvNtNtCs1_4shop8it_proof5price5proof */ CALL _RNvCs1_4shop4size()";
        assert!(is_from(program, "it_proof::price") && !is_from(program, "it_proof::size") && is_from(program, "it_proof::größe"));
    }

    #[test]
    fn knows_names_in_the_program() {
        let program = "CALL x := _RNvNtCsab_4shop3net4send(1)\nCALL _RNvNtNtCscd_4core3ops5rangeCsab_4shop(2)\nCALL _RNvCsab_4shop5__put";
        assert!(reaches(program, "shop", "net::send") && reaches(program, "shop", "send::{closure#0}") && reaches(program, "shop", "__put"));
        assert!(!reaches(program, "shop", "range") && !reaches(program, "shop", "other"));
        assert!(reaches(program, "shop", "const X: u8 = {") && reaches(program, "shop", ""));
    }

    #[test]
    fn finds_what_prints() {
        assert_eq!(printers("fn a::f(_1: u8) -> u8 {\n    _2 = std::io::_print(move _3) -> [return: bb1];\n}\nfn g() {\n}\n"), ["a::f"]);
    }

    #[test]
    fn reads_types_of_parameters() {
        let cast = |t: &str| tells(&format!("fn f(_1: {t}) -> *const u8 {{\n        _0 = copy _1 as *const u8 (PtrToPtr);\n}}\n"), &[]).len();
        assert_eq!((cast("*const i8"), cast("*mut u8"), cast("*const *const u8"), cast("*const S")), (0, 0, 1, 1));
    }

    #[test]
    fn leaves_out_proof_modules() {
        let code = "mod a {\n    #[path = \"b_proof.rs\"]\n    mod b_proof {\n        fn f() {\n        }\n    }\n    fn g() {}\n}\nmod proof_b {\n}\n";
        assert_eq!(without_proofs(code, &["a::b_proof::f".into()]).0, "mod a {\n    fn g() {}\n}\nmod proof_b {\n}\n");
        // Only the ones with contracts.
        assert_eq!(without_proofs(code, &["other_proof::f".into()]).0, code);
    }

    #[test]
    fn finds_names_for_the_linker() {
        let code = "#[unsafe(no_mangle)]\npub extern \"C\" fn floor(x: f64) -> f64 {\n}\n    #[export_name = \"a b\"]\n    fn f() {}\n#[no_mangle]\n#[inline]\npub static mut errno: i32 = 0;\nfn no_mangle() {}\n";
        assert_eq!(exports(code), ["floor", "a b", "errno"]);
    }

    #[test]
    fn finds_types_and_modules() {
        let code = "extern crate std;\nextern crate shop as core;\n#[repr(C)]\npub struct S {\n    a: u8,\n}\nmod kani {\n    pub fn any() -> u32 {\n        other\n    }\n    enum E { A, }\n}\npub(crate) mod alloc {\n    pub use super::*;\n}\nstruct T(u8);\n";
        assert_eq!(types(code), [("E", "enum E { A, }\n"), ("S", "#[repr(C)]pub struct S {\na: u8,\n}\n"), ("T", "struct T(u8);\n")].map(|(n, t)| (n.to_owned(), t.to_owned())).into());
        let taken = taken(code);
        assert!(["core", "kani::any", "kani::E", "alloc"].iter().all(|t| taken.iter().any(|o| o == t)) && !taken.iter().any(|t| t == "kani" || t == "kani::other"));
    }

    #[test]
    fn knows_every_option() {
        let call = |text: &str| Call { dir: PathBuf::new(), program: String::new(), args: args(text.split(' ').map(str::to_owned)).unwrap(), env: vec![], notes: PathBuf::new() };
        let usual = "--crate-name shop --edition=2024 src/lib.rs --error-format=json --crate-type lib --emit=dep-info,metadata,link -C embed-bitcode=no -Cdebuginfo=2 --cfg feature=\"a\" --check-cfg cfg(docsrs,test) -C metadata=1 -C extra-filename=-1 --out-dir /x -L dependency=/x --extern a=/x/liba.rmeta -Clink-arg=-fuse-ld=mold --cap-lints allow";
        assert_eq!(call(usual).unknown_option(), None);
        for bad in ["-Zfoo", "-C llvm-args=x", "-Clink-arg=other.o", "--sysroot /x", "@file", "--new"] {
            assert!(call(&format!("{usual} {bad}")).unknown_option().is_some(), "{bad}");
        }
        assert!(call("--remap-path-prefix=src=/s").args[0].is_setting());
        let same = |a: &str, b: &str| call(a).choices() == call(b).choices();
        assert!(same("-C opt-level=0", "-Cdebug-assertions=on") && same("-Copt-level=3", "-O") && same("-O", "-Cdebug-assertions=off") && same("-Coverflow-checks=on", ""));
        assert!(!same("-O", "") && !same("-Cpanic=abort", "") && !same("-Ctarget-cpu=native", "") && !same("--cfg a", ""));
    }

    #[test]
    fn notices_new_behaviour_of_types() {
        for bad in ["impl Drop for S {}", "unsafe impl Send for S {}", "impl S {", "struct S;\nimpl Clone for S {", "#[automatically_derived]\nimpl Clone for super::S {", "struct S;\n#[automatically_derived]\nimpl Drop for S {"] {
            assert!(changes_types(bad).is_some(), "{bad}");
        }
        assert_eq!(changes_types("struct S {\n}\n#[automatically_derived]\nimpl ::core::clone::Clone for S {\nfn implied() {}"), None);
    }
}
