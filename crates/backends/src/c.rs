//! C and C++: the proof file is compiled twice, once for CBMC and once, with gcc's or clang's sanitizers, to run it.

use crate::decide::{Item, Job, Kind, Status, all, given, no_code, rule};
use crate::look::{self, LIBRARY, Look, Refused};
use crate::own::{Own, Read};
use crate::text::{tokens, unseen, user_lines};
use crate::tool::{Output, Stopped, on_path, prove, prover, run};
use crate::made::{self, Made};
use crate::{Problem, Settings, cpp, decide, places, relative};
use engine::inputs::numbers_in;
use engine::runner::{Program, Real, RunError, Runner, RunnerCommand};
use engine::{Report, Verdict};
use serde_json::Value as Json;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};
use vir::{Contract, Number, Refusal};

/// What to do if the second run doesn't work.
fn install(clang: &Path, work: &Path) -> String {
    let version = run(clang, &["-dumpversion".into()], work, COMPILE, 0).ok().and_then(|o| o.out.trim().split('.').next().filter(|v| v.parse::<u32>().is_ok()).map(str::to_owned));
    format!("It is in the package `libclang-rt-{}-dev` on Debian and Ubuntu, and in `compiler-rt` elsewhere", version.as_deref().unwrap_or("<version of clang>"))
}

/// Whether the second run of C code can work here, for `holdsup doctor`.
pub fn second_run() -> Result<String, String> {
    let dir = crate::tool::WorkDir::new().map_err(|e| format!("can't make a temporary folder: {e}"))?;
    let work = dir.0.as_path();
    let (code, program) = (work.join("second.c"), work.join("second"));
    std::fs::write(&code, "int main(void) { return 0; }\n").map_err(|e| e.to_string())?;
    let clang = on_path("clang").ok_or("`clang` is not installed")?;
    let args = ["-fsanitize=memory".into(), code.display().to_string(), "-o".into(), program.display().to_string()];
    let ran = |program: &Path, args: &[String]| match run(program, args, work, COMPILE, 0) {
        Ok(o) if o.code == Some(0) => Ok(()),
        Ok(o) => Err(o.err.lines().find(|l| !l.trim().is_empty()).unwrap_or("it failed").trim().to_owned()),
        Err(Stopped::Late) => Err("it did not finish".to_owned()),
        Err(Stopped::CantStart(e)) => Err(e),
    };
    ran(&clang, &args).and_then(|()| ran(&program, &[])).map(|()| "works".to_owned()).map_err(|why| format!("doesn't work: {why}. Without it, running C code shows fewer mistakes, and each proof says so. {}", install(&clang, work)))
}

/// The linked program, without and with CBMC's checks for variables that are read before they are written.
const PLAIN: &str = "plain.gb";
const TRACKED: &str = "tracked.gb";

/// How CBMC says that a number without a sign becomes one that is too large for its new type.
const CONVERSION: &str = "unsigned to signed type conversion in ";

const TOO_FAR: &str = "a pointer moves by a number that is too large, such as (size_t)-1";

const COMPILE: Duration = Duration::from_secs(120);

struct Unit {
    source: PathBuf,
    /// The preprocessed text of one file, still without a meaning for holdsup's names.
    user: PathBuf,
    /// Whether macros or texts in it make lines that look like the compiler's own.
    forged: bool,
    /// The same as CBMC and as the compiler get it.
    prove: PathBuf,
    run: PathBuf,
    /// The same for clang to list what is in it.
    look: PathBuf,
    /// The same for clang to run it. It preprocesses that itself, because it can't read all of what gcc makes of the system's headers.
    msan: Result<PathBuf, String>,
}

struct Build<'a> {
    file: &'a Path,
    s: &'a Settings<'a>,
    work: &'a Path,
    dir: PathBuf,
    /// holdsup's headers for this one check, and what the names in them start with.
    headers: PathBuf,
    key: String,
    cbmc: PathBuf,
    cc: PathBuf,
    /// clang or clang++, whose view of the code decides what CBMC may read.
    clang: PathBuf,
    cpp: bool,
    /// -I, -D, -U and -std, from the proof file.
    flags: Vec<String>,
    /// Whether the contract that is checked now divides floats.
    divides: AtomicBool,
}

/// The compilers and the options for a proof file, and the source files of its proof.
fn set_up<'a>(file: &'a Path, s: &'a Settings<'a>, work: &'a Path) -> Result<(Build<'a>, Vec<PathBuf>), String> {
    let cpp = file.extension().is_none_or(|e| e != "c");
    let (names, var): (&[&str], _) = if cpp { (&["clang++"], "CXX") } else { (&["gcc", "clang"], "CC") };
    let cc = std::env::var_os(var).map(PathBuf::from).filter(|c| !cpp || c.to_string_lossy().contains("clang")).or_else(|| names.iter().find_map(|n| on_path(n)));
    let cc = cc.ok_or_else(|| format!("{} is not installed. It is needed to run your code. Set {var} if it has another name", names.join(" or ")))?;
    let clang = if cpp { cc.clone() } else { on_path("clang").ok_or("clang is not installed. holdsup needs it to know what your code is made of, also if you use gcc")? };
    let (flags, mut sources) = options(file)?;
    sources.insert(0, file.to_owned());
    let dir = s.home.join("frontends/c");
    let (headers, key) = headers(&dir, work).map_err(|e| format!("can't set up its headers: {e}"))?;
    let b = Build { file, s, work, dir, headers, key, cbmc: if s.visit.is_some() { PathBuf::new() } else { prover("cbmc", s.home)? }, cc, clang, cpp, flags, divides: false.into() };
    Ok((b, sources))
}

/// What each contract of a proof file is made of. Nothing is run.
pub fn made(file: &Path, s: &Settings, work: &Path) -> Result<Made, String> {
    let (b, sources) = set_up(file, s, work)?;
    let mut views = Vec::new();
    for (i, f) in sources.into_iter().enumerate() {
        let u = b.preprocess(i, f)?;
        let hidden = unseen(&std::fs::read_to_string(&u.user).map_err(|e| e.to_string())?, s.root);
        if let Some(why) = hidden.map(|h| h.2).or_else(|| u.forged.then(|| "it has lines that look different when they are read again".into())) {
            return Err(why);
        }
        views.push(look::read(&b.clang, &u.look, &b.headers, &b.std(), s.root)?.map_err(|r| r.reason)?);
    }
    Ok(made::made(&views, &b.key, s.root))
}

