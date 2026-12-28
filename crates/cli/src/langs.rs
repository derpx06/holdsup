//! The languages holdsup knows, and how to start the program that reads each one.

use crate::launch::{self, Start};
use engine::runner::{Runner, RunnerCommand};
use serde_json::Value as Json;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub struct Language {
    pub name: &'static str,
    /// What the names of proof files end with.
    pub endings: &'static [&'static str],
    /// Its folder under `frontends/`.
    pub dir: &'static str,
    /// The command that prints the VIR module. Empty for a language that holdsup can only test.
    pub frontend: &'static [&'static str],
    /// The command that runs real code. Without a frontend, it also gets the proof files as arguments.
    pub runner: &'static [&'static str],
}

/// In place of a command, for a language that needs more than one. See `launch.rs`.
const BUILT: &[&str] = &["launch"];

pub const LANGUAGES: &[Language] = &[
    Language {
        name: "TypeScript and JavaScript",
        endings: &[".proof.ts", ".proof.tsx", ".proof.mts", ".proof.cts", ".proof.js", ".proof.jsx", ".proof.mjs", ".proof.cjs"],
        dir: "typescript",
        frontend: &["node", "src/frontend.js"],
        runner: &["node", "--max-old-space-size=1024", "--stack-size=900", "src/runner.js"],
    },
    Language { name: "Python", endings: &["_proof.py"], dir: "python", frontend: &["python3", "-I", "holdsup/_frontend.py"], runner: &["python3", "holdsup/_runner.py"] },
    Language { name: "Go", endings: &["holdsup_test.go"], dir: "go", frontend: BUILT, runner: BUILT },
    Language { name: "Ruby", endings: &["_proof.rb"], dir: "ruby", frontend: &[], runner: &["ruby", "./runner.rb"] },
    Language { name: "PHP", endings: &[".proof.php"], dir: "php", frontend: &[], runner: BUILT },
    Language { name: "Lua", endings: &["_proof.lua"], dir: "lua", frontend: &[], runner: BUILT },
    Language { name: "Perl", endings: &[".proof.pl"], dir: "perl", frontend: &[], runner: &["perl", "./runner.pl"] },
    Language { name: "C#", endings: &[".proof.cs"], dir: "csharp", frontend: &[], runner: BUILT },
    // `crates/backends` handles these.
    Language { name: "C and C++", endings: &[".proof.c", ".proof.cpp", ".proof.cc", ".proof.cxx", ".proof.C", ".proof.c++"], dir: "c", frontend: &[], runner: &[] },
    Language { name: "Java", endings: &["Proof.java"], dir: "java", frontend: &[], runner: &[] },
    // `crates/backend-kani` handles this one.
    Language { name: "Rust", endings: &["_proof.rs"], dir: "rust", frontend: &[], runner: &[] },
    Language { name: "Kotlin", endings: &[".proof.kt"], dir: "kotlin", frontend: &[], runner: BUILT },
    Language { name: "Dart", endings: &["_proof.dart"], dir: "dart", frontend: &[], runner: BUILT },
    Language { name: "Elixir", endings: &["_proof.exs"], dir: "elixir", frontend: &[], runner: BUILT },
    Language { name: "Swift", endings: &[".proof.swift"], dir: "swift", frontend: &[], runner: BUILT },
    Language { name: "Julia", endings: &["_proof.jl"], dir: "julia", frontend: &[], runner: BUILT },
    Language { name: "R", endings: &["_proof.R"], dir: "r", frontend: &[], runner: BUILT },
    Language { name: "Scala", endings: &[".proof.scala"], dir: "scala", frontend: &[], runner: BUILT },
    Language { name: "OCaml", endings: &["_proof.ml"], dir: "ocaml", frontend: &[], runner: BUILT },
    Language { name: "Haskell", endings: &["Proof.hs"], dir: "haskell", frontend: &[], runner: BUILT },
    Language { name: "Zig", endings: &[".proof.zig"], dir: "zig", frontend: &[], runner: BUILT },
];

/// What a frontend found.
pub struct Project {
    pub module: vir::Module,
    pub raw: Json,
    pub errors: Vec<Problem>,
    pub sources: Vec<PathBuf>,
    pub runner: RunnerCommand,
}
pub struct Problem {
    pub file: String,
    pub line: u64,
    pub message: String,
}

/// Where holdsup's own files are: next to the program, or the source tree it was built in.
pub fn home() -> PathBuf {
    // Found once: if the program is replaced while it runs, the system no longer knows where it was.
    static HOME: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    HOME.get_or_init(find_home).clone()
}
fn find_home() -> PathBuf {
    if let Some(h) = std::env::var_os("HOLDSUP_HOME") {
        return h.into();
    }
    let exe = std::env::current_exe().and_then(|p| sys::real(&p)).unwrap_or_default();
    // Without the rest around it, as in a library's package, it is the program's own folder. Never a relative path: that would be
    // in the project, which could bring its own solver along.
    let own = exe.parent().map_or_else(|| PathBuf::from("/nonexistent"), Path::to_path_buf);
    exe.ancestors().skip(1).find(|d| d.join("frontends").is_dir()).map_or(own, Path::to_path_buf)
}

/// The folder of a language's own files. A library passes its own along, as `HOLDSUP_LIBRARY=python=/path`.
fn folder(dir: &str) -> PathBuf {
    let set = std::env::var("HOLDSUP_LIBRARY").ok();
    let library = set.as_deref().and_then(|s| s.split_once('=')).filter(|(l, p)| *l == dir && Path::new(p).is_absolute());
    library.map_or_else(|| home().join("frontends").join(dir), |(_, p)| PathBuf::from(p))
}

pub fn z3() -> PathBuf {
    chosen("HOLDSUP_Z3").unwrap_or_else(|| own("z3"))
}

/// A program that came with holdsup. Otherwise the one on `PATH`, by its name.
fn own(name: &str) -> PathBuf {
    let found = ["bin", ".tools/bin"].iter().find_map(|d| sys::in_folder(&home().join(d), name));
    found.or_else(|| sys::find(name)).unwrap_or_else(|| name.into())
}

/// The second solver, for `--two-solvers`.
pub fn cvc5() -> PathBuf {
    chosen("HOLDSUP_CVC5").unwrap_or_else(|| own("cvc5"))
}

/// A program that the user chose, by its path or by a name that is on `PATH`.
fn chosen(variable: &str) -> Option<PathBuf> {
    let p = PathBuf::from(std::env::var_os(variable)?);
    Some(if p.components().count() == 1 { sys::find(&p.to_string_lossy()).unwrap_or(p) } else { p })
}

/// How long a function of the project may take for one input. `--timeout` can raise that. A small limit for the solver is none for the code.
pub fn patience(timeout: Option<Duration>) -> Duration {
    timeout.unwrap_or_default().max(Duration::from_secs(5))
}

/// Two rules with one name: the verdict of one would stand for both.
fn twice(c: &vir::Contract) -> Option<String> {
    let again = |rs: &[vir::Rule]| rs.iter().enumerate().find(|(i, r)| rs[..*i].iter().any(|o| o.name == r.name)).map(|(_, r)| r.name.clone());
    let name = again(&c.requires).or_else(|| again(&c.ensures))?;
    Some(format!("{}:{}: the contract for {} has two rules with the name \"{name}\". Give each rule a name of its own", c.file, c.line, c.label))
}

impl Language {
    fn present(&self) -> Result<(), String> {
        let dir = folder(self.dir);
        if dir.is_dir() {
            return Ok(());
        }
        if self.dir == "typescript" {
            return Err("TypeScript and JavaScript are checked by the npm package. In your project, run `npm install --save-dev holdsup`, then `npx holdsup check`".into());
        }
        Err(format!("there is no {} here ({}). Install all of holdsup, or run it through the library for {0}, which sets HOLDSUP_LIBRARY", self.name, dir.display()))
    }

    /// What reads the code, or runs it.
    fn start(&self, parts: &[&str], root: &Path, files: &[PathBuf], what: &str) -> Result<Start, String> {
        let dir = folder(self.dir);
        if parts == BUILT {
            return if self.dir == "go" { launch::go(&dir, what) } else { launch::runner(&dir, root, files) };
        }
        // The arguments that name one of holdsup's own files.
        let mut args: Vec<String> = parts[1..].iter().map(|a| if a.contains('/') { dir.join(a).display().to_string() } else { (*a).to_owned() }).collect();
        if self.frontend.is_empty() {
            args.extend(files.iter().map(|f| sys::slashed(f)));
        }
        // A library names the interpreter that runs the tests, as `HOLDSUP_PYTHON3`, since another one may lack the project's packages.
        let set = std::env::var_os(format!("HOLDSUP_{}", parts[0].to_uppercase())).map(PathBuf::from);
        let program = set.unwrap_or_else(|| if parts[0] == "python3" { sys::python() } else { parts[0].into() });
        Ok(Start { program, args, env: vec![] })
    }

    /// The runner for a language without a frontend, and the contracts that it declares.
    pub fn describe(&self, root: &Path, files: &[PathBuf], timeout: Option<Duration>) -> Result<(Vec<vir::Contract>, Runner), String> {
        self.present()?;
        let s = self.start(self.runner, root, files, "runner").map_err(|e| format!("can't load the {} proof files: {e}", self.name))?;
        // Described once as the start-up message too, because loading the project may take a while.
        let mut runner = Runner::new(RunnerCommand { limit_memory: true, apart: self.runner == BUILT, program: s.program, args: s.args, cwd: root.to_owned(), env: s.env, timeout: patience(timeout), setup: Some(serde_json::json!({"op": "describe"})) });
        let j = runner.describe().map_err(|e| format!("can't load the {} proof files: {e}", self.name))?;
        if let Some(e) = j["error"].as_str() {
            return Err(format!("can't load the {} proof files: {e}", self.name));
        }
        if j["protocol"] != 1 {
            return Err(format!("the {} runner speaks another version of the protocol", self.name));
        }
        let mut out = Vec::new();
        for c in j["contracts"].as_array().into_iter().flatten() {
            out.push(contract(c).map_err(|e| format!("a {} contract is written wrongly: {e}", self.name))?);
        }
        if let Some(e) = out.iter().find_map(twice) {
            return Err(e);
        }
        // Some languages drop the first of the two before anyone else sees it. Then only the text of the file tells.
        for f in files {
            let rules: Vec<&str> = out.iter().flat_map(|c| c.requires.iter().chain(&c.ensures)).map(|r| &*r.name).collect();
            let text = std::fs::read(f).map_err(|e| format!("{}: {e}", f.display()))?;
            if let Some(name) = crate::names::twice(self.dir, &String::from_utf8_lossy(&text), &rules) {
                let f = sys::slashed(f.strip_prefix(root).unwrap_or(f));
                return Err(format!("{f}: a contract has two rules with the name \"{name}\", and {} would drop one of them. Give each rule a name of its own", self.name));
            }
        }
        Ok((out, runner))
    }