pub fn check_file(file: &Path, s: &Settings, work: &Path) -> Result<Vec<Report>, Problem> {
    let fail = |m: String| Problem::at(file, s, m);
    let (b, sources) = set_up(file, s, work).map_err(fail)?;
    let cpp = b.cpp;

    let units = sources.into_iter().enumerate().map(|(i, f)| b.preprocess(i, f)).collect::<Result<Vec<_>, _>>().map_err(fail)?;
    let texts: Vec<String> = units.iter().map(|u| std::fs::read_to_string(&u.user)).collect::<Result<_, _>>().map_err(|e| fail(e.to_string()))?;
    // Lines that hide where they are from are refused later.
    let clear = units.iter().zip(&texts).all(|(u, t)| !u.forged && unseen(t, s.root).is_none());
    if let Some((f, _, why)) = b.own(|o| o.missing(&texts)).filter(|_| clear) {
        return Err(Problem::at(&s.root.join(f), s, why));
    }
    let mut runner = b.runner(&units).map_err(fail)?;
    let contracts = b.contracts(&mut runner).map_err(fail)?;
    let mut views = Vec::new();
    let refused = b.refused(&units, &mut views).map_err(fail)?;
    let named = views.iter().flat_map(look::Unit::defined).collect();
    let own = look::taken(&b.cc, &b.clang, &named, work).map_err(fail)?;
    let look = Look::new(&views, cpp, !b.flags.iter().any(|f| f.starts_with("-std=")), &b.key, &own);
    let refused = refused.or_else(|| look.disagree().map(|r| b.refusal(r)));
    let refused = match refused {
        Some(r) => Some(r),
        None => b.adapt(&units, &views, &look).map_err(fail)?.or_else(|| if s.visit.is_some() { None } else { b.link(&units).err() }),
    };
    let (refused, depends) = match refused {
        Some(r) => (Some(r), vec![]),
        None => match b.own(|o| o.compare(&units.iter().map(|u| u.source.clone()).collect::<Vec<_>>(), &look.declared())).map_err(fail)? {
            Ok(notes) => (None, notes),
            Err(r) => (Some(b.refusal(r)), vec![]),
        },
    };
    let numbers = numbers_in(&texts.iter().flat_map(|t| user_lines(t, &b.headers)).flat_map(|l| [l.text, "\n"]).collect::<String>());
    let mut out = Vec::new();
    for (mut c, seconds) in contracts {
        if let Some(visit) = s.visit {
            c.ensures = b.rules_in_text(&units[0], &c.label);
            let refused = refused.as_ref().map(|r| r.reason.clone()).or_else(|| look.contract(&c.label).err().map(|r| b.refusal(r).reason));
            visit(&c, &c.label, &mut Again { build: &b, runner: &mut runner, refused });
            continue;
        }
        let mut notes = match refused.as_ref().map_or_else(|| look.contract(&c.label).map_err(|r| b.refusal(r)), |r| Err(r.clone())) {
            Ok(notes) => {
                b.divides.store(notes.1, Relaxed);
                notes.0
            }
            Err(r) => {
                // Without asking CBMC, the names of the rules come from the text of the macros.
                c.ensures = b.rules_in_text(&units[0], &c.label);
                out.extend(refuse(&c, &r));
                continue;
            }
        };
        notes.extend(depends.clone());
        let limit = s.timeout.unwrap_or(Duration::from_secs(seconds));
        let mut reports = b.check(&look, &mut c, limit, &numbers, notes, &mut runner).map_err(fail)?;
        let told = units.iter().flat_map(|u| b.rules_in_text(u, &c.label)).count();
        if told > c.ensures.len() && reports.iter().any(|r| r.verdict == Verdict::Proven) {
            reports = all(&c, Verdict::Error, "the prover doesn't see all rules of this contract");
        }
        out.extend(reports);
    }
    Ok(out)
}

fn refuse(c: &Contract, r: &Refusal) -> Vec<Report> {
    // A mistake in the contract, not a limit of the prover
    let verdict = if r.reason == look::MISPLACED { Verdict::Error } else { Verdict::Unknown };
    let mut reports = all(c, verdict, &r.reason);
    if r.line > 0 {
        reports.iter_mut().for_each(|x| (x.file, x.line) = (r.file.clone(), r.line));
    }
    reports
}

/// Puts texts into what CBMC reads. Their places are those in the user's lines of `seen`, which differ only where holdsup's names stood.
fn insert(text: &str, seen: &str, new: &[look::Insertion], own: &Path) -> Result<String, (String, u32)> {
    let (to, from) = (user_lines(text, own), user_lines(seen, own));
    let mut out = text.to_owned();
    for look::Insertion { line, at, text: what, within } in new.iter().rev() {
        let l = &from[*line];
        let there = to.get(*line).filter(|t| to.len() == from.len() && t.line == l.line && t.file == l.file).ok_or((l.file.clone(), l.line))?;
        let same = l.text.bytes().zip(there.text.bytes()).take_while(|(a, b)| a == b).count();
        let same_end = l.text.bytes().rev().zip(there.text.bytes().rev()).take_while(|(a, b)| a == b).count();
        let at = match within {
            _ if *at <= same => *at,
            Some(w) => again(l.text, there.text, *w, *at).ok_or((l.file.clone(), l.line))?,
            // The brackets of a macro can look like the end of what the user wrote.
            None if l.text.len() - at <= same_end => there.text.len() - (l.text.len() - at),
            None => return Err((l.file.clone(), l.line)),
        };
        out.insert_str(there.start + at, what);
    }
    Ok(out)
}

/// Where a place in an expression of one line is in another one, in which holdsup's names mean something else. Both have what the user wrote in the
/// same order, so if they have the expression equally often, it is the same one.
fn again(from: &str, to: &str, (start, end): (usize, usize), at: usize) -> Option<usize> {
    let (a, b) = (tokens(from), tokens(to));
    let part: Vec<&str> = a.iter().filter(|t| (start..end).contains(&t.0)).map(|t| t.1).collect();
    let places = |all: &[(usize, &str)]| all.windows(part.len().max(1)).enumerate().filter(|(_, w)| w.iter().map(|t| t.1).eq(part.iter().copied())).map(|w| w.0).collect::<Vec<_>>();
    let (here, there) = (places(&a), places(&b));
    let which = here.iter().position(|i| a[*i].0 == start).filter(|_| here.len() == there.len())?;
    let (i, j) = (here[which], there[which]);
    (0..part.len()).find_map(|k| {
        let (x, y) = (a[i + k], b[j + k]);
        if x.0 == at { Some(y.0) } else { (x.0 + x.1.len() == at).then_some(y.0 + y.1.len()) }
    })
}

fn refusal(file: &str, line: u32, reason: impl Into<String>) -> Refusal {
    Refusal { function: String::new(), file: file.to_owned(), line, reason: reason.into() }
}

/// The two halves of holdsup.h and prove.h, with names that can't be guessed. Returns their folder, and what the names start with.
fn headers(from: &Path, work: &Path) -> std::io::Result<(PathBuf, String)> {
    use std::hash::{BuildHasher, Hasher};
    let random = || std::hash::RandomState::new().build_hasher().finish();
    let key = format!("k{:016x}{:016x}_", random(), random());
    let dir = work.join("headers");
    std::fs::create_dir_all(&dir)?;
    let text = std::fs::read_to_string(from.join("holdsup.h"))?;
    let (user, run) = text.split_once("/* ------------").and_then(|(u, r)| Some((u, r.split_once("*/")?.1.trim_end().strip_suffix("#endif")?))).ok_or_else(|| std::io::Error::other("holdsup.h is damaged"))?;
    for (name, text) in [("holdsup.h".into(), format!("{user}#endif\n")), (format!("{key}run.h"), format!("{run}\n")), (format!("{key}prove.h"), std::fs::read_to_string(from.join("prove.h"))?), (format!("{key}look.h"), std::fs::read_to_string(from.join("look.h"))?), (format!("{key}same.h"), String::new())] {
        std::fs::write(dir.join(name), text.replace("HOLDSUP_", &key))?;
    }
    // `assert` without a meaning, to see what else depends on NDEBUG.
    std::fs::create_dir_all(dir.join("inert"))?;
    std::fs::write(dir.join("inert/assert.h"), "#undef assert\n#define assert(...) inert(__VA_ARGS__)\n#if !defined __cplusplus && __STDC_VERSION__ < 202311L\n#undef static_assert\n#define static_assert _Static_assert\n#endif\n")?;
    Ok((dir, key))
}

/// What a `// holdsup: other.c -Iinclude` comment asks for. Only options that can't change what arithmetic means.
fn options(file: &Path) -> Result<(Vec<String>, Vec<PathBuf>), String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("can't read it: {e}"))?;
    let dir = file.parent().unwrap_or(Path::new("."));
    let (mut flags, mut sources) = (vec![], vec![]);
    for l in text.lines().filter_map(|l| l.trim().strip_prefix("// holdsup:").or_else(|| l.trim().strip_prefix("/* holdsup:"))) {
        let mut words = l.trim_end_matches("*/").split_whitespace();
        while let Some(w) = words.next() {
            if let Some(kind) = ["-I", "-D", "-U"].into_iter().find(|k| w.starts_with(k)) {
                let v = if w.len() > 2 { &w[2..] } else { words.next().unwrap_or("") };
                flags.push(if kind == "-I" { format!("-I{}", dir.join(v).display()) } else { format!("{kind}{v}") });
            } else if w.starts_with("-std=") {
                flags.push(w.to_owned());
            } else if w.starts_with('-') {
                return Err(format!("`{w}` in the holdsup comment is not supported. It can have source files, -I, -D, -U and -std="));
            } else {
                sources.push(dir.join(w));
            }
        }
    }
    Ok((flags, sources))
}