    pub fn read(&self, root: &Path, files: &[PathBuf], timeout: Option<Duration>) -> Result<Project, String> {
        self.present()?;
        let s = self.start(self.frontend, root, files, "frontend")?;
        let program = s.program;
        let out = sys::run(sys::command(&program).args(s.args).envs(s.env).arg(root).args(files))
            .map_err(|e| format!("can't start `{}` to read {} files: {e}", program.display(), self.name))?;
        if !out.status.success() {
            return Err(format!("the {} reader stopped with an error, which is a bug in holdsup:\n{}", self.name, String::from_utf8_lossy(&out.stderr).trim()));
        }
        let mut j = nested(&out.stdout).map_err(|e| format!("the {} reader printed invalid JSON: {e}", self.name))?;
        let module = vir::parse_project(&j["module"]).map_err(|e| format!("the {} reader made a mistake, which is a bug in holdsup: {e}", self.name))?;
        let errors = j["errors"].as_array().into_iter().flatten().map(|e| Problem {
            file: e["file"].as_str().unwrap_or("").to_owned(),
            line: e["line"].as_u64().unwrap_or(1),
            message: e["message"].as_str().unwrap_or("").to_owned(),
        });
        let s = self.start(self.runner, root, files, "runner")?;
        Ok(Project {
            module,
            errors: errors.collect(),
            sources: j["sources"].as_array().into_iter().flatten().filter_map(|s| s.as_str().map(PathBuf::from)).collect(),
            runner: RunnerCommand { limit_memory: true, apart: false, program: s.program, args: s.args, cwd: root.to_owned(), env: s.env, timeout: patience(timeout), setup: j.get("setup").cloned() },
            raw: j["module"].take(),
        })
    }
}

/// JSON that may be nested as deep as code is. `main` has the stack for that.
fn nested(text: &[u8]) -> Result<Json, String> {
    const LEVELS: usize = 2000;
    let (mut depth, mut quoted, mut escaped) = (0usize, false, false);
    for b in text {
        match b {
            _ if escaped => escaped = false,
            b'\\' if quoted => escaped = true,
            b'"' => quoted = !quoted,
            b'[' | b'{' if !quoted => depth += 1,
            b']' | b'}' if !quoted => depth = depth.saturating_sub(1),
            _ => {}
        }
        if depth > LEVELS {
            return Err(format!("it is nested more than {LEVELS} levels deep"));
        }
    }
    let mut d = serde_json::Deserializer::from_slice(text);
    d.disable_recursion_limit();
    let mut values = d.into_iter();
    match (values.next(), values.next()) {
        (Some(Ok(j)), None) => Ok(j),
        (Some(Err(e)), _) | (_, Some(Err(e))) => Err(e.to_string()),
        _ => Err("there has to be exactly one value".into()),
    }
}

fn contract(c: &Json) -> Result<vir::Contract, String> {
    let text = |j: &Json, k: &str| j[k].as_str().map(str::to_owned).ok_or_else(|| format!("`{k}` is missing in {j}"));
    let nothing = |why: &str| vir::Refusal { function: String::new(), file: String::new(), line: 0, reason: why.to_owned() };
    let rules = |k: &str| -> Result<Vec<vir::Rule>, String> {
        let all = c[k].as_array().into_iter().flatten();
        all.map(|r| Ok(vir::Rule { name: text(r, "name")?, text: text(r, "text")?, function: Err(nothing("only tested")) })).collect()
    };
    let inputs = c["inputs"].as_array().into_iter().flatten().map(|p| {
        let name = p[0].as_str().ok_or("an input has no name")?;
        Ok((name.to_owned(), vir::parse_domain(&p[1]).map_err(|e| format!("the range for `{name}`: {e}"))?))
    });
    let label = text(c, "label")?;
    Ok(vir::Contract {
        id: text(c, "id")?,
        function_name: label.clone(),
        label,
        function: Err(nothing("only tested")),
        file: text(c, "file")?,
        line: c["line"].as_u64().unwrap_or(1) as u32,
        inputs: inputs.collect::<Result<_, String>>()?,
        requires: rules("requires")?,
        ensures: rules("ensures")?,
        may_fail: c["may_fail"].as_str().map(|t| vir::Rule { name: "may fail".into(), text: t.to_owned(), function: Err(nothing("only tested")) }),
        unroll: 0,
        timeout_ms: 0,
        trusted: vec![],
    })
}

/// Proof files under `paths`, by language, or only those of one language. Each path must have some.
pub fn find(root: &Path, paths: &[String], only: Option<&str>) -> Result<Vec<(&'static Language, Vec<PathBuf>)>, String> {
    let (mut files, mut loose) = (Vec::new(), Vec::new());
    let all = [".".to_owned()];
    let project = sys::real(root).map_err(|e| format!("can't read {}: {e}", root.display()))?;
    for p in if paths.is_empty() { &all[..] } else { paths } {
        let full = root.join(p);
        if !full.exists() {
            return Err(format!("there is no `{p}`"));
        }
        if full.is_file() && language_of(&full).is_none() {
            return Err(format!("`{p}` is not a proof file. Their names end with one of: {}", LANGUAGES.iter().map(|l| l.endings[0]).collect::<Vec<_>>().join(", ")));
        }
        // The path can come to this project through a link, as `/var` on macOS. The rules in it have the same ids then.
        let inside = full.ancestors().find(|d| sys::real(d).is_ok_and(|d| d == project)).and_then(|d| full.strip_prefix(d).ok());
        let full = inside.map_or(full.clone(), |rest| root.join(rest));
        let before = files.len();
        walk(&full, only, &mut vec![project.clone()], &mut files, &mut loose)?;
        if files.len() == before && !paths.is_empty() {
            return Err(format!("there are no proof files in `{p}`"));
        }
    }
    files.sort();
    files.dedup();
    if !loose.is_empty() {
        let texts: Vec<String> = files.iter().filter_map(|f| std::fs::read(f).ok()).map(|t| String::from_utf8_lossy(&t).into_owned()).collect();
        for f in &loose {
            let stem = f.file_stem().unwrap_or_default().to_string_lossy();
            if let Some(l) = by_ending(f).filter(|_| !texts.iter().any(|t| t.contains(&*stem))) {
                let shown = f.components().collect::<PathBuf>();
                let shown = sys::slashed(shown.strip_prefix(root.components().collect::<PathBuf>()).unwrap_or(&shown));
                let shown = engine::texts::in_line(&shown);
                eprintln!("holdsup: `{shown}` has a contract, and no proof file mentions it. If none loads it, that contract is not checked. Proof files for {} have names that end with `{}`", l.name, l.endings[0]);
            }
        }
    }
    // Links can lead to a file twice. In one Rust package that is still one file, while other packages have their own contracts from it.
    let mut seen = std::collections::HashSet::new();
    files.retain(|f| {
        let package = f.ancestors().find(|d| d.join("Cargo.toml").is_file());
        language_of(f).is_none_or(|l| l.dir != "rust") || sys::real(f).map_or(true, |real| seen.insert((package.map(Path::to_owned), real)))
    });
    let mut out: Vec<(&Language, Vec<PathBuf>)> = Vec::new();
    for f in files {
        let l = language_of(&f).expect("only proof files are kept");
        match out.iter_mut().find(|(o, _)| o.dir == l.dir) {
            Some((_, fs)) => fs.push(f),
            None => out.push((l, vec![f])),
        }
    }
    Ok(out)
}

pub fn is_proof(p: &Path) -> bool {
    language_of(p).is_some()
}

pub fn language_of(p: &Path) -> Option<&'static Language> {
    let name = p.file_name()?.to_str()?;
    LANGUAGES.iter().find(|l| l.endings.iter().any(|e| name.ends_with(e)))
}

/// Next to these settings, tools write folders with these names, and put other people's code into those. Anywhere else, a folder with
/// such a name is the project's own.
const MADE: &[(&str, &[&str], &[&str])] = &[
    ("package.json", &["build", "dist"], &[]),
    ("pyproject.toml", &["build", "dist"], &[]),
    ("setup.py", &["build", "dist"], &[]),
    ("go.mod", &[], &["vendor"]),
    ("composer.json", &[], &["vendor"]),
    ("Cargo.toml", &["target"], &["vendor"]),
    ("pom.xml", &["target"], &[]),
    ("build.sbt", &["target"], &[]),
    ("build.gradle", &["build"], &[]),
    ("build.gradle.kts", &["build"], &[]),
    ("CMakeLists.txt", &["build"], &[]),
    ("Makefile", &["build"], &[]),
    ("pubspec.yaml", &["build"], &[]),
    ("dune-project", &["_build"], &[]),
    ("mix.exs", &["_build"], &["deps"]),
];

/// Whether git has files of this folder. Then people wrote them, whatever it is called.
fn tracked(p: &Path, folder: &str) -> bool {
    let out = sys::run(sys::command("git").arg("-C").arg(p).args(["ls-files", "-z", "--", folder]));
    out.is_ok_and(|o| o.status.success() && !o.stdout.is_empty())
}