impl Build<'_> {
    fn std(&self) -> Vec<String> {
        let own = self.flags.iter().any(|f| f.starts_with("-std="));
        let default = (!own).then(|| if self.cpp { "-std=gnu++17" } else { "-std=gnu11" }.to_owned());
        self.flags.iter().filter(|f| f.starts_with("-std=")).cloned().chain(default).collect()
    }

    fn cc(&self, program: &Path, args: Vec<String>) -> Result<Output, String> {
        run(program, &args, self.s.root, COMPILE, 0).map_err(|e| match e {
            Stopped::Late => "the compiler did not finish".to_owned(),
            Stopped::CantStart(e) => e,
        })
    }

    /// The first complaint of a compiler, with files relative to the project.
    fn complaint(&self, o: &Output) -> String {
        let all = o.err.replace(&format!("{}/", self.s.root.display()), "").replace(&self.key, "");
        if all.contains("invariant violation") {
            return "it crashed, which is a bug in CBMC".into();
        }
        // A linker says what is missing first, and only its last line has the word.
        let line = all.lines().find(|l| ["error", "cannot find ", "undefined reference"].iter().any(|w| l.contains(w))).or_else(|| all.lines().find(|l| !l.trim().is_empty()));
        line.unwrap_or("no message").trim().to_owned()
    }

    /// The code is preprocessed once, so it can't tell whether it is being proven. Only then do the names from holdsup.h get their meaning.
    fn preprocess(&self, i: usize, source: PathBuf) -> Result<Unit, String> {
        if !source.is_file() {
            return Err(format!("there is no `{}`, which the holdsup comment names", relative(&source, self.s.root)));
        }
        let ext = if self.cpp { "ii" } else { "i" };
        let make = |cc: &Path, name: &str, more: &[&str]| -> Result<PathBuf, String> {
            let to = self.work.join(format!("{i}.{name}.{ext}"));
            // A program with the time of its compilation in it is another one each time.
            let mut a: Vec<String> = ["-E", "-U_FORTIFY_SOURCE", "-Werror=date-time"].map(str::to_owned).to_vec();
            a.extend(self.std());
            if self.cpp {
                // Keeps the library's own overloads for 128-bit floats out, which CBMC can't read.
                a.extend(["-U__SIZEOF_FLOAT128__", "-U__FLOAT128__"].map(str::to_owned));
            }
            a.extend(more.iter().map(|s| (*s).to_owned()));
            a.push(format!("-I{}", self.headers.display()));
            a.extend(self.flags.iter().filter(|f| !f.starts_with("-std=")).cloned());
            a.extend([source.display().to_string(), "-o".into(), to.display().to_string()]);
            let o = self.cc(cc, a)?;
            if o.code == Some(0) { Ok(to) } else { Err(format!("it does not compile: {}", self.complaint(&o))) }
        };
        // The second step only knows holdsup's own macros.
        let with = |cc: &Path, text: &Path, meaning: &str, name: &str| -> Result<PathBuf, String> {
            let to = self.work.join(format!("{i}.{name}.{ext}"));
            let mut a: Vec<String> = ["-E", "-undef", "-nostdinc", "-w", "-x", if self.cpp { "c++" } else { "c" }, "-include"].map(str::to_owned).to_vec();
            a.push(self.headers.join(format!("{}{meaning}", self.key)).display().to_string());
            a.extend(self.std());
            a.extend([text.display().to_string(), "-o".into(), to.display().to_string()]);
            let o = self.cc(cc, a)?;
            if o.code == Some(0) { Ok(to) } else { Err(format!("it does not compile: {}", self.complaint(&o))) }
        };
        let msan = if self.cpp { Err(String::new()) } else { make(&self.clang, "msan-user", &[]).and_then(|user| with(&self.clang, &user, "run.h", "msan")) };
        let user = make(&self.cc, "user", &[])?;
        // Without the compiler's own notes about where lines come from, so every one that is left was made up by the code.
        let plain = std::fs::read_to_string(make(&self.cc, "plain", &["-P"])?).map_err(|e| e.to_string())?;
        let forged = plain.lines().map(str::trim_start).any(|l| !l.starts_with("#pragma") && (l.starts_with('#') || l.starts_with("%:") || tokens(l).iter().any(|t| t.1 == "#")));
        // A compiler would not read the text a second time. That must make no difference.
        let code = |f: &Path| -> Result<String, String> { std::fs::read_to_string(f).map_err(|e| e.to_string()) };
        let own = |t: &str| t.lines().filter(|l| !l.starts_with("# ")).flat_map(tokens).map(|t| t.1.to_owned()).collect::<Vec<_>>();
        let forged = forged || own(&code(&user)?) != own(&code(&with(&self.cc, &user, "same.h", "same")?)?);
        Ok(Unit { look: with(&self.cc, &user, "look.h", "look")?, source, prove: with(&self.cc, &user, "prove.h", "prove")?, run: with(&self.cc, &user, "run.h", "run")?, user, forged, msan })
    }

    /// The real program, built to stop at undefined behaviour. With clang, C also gets a build that notices uninitialised values.
    fn runner(&self, units: &[Unit]) -> Result<Runners, String> {
        let c_compiler = if self.cpp { on_path("clang").ok_or("clang is not installed next to clang++")? } else { self.cc.clone() };
        let build = |name: &str, cc: &Path, c_compiler: &Path, sanitize: &[&str], sources: Vec<&PathBuf>| -> Result<PathBuf, String> {
            let words = |xs: &[&str]| xs.iter().map(|s| (*s).to_owned()).collect::<Vec<String>>();
            // The sanitizers only see calls of these if the compiler doesn't replace them.
            let calls = ["memcpy", "memmove", "memset", "memcmp", "strlen", "strcpy", "strncpy", "strcat", "strcmp", "strncmp"].map(|f| format!("-fno-builtin-{f}"));
            let mut common = words(&["-g", "-O0", "-w", "-fno-omit-frame-pointer", "-fno-sanitize-recover=all"]);
            // Compilers take a last array of a struct for longer than it is. Older ones can't do without that.
            let strict = "-fstrict-flex-arrays=3";
            common.extend(self.cc(cc, words(&[strict, "-E", "-x", "c", "/dev/null"])).is_ok_and(|o| o.code == Some(0)).then(|| strict.to_owned()));
            common.extend(words(sanitize).into_iter().chain(calls));
            let main = self.work.join(format!("{name}.o"));
            let mut a = common.clone();
            a.extend(["-c".into(), "-std=gnu11".into(), self.dir.join("runner.c").display().to_string(), "-o".into(), main.display().to_string()]);
            let o = self.cc(c_compiler, a)?;
            if o.code != Some(0) {
                return Err(format!("can't build the program that runs your code: {}", self.complaint(&o)));
            }
            let exe = self.work.join(name);
            let mut a = common.clone();
            a.extend(self.std());
            a.extend(sources.iter().map(|u| u.display().to_string()));
            a.extend([main.display().to_string(), "-o".into(), exe.display().to_string()]);
            a.extend(words(&["-Wl,--wrap=malloc,--wrap=calloc,--wrap=realloc,--no-demangle", "-lm"]));
            let mut o = self.cc(cc, a.clone())?;
            if o.err.contains("undefined reference") {
                // Contracts that need the missing function are refused later. The others can still run.
                let names: BTreeSet<&str> = o.err.split("undefined reference to `").skip(1).filter_map(|t| t.split('\'').next()).collect();
                let stubs: String = names.iter().enumerate().map(|(i, n)| format!("void stub{i}(void) __asm__(\"{n}\"); void stub{i}(void) {{ __builtin_trap(); }}\n")).collect();
                let file = self.work.join("stubs.c");
                std::fs::write(&file, stubs).map_err(|e| e.to_string())?;
                let object = self.work.join("stubs.o").display().to_string();
                self.cc(c_compiler, vec!["-c".into(), file.display().to_string(), "-o".into(), object.clone()])?;
                a.push(object);
                o = self.cc(cc, a)?;
            }
            if o.code == Some(0) { Ok(exe) } else { Err(format!("it does not compile: {}", self.complaint(&o))) }
        };
        let command = |program: PathBuf| {
            let env = [
                ("ASAN_OPTIONS", "detect_leaks=0:allocator_may_return_null=1:hard_rss_limit_mb=1024:detect_invalid_pointer_pairs=2:strict_string_checks=1"),
                ("UBSAN_OPTIONS", "print_stacktrace=1"),
                ("MSAN_OPTIONS", "allocator_may_return_null=1:hard_rss_limit_mb=1024"),
            ];
            Runner::new(RunnerCommand { limit_memory: false, apart: false,
                program,
                args: vec![],
                cwd: self.s.root.to_owned(),
                env: env.map(|(k, v)| (k.to_owned(), v.to_owned())).to_vec(),
                timeout: Duration::from_secs(5),
                setup: None,
            })
        };
        let sanitize = "-fsanitize=undefined,float-cast-overflow,address,pointer-compare,pointer-subtract";
        let mut all = vec![command(build("run", &self.cc, &c_compiler, &[sanitize], units.iter().map(|u| &u.run).collect())?)];
        let mut lost = None;
        if !self.cpp {
            // Only a second opinion, so a clang that can't do this is no error. But a proof says so.
            let second = units.iter().map(|u| u.msan.as_ref().map_err(Clone::clone)).collect::<Result<_, _>>().and_then(|sources| build("run-msan", &self.clang, &self.clang, &["-fsanitize=memory,undefined"], sources));
            match second {
                Ok(program) => all.push(command(program)),
                Err(why) => lost = Some(why),
            }
        }
        Ok(Runners { all, lost })
    }

    fn contracts(&self, runner: &mut Runners) -> Result<Vec<(Contract, u64)>, String> {
        let j = runner.all[0].describe().map_err(|e| format!("can't read its contracts: {e}"))?;
        let mut out = Vec::new();
        for c in j["contracts"].as_array().into_iter().flatten() {
            let label = c["label"].as_str().unwrap_or("").to_owned();
            if let Some(m) = c["misuse"].as_str() {
                return Err(format!("the contract `{label}` is written wrongly: {m}"));
            }
            let mut inputs = Vec::new();
            for p in c["inputs"].as_array().into_iter().flatten() {
                let name = p[0].as_str().unwrap_or("").to_owned();
                let d = vir::parse_domain(&p[1]).map_err(|e| format!("the contract `{label}` is written wrongly: the range for `{name}`: {e}"))?;
                inputs.push((name, d));
            }
            let file = relative(self.file, self.s.root);
            let seconds = c["seconds"].as_u64().unwrap_or(60);
            let c = Contract {
                id: format!("{file}#{label}"),
                function_name: label.clone(),
                label,
                function: Err(decide::only_checked_outside()),
                file,
                line: c["line"].as_u64().unwrap_or(1) as u32,
                inputs,
                requires: vec![],
                ensures: vec![],
                may_fail: None,
                unroll: c["unroll"].as_u64().unwrap_or(16) as usize,
                timeout_ms: 0,
                trusted: vec![],
            };
            out.push((c, seconds));
        }
        if out.is_empty() { Err("it has no CONTRACT".into()) } else { Ok(out) }
    }

    fn short(&self, file: &str) -> String {
        relative(Path::new(file), self.s.root)
    }

    fn refusal(&self, r: Refused) -> Refusal {
        let r = Refused { reason: r.reason.replace(&self.key, "_"), ..r };
        let own = r.file.is_empty() || !self.s.root.join(&r.file).is_file();
        if own { refusal(&relative(self.file, self.s.root), 1, r.reason) } else { refusal(&self.short(&r.file), r.line, r.reason) }
    }

    /// Why nothing in these files can be checked. What matters only to some contracts comes later, from `views`.
    fn refused(&self, units: &[Unit], views: &mut Vec<look::Unit>) -> Result<Option<Refusal>, String> {
        for (i, u) in units.iter().enumerate() {
            let text = std::fs::read_to_string(&u.user).map_err(|e| e.to_string())?;
            if u.forged {
                return Ok(Some(refusal(&relative(self.file, self.s.root), 1, "a macro, a text or a `\\` at the end of a line makes something that looks different when it is read again, such as a line that starts with `#`, and that is not supported")));
            }
            if let Some((file, line, why)) = unseen(&text, self.s.root) {
                return Ok(Some(refusal(&self.short(&file), line, why)));
            }
            match look::read(&self.clang, &u.look, &self.headers, &self.std(), self.s.root)? {
                Ok(v) => views.push(v),
                Err(r) => return Ok(Some(self.refusal(r))),
            }
            // The compiler's own warnings about code whose meaning it may choose, with nothing that turns them off.
            let loud = self.work.join(format!("{i}.loud.{}", if self.cpp { "ii" } else { "i" }));
            std::fs::write(&loud, crate::text::loud(&std::fs::read_to_string(&u.run).map_err(|e| e.to_string())?)).map_err(|e| e.to_string())?;
            let mut a: Vec<String> = ["-O2", "-Wreturn-type", "-Wsequence-point", "-Wstrict-aliasing=2", "-Wreturn-local-addr", "-c"].map(str::to_owned).to_vec();
            a.extend(self.std());
            a.extend([loud.display().to_string(), "-o".into(), self.work.join(format!("{i}.o")).display().to_string()]);
            let o = self.cc(&self.cc, a)?;
            let kinds = ["[-Wreturn-type]", "[-Wsequence-point]", "[-Wunsequenced]", "[-Wstrict-aliasing=]", "[-Wstrict-aliasing]", "[-Wreturn-local-addr]"];
            for w in o.err.lines().filter(|l| kinds.iter().any(|k| l.ends_with(k)) || l.contains("'noreturn' function does return") || l.contains("‘noreturn’ function does return")) {
                let mut parts = w.splitn(4, ':');
                let (file, line) = (parts.next().unwrap_or(""), parts.next().and_then(|n| n.parse().ok()).unwrap_or(1));
                let what = w.split("warning: ").nth(1).unwrap_or(w);
                views[i].unclear.push(look::unclear(file.to_owned(), line, what));
            }
        }
        Ok(None)
    }

    /// Changes the text that CBMC gets where it would otherwise miss something or mix it up.
    fn adapt(&self, units: &[Unit], views: &[look::Unit], look: &Look) -> Result<Option<Refusal>, String> {
        for (i, (u, v)) in units.iter().zip(views).enumerate() {
            let mut text = std::fs::read_to_string(&u.prove).map_err(|e| e.to_string())?;
            let checks = match look.checks(i) {
                Ok(c) => c,
                Err(r) => return Ok(Some(self.refusal(r))),
            };
            if !checks.is_empty() {
                let seen = std::fs::read_to_string(&u.look).map_err(|e| e.to_string())?;
                text = match insert(&text, &seen, &checks, &self.headers) {
                    Ok(t) => t,
                    Err((file, line)) => return Ok(Some(refusal(&self.short(&file), line, "an address, a comparison of pointers or a value of an enum that needs a check of its own, in a line that also has a part of a contract, is not supported. Put them in different lines"))),
                };
            }
            if self.cpp {
                text = match cpp::without_brackets(&text, &v.names()) {
                    Ok(text) => text,
                    Err(name) => return Ok(Some(refusal(&self.short(&self.file.display().to_string()), 1, format!("`{name}` is the name of a type and of something else, and the prover mixes them up in `({name}) - 1`")))),
                };
            }
            std::fs::write(&u.prove, text).map_err(|e| e.to_string())?;
        }
        Ok(None)
    }

    /// Compares the files with what the user's own compiler makes of them.
    fn own<T>(&self, f: impl FnOnce(&Own) -> T) -> T {
        let read = |source: &Path, options: &[String]| -> Result<Read, String> {
            let mut a: Vec<String> = ["-E", "-U_FORTIFY_SOURCE", "-w", "-x", if self.cpp { "c++" } else { "c" }].map(str::to_owned).to_vec();
            a.extend(self.std().into_iter().chain(options.iter().cloned()));
            a.extend([format!("-I{}", self.headers.join("inert").display()), format!("-I{}", self.headers.display())]);
            a.extend(self.flags.iter().filter(|f| !f.starts_with("-std=")).cloned());
            a.push(source.display().to_string());
            let o = self.cc(&self.cc, a)?;
            let no_option = ["unrecognized command", "unknown argument", "invalid value '", "unsupported option"].iter().any(|w| o.err.contains(w));
            Ok(if o.code == Some(0) { Read::Text(o.out) } else if no_option { Read::NoOption } else { Read::Not(self.complaint(&o)) })
        };
        f(&Own { headers: &self.headers, key: &self.key, cpp: self.cpp, flags: &self.flags, root: self.s.root, work: self.work, read: &read })
    }

    /// `ENSURES` in the text of a contract, only to give its rules names when nothing else can.
    fn rules_in_text(&self, u: &Unit, label: &str) -> Vec<vir::Rule> {
        let text = std::fs::read_to_string(&u.prove).unwrap_or_default();
        let start = text.rfind(&format!("void holdsup_contract_{label}(void)")).unwrap_or(0);
        let body = &text[start..];
        let end = body[1..].find("void holdsup_contract_").map_or(body.len(), |e| e + 1);
        let mut out: Vec<vir::Rule> = Vec::new();
        // The pieces of the property's text are string literals next to each other.
        for part in body[..end].split("\"holdsup|\"").skip(1) {
            let call = part.split(");").next().unwrap_or("");
            let glued: String = call.split('"').skip(1).step_by(2).collect();
            if let Some((n, t)) = glued.strip_prefix("ensures|").and_then(|r| r.split_once(" |=| "))
                && !out.iter().any(|r| r.name == n)
            {
                out.push(rule(n, t));
            }
        }
        out
    }

    fn goto(&self, tool: &str, args: Vec<String>) -> Result<Output, String> {
        let program = self.cbmc.with_file_name(tool);
        if !program.is_file() {
            return Err(format!("`{tool}` is missing next to `{}`. It is part of CBMC", self.cbmc.display()));
        }
        self.cc(&program, args)
    }

    fn program(&self, name: &str) -> String {
        self.work.join(name).display().to_string()
    }

    fn link(&self, units: &[Unit]) -> Result<(), Refusal> {
        let here = |m: String| refusal(&relative(self.file, self.s.root), 1, m);
        let mut objects = Vec::new();
        let models = self.dir.join("models.c");
        let c_std = vec!["-std=gnu11".to_owned()];
        for (i, (f, std)) in units.iter().map(|u| (&u.prove, self.std())).chain([(&models, c_std)]).enumerate() {
            let to = self.work.join(format!("{i}.gb")).display().to_string();
            let mut a = std;
            a.extend(["-c".into(), f.display().to_string(), "-o".into(), to.clone()]);
            let o = self.goto("goto-cc", a).map_err(here)?;
            if o.code != Some(0) {
                let first = self.complaint(&Output { err: o.err + &o.out, ..o });
                let kind = if self.cpp { "C++. It knows only the older and simpler parts of the language" } else { "C" };
                let place = first.split(':').take(2).collect::<Vec<_>>();
                let line = place.get(1).and_then(|l| l.parse().ok()).unwrap_or(1);
                let file = if line > 1 { place[0].to_owned() } else { relative(self.file, self.s.root) };
                return Err(refusal(&file, line, format!("CBMC can't read this {kind} ({first})")));
            }
            objects.push(to);
        }
        let mut a = objects;
        a.extend(["-o".into(), self.program(PLAIN)]);
        let o = self.goto("goto-cc", a).map_err(here)?;
        if o.code != Some(0) {
            return Err(here(format!("CBMC can't put this program together: {}", self.complaint(&Output { err: o.err + &o.out, ..o }))));
        }
        // This step can crash, for example on code after `return`. Then only the contracts that need it are refused.
        let _ = self.goto("goto-instrument", vec!["--uninitialized-check".into(), self.program(PLAIN), self.program(TRACKED)]);
        Ok(())
    }

    fn cbmc(&self, c: &Contract, program: &str, extra: &[&str]) -> Vec<String> {
        let entry = format!("holdsup_contract_{}", c.label);
        // Every check is on, also those that are on by default in this version.
        let fixed = [
            "--object-bits", "12", "--bounds-check", "--pointer-check", "--pointer-primitive-check", "--pointer-overflow-check", "--div-by-zero-check",
            "--signed-overflow-check", "--undefined-shift-check", "--conversion-check", "--malloc-may-fail", "--malloc-fail-null",
            "--no-self-loops-to-assumptions", "--unwinding-assertions",
        ];
        let mut a = vec![self.program(program), "--function".into(), entry];
        a.extend(fixed.iter().chain(extra).map(|s| (*s).to_owned()));
        // `holdsup_double` does this in functions. This is for contracts and for the first values of globals. It can take far more memory.
        a.extend(self.divides.load(Relaxed).then(|| "--no-simplify".to_owned()));
        a
    }

    fn check(&self, look: &Look, c: &mut Contract, limit: Duration, numbers: &[Number], notes: Vec<String>, runner: &mut Runners) -> Result<Vec<Report>, String> {
        let started = Instant::now();
        let ask = |extra: &[&str]| -> Result<Output, String> { self.cc(&self.cbmc, self.cbmc(c, PLAIN, extra)) };
        let listed: Json = serde_json::from_str(&ask(&["--show-properties", "--json-ui"])?.out).map_err(|_| "CBMC could not list the rules".to_owned())?;
        let loops: Json = serde_json::from_str(&ask(&["--show-loops", "--json-ui"])?.out).map_err(|_| "CBMC could not list the loops".to_owned())?;
        let shown = ask(&["--show-goto-functions", "--drop-unused-functions"])?.out;

        let entry = format!("holdsup_contract_{}", c.label);
        let own = listed.as_array().into_iter().flatten().flat_map(|m| m["properties"].as_array().into_iter().flatten());
        let own: Vec<&str> = own.filter(|p| p["sourceLocation"]["function"] == entry.as_str()).filter_map(|p| p["description"].as_str()?.strip_prefix("holdsup|")).collect();
        for t in &own {
            if let Some((n, t)) = t.strip_prefix("ensures|").and_then(|t| t.split_once(" |=| ")) {
                match c.ensures.iter_mut().find(|r| r.name == n) {
                    None => c.ensures.push(rule(n, t)),
                    // A macro that is used twice.
                    Some(r) if !r.text.split(" and ").any(|o| o == t) => r.text += &format!(" and {t}"),
                    Some(_) => {}
                }
            } else if let Some((n, t)) = t.strip_prefix("requires|").and_then(|t| t.split_once(" |=| ")) {
                c.requires.push(rule(n, t));
            } else if let Some(n) = t.strip_prefix("input|") {
                if !c.inputs.iter().any(|(x, d)| x == n || matches!(d, vir::Domain::Array { .. })) {
                    return Ok(all(c, Verdict::Error, &format!("this contract is written wrongly: the input `{n}` is only declared for some values of another one")));
                }
            }
        }
        let facts = match facts(&shown, &self.dir) {
            Ok(f) => f,
            Err(mut r) => {
                r.file = self.short(&r.file);
                return Ok(refuse(c, &r));
            }
        };

        // Loops of the contract itself fill lists and compare them, so they may run as long as the longest list.
        let longest = c.inputs.iter().map(|(_, d)| if let vir::Domain::Array { max, .. } = d { *max } else { 0 }).max().unwrap_or(0);
        let ids = loops.as_array().into_iter().flatten().flat_map(|m| m["loops"].as_array().into_iter().flatten()).filter_map(|l| l["name"].as_str());
        // So may those that copy lists for the user.
        let copies = |l: &str| ["memcpy", "memmove", "memset"].iter().any(|f| l.rsplit_once('.').is_some_and(|l| l.0 == *f || l.0.starts_with("holdsup_") && l.0.ends_with(f)));
        let sets: Vec<String> = ids.filter(|l| l.starts_with(&format!("{entry}.")) || copies(l)).map(|l| format!("{l}:{}", longest.max(c.unroll) + 2)).collect();
        // CBMC counts how often a loop's condition is looked at, which is once more than its body runs.
        let program = if facts.unwritten.is_empty() { PLAIN } else { TRACKED };
        if let (TRACKED, Some((name, file, line))) = (program, facts.unwritten.first()) {
            if !Path::new(&self.program(TRACKED)).is_file() {
                return Ok(refuse(c, &refusal(&self.short(file), *line, format!("`{}` may be read here before it has a value, and the prover can't check that for this file", name.rsplit("::").next().unwrap_or(name)))));
            }
        }
        let mut args = self.cbmc(c, program, &["--json-ui", "--trace", "--unwind", &(c.unroll + 1).to_string()]);
        if !sets.is_empty() {
            args.extend(["--unwindset".into(), sets.join(",")]);
        }

        // It crashes on C++, where enums have to say their type.
        args.extend((!self.cpp).then(|| "--enum-range-check".to_owned()));

        let mut assumptions = given(c);
        assumptions.push(format!("the code runs on {} {}, compiled by a compiler like {} without options that change arithmetic or types, such as -ffast-math or -funsigned-char", std::env::consts::ARCH, std::env::consts::OS, self.cc.file_name().unwrap_or_default().to_string_lossy()));
        assumptions.push("the code respects what compilers may take for granted but CBMC doesn't check: no part of an array, a struct or allocated memory, and no variable whose address is used, is read before it was written".into());
        assumptions.push("converting to a narrower integer type keeps the low bits, and there is enough stack".into());
        if facts.floats {
            assumptions.push("floating point rounds to nearest, and the compiler never joins two operations into one (-ffp-contract=off, which gcc only needs for processors with such instructions). The sign and the extra bits of a NaN are not modelled".into());
        }
        assumptions.extend(notes);
        assumptions.push("CBMC is correct".into());

        // What `a++` does for a type smaller than `int` always fits. CBMC doesn't know that it is worked out as an `int`.
        let fits = |p: &Json| {
            let of = p["expression"].as_str().and_then(|e| e.strip_suffix(", 1)")).and_then(|e| e.strip_prefix("!overflow(\"+\", ").or_else(|| e.strip_prefix("!overflow(\"-\", ")));
            let distance = || p["expression"].as_str().is_some_and(|e| e.starts_with("!overflow(\"-\", ")) && p["sourceLocation"]["function"].as_str().is_some_and(|f| look.only_distances(f));
            p["class"] == "overflow" && (of.and_then(|e| e.split_once(", ")).is_some_and(|e| look.small(e.0)) || distance())
        };
        let again: Json = if program == PLAIN { Json::Null } else { serde_json::from_str(&self.cc(&self.cbmc, self.cbmc(c, program, &["--show-properties", "--json-ui"]))?.out).map_err(|_| "CBMC could not list the rules".to_owned())? };
        let listed: Vec<&Json> = if program == PLAIN { &listed } else { &again }.as_array().into_iter().flatten().flat_map(|m| m["properties"].as_array().into_iter().flatten()).collect();
        let offset = |p: &Json| {
            let at = &p["sourceLocation"];
            let own = at["file"].as_str().is_some_and(|f| f.starts_with('<') || Path::new(f).starts_with(&self.dir));
            !own && p["description"].as_str().and_then(|d| d.split_once(CONVERSION)).is_some_and(|(_, what)| look.offset(at["function"].as_str(), what))
        };
        let of = |yes: &dyn Fn(&Json) -> bool| -> BTreeSet<&str> { listed.iter().filter(|p| yes(p)).filter_map(|p| p["name"].as_str()).collect() };
        let (fits, offsets) = (of(&fits), of(&offset));
        let kind = |id: &str, text: &str| match text.strip_prefix("use of uninitialized local variable ").filter(|_| id.contains(".uninitialized")) {
            _ if fits.contains(id) => Kind::Ignore,
            _ if offsets.contains(id) => Kind::Fault,
            // CBMC also complains about variables that were written through a pointer.
            Some(name) if !facts.unwritten.iter().any(|u| u.0 == name) => Kind::Ignore,
            _ => classify(&c.label, &c.ensures, id, text),
        };
        let shorten = |mut items: Vec<Item>| {
            items.iter_mut().for_each(|i| i.file = self.short(&i.file));
            items
        };
        let job = Job { c, started, tries: self.s.inputs, numbers: numbers.to_vec(), assumptions, malloc: true, unseen: "MemorySanitizer", explain: &|m| self.explain(m), exclude: "REQUIRES" };
        // Compilers define what a cast of a large number does, but not how to go that far from a pointer.
        let shorten = |mut items: Vec<Item>| {
            for i in items.iter_mut().filter(|i| i.kind == Kind::Fault && i.text.contains(CONVERSION)) {
                i.text = TOO_FAR.into();
            }
            shorten(items)
        };
        let ask = || -> Result<Vec<Item>, String> {
            let mut items = prove(&self.cbmc, &args, self.s.root, limit, &kind)?;
            places::same_ranges(&job.c.inputs, &items)?;
            if let Some(i) = items.iter().find(|i| i.status == Status::Fails && i.text.starts_with("enum range check")) {
                return Err(format!("an enum gets a value in line {} that none of its names has, and then compilers and the prover don't agree on its sign. Use an `int` for that", i.line));
            }
            if !items.iter().any(|i| i.status == Status::Fails && matches!(i.kind, Kind::Fault | Kind::Rule(_))) {
                let mut args = self.cbmc(job.c, PLAIN, &[]);
                args.extend(["--unwind".into(), (job.c.unroll + 1).to_string()]);
                if !sets.is_empty() {
                    args.extend(["--unwindset".into(), sets.join(",")]);
                }
                items.extend(places::places(&self.cbmc, args, self.s.root, limit / 4, &|file| file.starts_with('<') || Path::new(file).starts_with(&self.dir), job.c)?);
            }
            Ok(shorten(items))
        };
        let built = runner.lost.clone();
        let mut reports = job.check(runner, ask);
        // No mistakes of holdsup: gcc's sanitizer doesn't notice the first, no sanitizer looks at the first values of variables, or notices the others.
        for r in reports.iter_mut().filter(|r| r.reason.as_ref().is_some_and(|m| [TOO_FAR, "its memory is gone", "just past the end of one variable", "pointer relation: dead", "pointer relation: deallocated", "more memory than", "an item outside of its array"].iter().any(|t| m.contains(t)))) {
            r.tool_bug = None;
        }
        if let Some(why) = std::mem::replace(&mut runner.lost, built) {
            let clang = self.clang.file_name().unwrap_or_default().to_string_lossy();
            let without = format!("the second run of the real code, built with {clang}'s MemorySanitizer, did not work ({why}). It notices memory that is read before it was written, and more pointers that go too far. {}", install(&self.clang, &self.dir));
            for r in &mut reports {
                match (&r.verdict, &mut r.reason) {
                    (Verdict::Proven, _) => r.assumptions.insert(r.assumptions.len().saturating_sub(1), without.clone()),
                    (Verdict::Unknown, Some(reason)) if reason.contains(decide::NOT_SEEN) => *reason += &format!(". Also, {without}"),
                    _ => {}
                }
            }
        }
        Ok(reports)
    }

    /// What a sanitizer printed, as one sentence and a place.
    fn explain(&self, m: &str) -> (String, Option<(String, u32)>) {
        let root = format!("{}/", self.s.root.display());
        let place = |s: &str| -> Option<(String, u32)> {
            let mut p = s.trim().split(':');
            let (file, line) = (p.next()?, p.next()?.parse().ok()?);
            (Path::new(file).is_file() && !Path::new(file).starts_with(&self.dir) && !Path::new(file).starts_with(&self.headers)).then(|| (file.strip_prefix(&root).unwrap_or(file).to_owned(), line))
        };
        if let Some((at, what)) = m.lines().find_map(|l| l.split_once(": runtime error: ")) {
            return (what.trim().to_owned(), place(at));
        }
        // `#1 0x55d0 in f src/f.c:12:3`: the first place in the user's own code.
        let summary = m.lines().find_map(|l| l.strip_prefix("SUMMARY: ")?.split_once("Sanitizer: "));
        let frame = m.lines().filter(|l| l.trim_start().starts_with('#')).find_map(|l| place(l.rsplit(' ').next()?));
        let frame = frame.or_else(|| place(summary?.1.split(' ').nth(1)?));
        for l in m.lines().filter(|l| !l.starts_with("SUMMARY")) {
            if let Some((_, what)) = l.split_once("Sanitizer: ") {
                let what = [" on ", " (", ": "].iter().fold(what, |w, end| w.split(end).next().unwrap_or(w));
                return (what.trim().trim_end_matches(':').to_owned(), frame);
            }
        }
        if let Some((_, s)) = summary {
            return (s.split(' ').next().unwrap_or(s).to_owned(), frame);
        }
        let last = m.lines().find_map(|l| l.find("Assertion `").map(|i| &l[i..])).or_else(|| m.lines().rfind(|l| !l.trim().is_empty())).unwrap_or("it crashed");
        (last.trim().replace(&root, ""), frame)
    }
}