/// The language of any file with code.
pub fn by_ending(p: &Path) -> Option<&'static Language> {
    let name = p.file_name()?.to_str()?;
    let end = name[name.rfind('.')?..].to_ascii_lowercase();
    // Files of these languages that never are proof files.
    let dir = match &*end {
        ".h" | ".hh" | ".hpp" | ".hxx" => "c",
        ".pyw" => "python",
        ".pm" | ".t" => "perl",
        ".kts" => "kotlin",
        ".ex" => "elixir",
        ".sc" => "scala",
        _ => "",
    };
    LANGUAGES.iter().find(|l| l.dir == dir || l.endings.iter().any(|e| e.to_ascii_lowercase().ends_with(&end)))
}

/// The language of a file with contracts that doesn't have the name of a proof file, such as `price_proofs.py` or `price.contract.ts`, and
/// whether that has to be a mistake. A header or a helper can be fine: a proof file can load it.
fn misnamed(p: &Path, only: Option<&str>) -> Option<(&'static Language, bool)> {
    let has = |text: &str, word: &str| text.to_ascii_lowercase().contains(word);
    let proof = has(p.file_name()?.to_str()?, "proof");
    let l = by_ending(p).filter(|l| only.is_none_or(|o| o == l.dir))?;
    let header = p.extension()?.to_ascii_lowercase().to_str()?.starts_with('h') && l.dir == "c";
    let text = String::from_utf8(std::fs::read(p).ok()?).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned());
    if !text.contains("oldsup") {
        return None;
    }
    let any = |indented: bool| if l.dir == "java" { java_contract(&text) } else { any_contract(&text, l.dir, indented) };
    if (proof || !header) && (proof && has(&text, "contract") || any(false)) { Some((l, true)) } else { any(true).then_some((l, false)) }
}

/// Whether a file gets holdsup's library, and a line of it starts with a contract. Helpers that proof files share don't have such a line,
/// unless it is `indented`.
// ponytail: only looks at how lines start.
fn any_contract(text: &str, dir: &str, indented: bool) -> bool {
    // Elsewhere, an indented line is in a helper, or in a text.
    let inside = ["kotlin", "dart", "swift", "scala", "ocaml", "haskell", "csharp"].contains(&dir);
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let words = |s: &str| -> Vec<String> { s.split(|c| !is_word(c)).filter(|w| !w.is_empty()).map(str::to_owned).collect() };
    let of_holdsup = |s: &str| words(s).iter().any(|w| w.eq_ignore_ascii_case("holdsup"));
    let library = |line: &str| {
        let l = line.trim_start().to_ascii_lowercase().replace("# include", "#include");
        let comment = ["//", "/*", "*", "--", "%"].iter().any(|c| l.starts_with(c)) || l.starts_with('#') && !l.starts_with("#include");
        let gets = ["import", "from ", "use ", "using ", "require", "include", "library(", "open ", "extern crate ", "alias ", "holdsup.proofs"].iter().any(|w| l.contains(w));
        // `h "holdsup"` in the list of imports of a Go file.
        let named = ["\"holdsup\"", "\"github.com/derpx06/holdsup/frontends/go\""];
        !comment && l.contains("holdsup") && (gets || named.iter().any(|n| l.trim_end().strip_suffix(n).is_some_and(|b| b.trim_end().chars().all(|c| is_word(c) || c == '.'))))
    };
    // Whole imports, which can have several lines, and the names in them.
    let lines: Vec<&str> = text.lines().collect();
    let depth = |part: &[&str]| part.iter().flat_map(|l| l.chars()).map(|c| i32::from("({".contains(c)) - i32::from(")}".contains(c))).sum::<i32>();
    let imports: Vec<String> = (0..lines.len())
        .filter(|&i| library(lines[i]) && of_holdsup(lines[i]))
        .map(|i| {
            let (mut from, mut to) = (i, i + 1);
            while from > 0 && depth(&lines[from..to]) < 0 {
                from -= 1;
            }
            while to < lines.len() && depth(&lines[from..to]) > 0 {
                to += 1;
            }
            lines[from..to].join(" ")
        })
        .collect();
    let modules: Vec<String> = imports.iter().flat_map(|i| words(i)).collect();
    let known = |head: &str| of_holdsup(head) || words(head).first().is_some_and(|w| modules.contains(w));
    // `contract as prove`, `contract: prove`, `prove = h.contract`
    let first = |s: &str| words(s).into_iter().next();
    let renamed = imports.iter().flat_map(|i| i.match_indices("contract").map(|(at, w)| i[at + w.len()..].trim_start()).collect::<Vec<_>>());
    let mut aliases: Vec<String> = renamed.filter_map(|r| ["as ", ":", "=>"].iter().find_map(|a| r.strip_prefix(a)).filter(|r| !r.starts_with(':')).and_then(first)).collect();
    aliases.extend(lines.iter().filter_map(|l| {
        let (name, value) = l.split_once('=')?;
        let head = value.trim_end_matches([';', ' ']).strip_suffix("contract")?.trim_end().strip_suffix(['.', ':', '\\'])?;
        if known(head) { words(name).pop() } else { None }
    }));
    let calls = |l: &str| {
        let own = ["contract", "Contract", "CONTRACT"].into_iter().chain(aliases.iter().map(String::as_str));
        let after = own.filter_map(|w| l.strip_prefix(w));
        after.into_iter().any(|rest| {
            // `contract (f, ...)`
            let next = rest.trim_start();
            ["(", "!(", "!{", "! {", "! ("].iter().any(|s| next.starts_with(s)) || next != rest && ["\"", "&", "\\&", "method(", "method "].iter().any(|s| next.starts_with(s))
        })
    };
    let start = |line: &'_ str| -> String {
        let line = if indented { line.trim_start() } else { line };
        let l = if inside { line.split_once(" = [").map_or(line, |x| x.1).trim_start_matches([' ', '\t', '[', ',']) } else { line };
        // `/** The price. */ contract(`
        let l = l.strip_prefix("/*").and_then(|l| l.split_once("*/")).map_or(l, |(_, rest)| rest.trim_start());
        l.strip_prefix("var _ = ").unwrap_or(l).to_owned()
    };
    // `h.contract(` and `holdsup.Contract(`
    let contract = |line: &&str| {
        let l = start(line);
        calls(&l) || l.split_once('.').is_some_and(|(m, rest)| !m.is_empty() && m.chars().all(is_word) && calls(rest))
    };
    // `\Holdsup\contract(` and `Holdsup::contract(` need no import.
    let by_full_name = |line: &&str| {
        let l = start(line);
        let head = l.find("contract").or_else(|| l.find("Contract")).map_or("", |i| &l[..i]);
        let rest = &l[head.len()..];
        // `holdsup . contract(`
        let head = head.split_inclusive(['.', ':', '\\']).map(|p| p.trim_start().split_once(char::is_whitespace).filter(|x| [".", ":", "\\"].contains(&x.1.trim_start())).map_or(p.trim().to_owned(), |x| x.0.to_owned() + x.1.trim_start())).collect::<String>();
        let plain = !l.starts_with(char::is_whitespace) && !head.contains(char::is_whitespace) && !["#", "//", "--"].iter().any(|c| head.starts_with(c));
        plain && head.ends_with(['.', ':', '\\']) && known(&head) && calls(rest)
    };
    lines.iter().any(by_full_name)
        || lines.iter().any(|l| library(l))
            && (lines.iter().any(contract)
                || dir == "csharp" && csharp_contract(text, &imports)
                // Zig's contracts have no word of their own.
                || dir == "zig" && lines.iter().any(|l| l.trim_start().starts_with("pub const inputs")))
}