fn classify(label: &str, ensures: &[vir::Rule], id: &str, text: &str) -> Kind {
    let entry = format!("holdsup_contract_{label}.");
    if let Some(t) = text.strip_prefix("holdsup|") {
        if !id.starts_with(&entry) {
            return Kind::Ignore; // another contract in the same file
        }
        let rule = |n: &str| ensures.iter().position(|r| r.name == n);
        if t == "reach|call" {
            return Kind::ReachesCall;
        }
        if let Some(i) = t.strip_prefix("reach|rule|").and_then(rule) {
            return Kind::ReachesRule(i);
        }
        if let Some(i) = t.strip_prefix("ensures|").and_then(|t| rule(t.split_once(" |=| ")?.0)) {
            return Kind::Rule(i);
        }
        return match t.strip_prefix("order|") {
            Some(what) => Kind::Order(what.to_owned()),
            None => Kind::Ignore,
        };
    }
    if id.contains(".unwind.") || id.ends_with(".recursion") || text.contains("unwinding assertion") {
        return Kind::Unwind;
    }
    if id.contains(".no-body.") {
        return Kind::NoBody(id.split(".no-body.").nth(1).unwrap_or("?").to_owned());
    }
    // Compilers define what happens when an integer doesn't fit a narrower type. A float that doesn't fit is undefined.
    let conversion = text.strip_prefix("arithmetic overflow on ").and_then(|t| t.split_once(" type conversion"));
    if conversion.is_some_and(|(types, _)| !types.contains("float")) {
        return Kind::Ignore;
    }
    Kind::Fault
}

struct Facts {
    floats: bool,
    /// Local variables that may be read before they are written, and where.
    unwritten: Vec<(String, String, u32)>,
}

/// Reads CBMC's listing of the program that belongs to one contract, and refuses what its models don't cover.
fn facts(shown: &str, own: &Path) -> Result<Facts, Refusal> {
    struct Function<'a> {
        name: &'a str,
        file: String,
        body: Vec<&'a str>,
    }
    let mut functions: Vec<Function> = Vec::new();
    let place = |l: &str| -> Option<(String, u32)> {
        let l = l.trim_start().strip_prefix("// ")?.split_once(" file ")?.1;
        let (file, rest) = l.split_once(" line ")?;
        Some((file.to_owned(), rest.split(' ').next()?.parse().ok()?))
    };
    for l in shown.lines() {
        if !l.starts_with(' ') && l.ends_with(" */") {
            if let Some((_, name)) = l.trim_end_matches(" */").split_once(" /* ") {
                functions.push(Function { name, file: String::new(), body: vec![] });
            }
        } else if let Some(f) = functions.last_mut() {
            if f.file.is_empty() {
                f.file = place(l).map(|p| p.0).unwrap_or_default();
            }
            f.body.push(l);
        }
    }
    if !functions.iter().any(|f| f.name.starts_with("holdsup_contract_")) {
        return Err(refusal("", 0, "CBMC could not show the program it would check"));
    }
    let known: BTreeSet<&str> = functions.iter().map(|f| f.name).collect();
    let mut facts = Facts { floats: false, unwritten: vec![] };
    let mut at = (String::new(), 0);
    for f in &functions {
        let library = f.file.starts_with('<') || f.name.starts_with("__CPROVER");
        if !library {
            facts.unwritten.extend(unwritten(&f.body).into_iter().map(|(name, i)| {
                let (file, line) = f.body[..i].iter().rev().find_map(|l| place(l)).unwrap_or_default();
                (name, file, line)
            }));
        }
        let mut before = "";
        for l in &f.body {
            if let Some(p) = place(l) {
                at = p;
                continue;
            }
            let code = l.trim_start().trim_start_matches(|c: char| c.is_ascii_digit() || c == ':').trim_start();
            let stop = |why: String| Err(refusal(&at.0, at.1, why));
            if f.name == "__CPROVER_initialize" {
                continue;
            }
            if code.contains("floatbv[128]") || code.contains("floatbv[80]") {
                return stop("`long double` is not supported, because the prover gives it another size than your processor".into());
            }
            facts.floats |= code.contains("floatbv") || code.contains("ieee_float");
            if library || Path::new(&f.file).starts_with(own) {
                continue;
            }
            if let Some(call) = code.strip_prefix("CALL ") {
                let call = call.split_once(" := ").map_or(call, |c| c.1);
                // C++ names have their parameters in them: `f(signed_int)(x)`.
                let name = known.iter().find(|k| call.strip_prefix(**k).is_some_and(|r| r.starts_with('('))).copied();
                let name = match name {
                    Some(n) => n,
                    None if call.starts_with("nondet_holdsup_") => continue,
                    None => return stop(no_code(call.split('(').next().unwrap_or("?").trim())),
                };
                if functions.iter().any(|g| g.name == name && g.file.starts_with('<')) && !LIBRARY.contains(&name) {
                    return stop(format!("`{name}` from the C library is not supported, because the prover has no exact model of it"));
                }
            }
            // Taking for granted what was just checked is fine. CBMC does that for calls through pointers.
            let checked = code.strip_prefix("ASSUME ").is_none_or(|e| before.strip_prefix("ASSERT ").is_some_and(|b| b.split(" // ").next() == Some(e)));
            before = code;
            if !checked && !f.name.starts_with("holdsup_contract_") {
                return stop("this code takes something for granted, for example with `__builtin_unreachable`, and that can't be checked".into());
            }
        }
    }
    // Library functions that others call on the user's behalf.
    if let Some(f) = functions.iter().find(|f| f.file.starts_with("<builtin-library") && !f.name.starts_with("__CPROVER") && !LIBRARY.contains(&f.name)) {
        return Err(refusal("", 0, format!("`{}` from the C library is not supported, because the prover has no exact model of it", f.name)));
    }
    Ok(facts)
}