/// Whether there is an annotation `@Contract` from holdsup outside of comments and texts.
fn java_contract(text: &str) -> bool {
    let named = |rest: &str| {
        let rest = rest.trim_start();
        let rest = rest.strip_prefix("holdsup").map_or(rest, |r| r.trim_start().trim_start_matches('.').trim_start());
        rest.strip_prefix("Contract").is_some_and(|r| !r.starts_with(|c: char| c.is_alphanumeric() || c == '_' || c == '$'))
    };
    text.contains("holdsup") && code_only(text).split('@').skip(1).any(named)
}

/// Whether there is an attribute `[Proof]` outside of comments and texts.
fn csharp_contract(text: &str, imports: &[String]) -> bool {
    let code: String = code_only(text).split_whitespace().collect();
    // `using P = Holdsup.ProofAttribute;`
    let alias = |i: &String| i.trim_start().strip_prefix("using ").and_then(|i| i.split_once('=')).filter(|x| x.1.contains("Holdsup.Proof")).map(|x| x.0.trim().to_owned());
    if imports.iter().filter_map(alias).any(|a| code.contains(&format!("[{a}]"))) {
        return true;
    }
    code.match_indices("Proof").any(|(i, w)| {
        let before = code[..i].strip_suffix("Holdsup.").unwrap_or(&code[..i]);
        let after = &code[i + w.len()..];
        let after = after.strip_prefix("Attribute").unwrap_or(after);
        before.ends_with('[') && after.starts_with([']', ',']) || before.ends_with(',') && after.starts_with(']')
    })
}

/// Java or C# without what is in comments and texts.
fn code_only(text: &str) -> String {
    let (mut out, mut rest) = (String::new(), text);
    while let Some(i) = rest.find(['"', '\'', '/']) {
        let (before, from) = rest.split_at(i);
        out.push_str(before);
        let Some((open, close)) = [("//", "\n"), ("/*", "*/"), ("\"\"\"", "\"\"\""), ("\"", "\""), ("'", "'")].into_iter().find(|(o, _)| from.starts_with(o)) else {
            out.push('/');
            rest = &from[1..];
            continue;
        };
        // In C#, a backslash is an ordinary character in `@"..."`, and such a text can have several lines.
        let verbatim = before.ends_with('@') || before.ends_with("@$");
        let (escapes, one_line) = (!open.starts_with('/') && !verbatim, open.len() == 1 && !verbatim);
        let (body, mut escaped) = (&from[open.len()..], false);
        let end = body.char_indices().find_map(|(j, c)| {
            if std::mem::take(&mut escaped) {
                return None;
            }
            escaped = escapes && c == '\\';
            if body[j..].starts_with(close) { Some(j + close.len()) } else { (one_line && c == '\n').then_some(j) }
        });
        out.push_str(if open.starts_with('/') { " " } else { "\"\"" });
        rest = &body[end.unwrap_or(body.len())..];
    }
    out + rest
}