/// The simple local variables of a function that some path reads before it writes them, and the index of that line.
/// Variables whose address is taken, arrays and structs are left out: reading them early gives some value, but is not undefined.
fn unwritten(body: &[&str]) -> Vec<(String, usize)> {
    let mentions = |text: &str, name: &str| {
        let part = |c: char| c.is_alphanumeric() || matches!(c, '_' | ':' | '$');
        text.match_indices(name).any(|(i, _)| !text[..i].ends_with(part) && !text[i + name.len()..].starts_with(part))
    };
    // `     2: GOTO 1` without comments, with its label.
    let code: Vec<(usize, &str, &str)> = body
        .iter()
        .enumerate()
        .filter(|(_, l)| !l.trim_start().starts_with("//") && !l.trim().is_empty())
        .map(|(i, l)| {
            let l = l.trim();
            let (label, rest) = l.split_once(": ").filter(|(a, _)| a.bytes().all(|b| b.is_ascii_digit())).unwrap_or(("", l));
            (i, label, rest)
        })
        .collect();
    let simple = |t: &str| t.ends_with('*') || !(t.starts_with("struct ") || t.starts_with("union ") || t.trim_end_matches(']').contains(']') || t.contains("*[") || t.starts_with("c_enum ") && t.ends_with(']'));
    let escapes = |n: &str| code.iter().any(|(_, _, c)| ["address_of(", "address_of (", "&"].iter().any(|a| c.match_indices(a).any(|(i, a)| c[i + a.len()..].strip_prefix(n).is_some_and(|r| !r.starts_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | ':' | '$'))))));
    let names: Vec<&str> = code.iter().filter_map(|(_, _, c)| c.strip_prefix("DECL ")?.split_once(" : ")).filter(|(n, t)| simple(t) && !escapes(n)).map(|d| d.0).collect();

    let mut found: Vec<(String, usize)> = Vec::new();
    let mut before: Vec<Option<BTreeSet<&str>>> = vec![None; code.len()];
    let mut todo = vec![(0, names.iter().copied().collect::<BTreeSet<_>>())];
    while let Some((i, new)) = todo.pop() {
        let Some((line, _, c)) = code.get(i) else { continue };
        let state: BTreeSet<&str> = before[i].iter().flatten().copied().chain(new).collect();
        if before[i].as_ref() == Some(&state) {
            continue;
        }
        before[i] = Some(state.clone());
        let mut after = state.clone();
        let (written, read) = match c.split_once(" := ") {
            Some((to, value)) => {
                let to = to.split_once(' ').map_or(to, |t| t.1);
                if names.contains(&to) { (Some(to), value) } else { (None, *c) }
            }
            None => match c.split_once(' ') {
                Some(("DECL", d)) => {
                    after.extend(names.iter().filter(|n| d.split(" : ").next() == Some(**n)));
                    (None, "")
                }
                Some(("DEAD", _)) => (None, ""),
                _ => (None, *c),
            },
        };
        for n in state.iter().filter(|n| mentions(read, n)) {
            if !found.iter().any(|f| f.0 == **n) {
                found.push(((*n).to_owned(), *line));
            }
        }
        if let Some(w) = written {
            after.remove(w);
        }
        let jump = c.strip_prefix("GOTO ").or_else(|| c.starts_with("IF ").then(|| c.rsplit_once(" THEN GOTO ").map(|r| r.1))?);
        for l in jump.unwrap_or("").split(',').map(str::trim) {
            todo.extend(code.iter().position(|x| !l.is_empty() && x.1 == l).map(|to| (to, after.clone())));
        }
        if !c.starts_with("GOTO ") {
            todo.push((i + 1, after));
        }
    }
    found
}