/// A proof file in a folder that is skipped, if one turns up soon. What a package manager fetched has those of other people.
/// `left` is how many files it may still look at, because a link can lead to the whole disk. It is 0 if that was not enough.
/// `seen` has the real places that were looked into, because links can lead in circles.
/// Those in `asked` are looked for there: a cache of a build tool can have links back to the project.
fn skipped_proof(p: &Path, only: Option<&str>, asked: &Path, left: &mut usize, seen: &mut Vec<PathBuf>) -> Option<PathBuf> {
    let place = sys::real(p).ok()?;
    if seen.contains(&place) {
        return None;
    }
    seen.push(place);
    let mut inner = Vec::new();
    for e in std::fs::read_dir(p).ok()?.flatten() {
        *left = left.checked_sub(1)?;
        let (path, name) = (e.path(), e.file_name());
        if path.is_dir() {
            let name = name.to_string_lossy();
            if !name.starts_with('.') && name != "site-packages" && !installed(p, &name) {
                inner.push(path);
            }
        } else if language_of(&path).is_some_and(|l| only.is_none_or(|o| o == l.dir)) && !(e.file_type().is_ok_and(|t| t.is_symlink()) && sys::real(&path).is_ok_and(|f| f.starts_with(asked))) {
            return Some(path);
        }
    }
    inner.sort();
    inner.iter().find_map(|d| skipped_proof(d, only, asked, left, seen))
}

/// Whether the folder of this name in `p` is one that a tool of a project there made, or put things of other people into.
fn made(p: &Path, name: &str, fetched: bool) -> bool {
    MADE.iter().any(|m| (if fetched { m.2 } else { m.1 }).contains(&name) && p.join(m.0).is_file()) || !fetched && out_dir(p).as_deref() == Some(name)
}

/// The folder next to `tsconfig.json` that the compiler writes into, as far as its `outDir` says.
// ponytail: goes by the line, so a value that another settings file brings in isn't seen. Its files are then checked, which hides nothing.
fn out_dir(p: &Path) -> Option<String> {
    let text = std::fs::read_to_string(p.join("tsconfig.json")).ok()?;
    let line = text.lines().map(str::trim_start).filter(|l| !l.starts_with("//")).find(|l| l.contains("\"outDir\""))?;
    let value = line.split_once("\"outDir\"")?.1.split('"').nth(1)?;
    Some(value.trim_start_matches("./").trim_end_matches('/').to_owned())
}

fn installed(p: &Path, name: &str) -> bool {
    ["node_modules", "__pycache__"].contains(&name) || made(p, name, true) || p.join(name).join("pyvenv.cfg").is_file()
}

/// Go builds nothing in folders with these names, unless somebody names the folder.
fn unbuilt(folder: &Path) -> bool {
    folder.file_name().is_some_and(|n| n == "testdata" || n.to_string_lossy().starts_with('_'))
}

/// `above` are the real places of the project, of the folder that was asked for, and of the folders on the way to this one. A link back to one of them would lead in circles.
/// `loose` gets files that aren't proof files and have contracts, which can be fine.
fn walk(p: &Path, only: Option<&str>, above: &mut Vec<PathBuf>, out: &mut Vec<PathBuf>, loose: &mut Vec<PathBuf>) -> Result<(), String> {
    if p.is_file() {
        if language_of(p).is_some_and(|l| only.is_none_or(|o| o == l.dir)) {
            out.push(p.components().collect());
        }
        return Ok(());
    }
    let unread = |e: std::io::Error| format!("can't look for proof files in {}: {e}", p.display());
    above.push(sys::real(p).map_err(unread)?);
    for e in std::fs::read_dir(p).map_err(unread)? {
        let e = e.map_err(unread)?;
        let name = e.file_name();
        let name = name.to_string_lossy();
        // A link to a folder counts if that is in the same project. Anywhere else, it could lead to the whole disk.
        let link = e.file_type().is_ok_and(|t| t.is_symlink()) && !e.path().is_file();
        let to = if link { sys::real(&e.path()).ok() } else { None };
        // CI often keeps caches in the project, and holdsup's own has copies of proof files.
        let cache = crate::work::cache_dir().is_some_and(|c| c.file_name() == Some(&e.file_name()) && sys::real(&c).is_ok_and(|c| sys::real(&e.path()).is_ok_and(|e| e == c)));
        if link && to.is_none() && !name.starts_with('.') && language_of(&e.path()).is_some_and(|l| only.is_none_or(|o| o == l.dir)) {
            return Err(format!("`{}` is a link that leads nowhere, so nothing in that proof file would be checked. Repair the link or delete it", sys::slashed(e.path().strip_prefix(&above[0]).unwrap_or(&e.path()))));
        }
        if name == ".git" || cache || installed(p, &name) || link && to.as_ref().is_none_or(|to| to.starts_with(&above[0]) && above.iter().any(|d| d.starts_with(to))) {
            continue;
        }
        let away = to.is_some_and(|to| !to.starts_with(&above[0]));
        let hidden = name.starts_with('.');
        let wanted = e.path().is_dir() || language_of(&e.path()).is_some_and(|l| only.is_none_or(|o| o == l.dir));
        if hidden && !(wanted && tracked(p, &name)) {
            continue;
        }
        if hidden && !e.path().is_dir() {
            eprintln!("holdsup: `{}` is not checked, because it is a hidden file. Name it to check it", engine::texts::in_line(&sys::slashed(&e.path().components().collect::<PathBuf>())));
            continue;
        }
        if away || hidden || made(p, &name, false) && !tracked(p, &name) {
            let mut left = 100_000;
            if let Some(f) = skipped_proof(&e.path(), only, above.get(1).unwrap_or(&above[0]), &mut left, &mut vec![above[0].clone()]) {
                let why = if away { "that is a link out of the project" } else if hidden { "it is in a hidden folder" } else { "a build tool made that folder, as far as git knows" };
                eprintln!("holdsup: `{}` is not checked, because {why}. Name it to check it", engine::texts::in_line(&sys::slashed(&f)));
            } else if left == 0 {
                eprintln!("holdsup: `{}` is not checked, because there are too many files to look for contracts in all of them. Name it to check it", engine::texts::in_line(&sys::slashed(&e.path())));
            }
            continue;
        }
        if e.path().is_dir() || language_of(&e.path()).is_some() {
            walk(&e.path(), only, above, out, loose)?;
        } else if let Some((l, wrong)) = misnamed(&e.path(), only).filter(|(l, _)| l.dir != "go" || !above[2..].iter().any(|d| unbuilt(d))) {
            if !wrong {
                loose.push(e.path());
                continue;
            }
            let p = above.last().map_or(p, |d| d).join(&*name);
            let p = p.strip_prefix(&above[0]).unwrap_or(&p);
            let proof = name.to_ascii_lowercase().contains("proof");
            let hint = if proof { "If it isn't one, take `proof` out of its name" } else { "It has a contract" };
            return Err(format!("`{}` looks like a proof file, but nothing in it would be checked: the names of those for {} must end with `{}`. {hint}", sys::slashed(p), l.name, l.endings[0]));
        }
    }
    above.pop();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn white_space_does_not_hide_a_contract() {
        for (dir, text) in [
            ("python", "from holdsup import contract\ncontract (f, inputs={})"),
            ("python", "import holdsup\nholdsup . contract(f, inputs={})"),
            ("python", "import holdsup as h\nh .contract  (f, inputs={})"),
            ("python", "import holdsup\nprove = holdsup . contract\nprove (f, inputs={})"),
            ("typescript", "import * as h from \"holdsup\";\nh. contract (f, {});"),
            ("go", "import \"holdsup\"\nvar _ = holdsup . Contract (f)"),
            ("go", "import (\n\t\"github.com/derpx06/holdsup/frontends/go\"\n)\nvar _ = holdsup . Contract (f)"),
            ("php", "require 'holdsup.php';\n\\Holdsup \\ contract ('f');"),
            ("perl", "use Holdsup;\ncontract  \\&f, inputs => [];"),
            ("ruby", "require 'holdsup'\nHoldsup :: contract (method(:f))"),
            ("ruby", "require 'holdsup'\ncontract  method(:f)"),
            ("lua", "local h = require 'holdsup'\nh . contract (f, {})"),
            ("c", "#include <holdsup.h>\nCONTRACT (f) {\n}"),
            ("rust", "use holdsup::contract;\ncontract ! (f, {});"),
            ("rust", "use holdsup::contract;\nholdsup :: contract! (f, {});"),
            ("csharp", "using Holdsup;\nclass A {\n  [ Holdsup . Proof ]\n  void F() {}\n}"),
        ] {
            assert!(any_contract(text, dir, false), "{dir}: {text}");
        }
        // In a loop or a helper it is only worth a notice.
        for (dir, text) in [("lua", "local h = require 'holdsup'\nfor _, most in ipairs({ 1 }) do\n  h.contract(f, {})\nend"), ("python", "import holdsup\nfor most in [1]:\n    holdsup . contract (f)"), ("ruby", "require 'holdsup'\n[1].each do |most|\n\tHoldsup::contract(method(:f))\nend")] {
            assert!(!any_contract(text, dir, false) && any_contract(text, dir, true), "{dir}: {text}");
        }
        assert!(java_contract("import holdsup.*;\nclass A {\n  @ holdsup . Contract (unroll = 3)\n  void f() {}\n}"));
        for text in ["import holdsup\nThe contract (f) says so", "import holdsup\ncontractor (f)", "import holdsup\ncontract = 1", "import other\nother . contract (f)", "import holdsup\n# holdsup . contract (f)"] {
            assert!(!any_contract(text, "python", false), "{text}");
        }
    }
}