/// Whether it was the sanitizer that failed, and not the user's code. They can't always get the memory layout that they need, for example in an
/// emulator, or in a container that may not switch off its random addresses.
fn gave_up(message: &str) -> bool {
    message.lines().any(|l| l.contains("Sanitizer: CHECK failed: ") || l.contains("FATAL: ") && l.contains("Sanitizer: unexpected memory mapping"))
}

/// The same program, built in different ways. A failure in any of them is a failure.
struct Runners {
    all: Vec<Runner>,
    /// Why the second one couldn't be built, or said nothing about some input.
    lost: Option<String>,
}

impl Program for Runners {
    fn call(&mut self, contract: &str, inputs: &Json) -> Result<Real, RunError> {
        let first = self.all[0].call(contract, inputs).map_err(|e| match e {
            RunError::Died(m) if gave_up(&m) => RunError::Protocol(format!("the compiler's sanitizer doesn't work on this system: {}", m.trim())),
            e => e,
        })?;
        for r in &mut self.all[1..] {
            match r.call(contract, inputs) {
                Err(RunError::Died(m)) if gave_up(&m) => self.lost = Some(m.lines().find(|l| !l.trim().is_empty()).unwrap_or("").trim().to_owned()),
                Err(e @ RunError::Died(_)) => return Err(e),
                Ok(other) if other.rules.iter().any(|(n, ok)| !ok && first.rules.contains(&(n.clone(), true))) => return Ok(other),
                Err(e) => self.lost = Some(if let RunError::Protocol(m) = e { m } else { "it ran out of time or memory".into() }),
                Ok(_) => {}
            }
        }
        Ok(first)
    }
}

/// For a replay. What the prover can't check is an error, because there the runner may not notice everything either.
struct Again<'a> {
    build: &'a Build<'a>,
    runner: &'a mut Runners,
    refused: Option<String>,
}

impl Program for Again<'_> {
    fn call(&mut self, contract: &str, inputs: &Json) -> Result<Real, RunError> {
        if let Some(why) = &self.refused {
            return Err(RunError::Protocol(why.clone()));
        }
        self.runner.call(contract, inputs).map_err(|e| if let RunError::Died(m) = e { RunError::Died(self.build.explain(&m).0) } else { e })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sanitizer_that_fails_says_nothing_about_the_code() {
        assert!(gave_up("MemorySanitizer: CHECK failed: msan_linux.cpp:193 \"((personality(old_personality | ADDR_NO_RANDOMIZE))) != ((-1))\" (0xff, 0xff) (tid=21)\n    <empty stack>"));
        assert!(gave_up("FATAL: MemorySanitizer: unexpected memory mapping 0x5d4a-0x5d4b"));
        assert!(!gave_up("==7==WARNING: MemorySanitizer: use-of-uninitialized-value\n    #0 0x55 in f f.c:3:3"));
        assert!(!gave_up("==7==ERROR: AddressSanitizer: heap-buffer-overflow on address 0x50"));
    }
}
