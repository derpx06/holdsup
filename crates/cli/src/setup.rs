//! `holdsup init` and `holdsup doctor`.

use crate::langs::{self, LANGUAGES};
use crate::show::Style;
use engine::Verdict;
use serde_json::{Value as Json, json};
use std::io::Write as _;
use std::path::Path;

const AGENTS: &str = include_str!("../../../integrations/agents/AGENTS.md");
/// The skill for AI agents, by the path under `.claude/skills/holdsup/`.
const SKILL: &[(&str, &str)] = &[
    ("SKILL.md", include_str!("../../../integrations/skills/holdsup/SKILL.md")),
    ("references/c.md", include_str!("../../../integrations/skills/holdsup/references/c.md")),
    ("references/csharp.md", include_str!("../../../integrations/skills/holdsup/references/csharp.md")),
    ("references/dart.md", include_str!("../../../integrations/skills/holdsup/references/dart.md")),
    ("references/elixir.md", include_str!("../../../integrations/skills/holdsup/references/elixir.md")),
    ("references/go.md", include_str!("../../../integrations/skills/holdsup/references/go.md")),
    ("references/haskell.md", include_str!("../../../integrations/skills/holdsup/references/haskell.md")),
    ("references/java.md", include_str!("../../../integrations/skills/holdsup/references/java.md")),
    ("references/julia.md", include_str!("../../../integrations/skills/holdsup/references/julia.md")),
    ("references/kotlin.md", include_str!("../../../integrations/skills/holdsup/references/kotlin.md")),
    ("references/lua.md", include_str!("../../../integrations/skills/holdsup/references/lua.md")),
    ("references/ocaml.md", include_str!("../../../integrations/skills/holdsup/references/ocaml.md")),
    ("references/perl.md", include_str!("../../../integrations/skills/holdsup/references/perl.md")),
    ("references/php.md", include_str!("../../../integrations/skills/holdsup/references/php.md")),
    ("references/python.md", include_str!("../../../integrations/skills/holdsup/references/python.md")),
    ("references/r.md", include_str!("../../../integrations/skills/holdsup/references/r.md")),
    ("references/ruby.md", include_str!("../../../integrations/skills/holdsup/references/ruby.md")),
    ("references/rust.md", include_str!("../../../integrations/skills/holdsup/references/rust.md")),
    ("references/scala.md", include_str!("../../../integrations/skills/holdsup/references/scala.md")),
    ("references/swift.md", include_str!("../../../integrations/skills/holdsup/references/swift.md")),
    ("references/typescript.md", include_str!("../../../integrations/skills/holdsup/references/typescript.md")),
    ("references/zig.md", include_str!("../../../integrations/skills/holdsup/references/zig.md")),
];
const WORKFLOW: &str = include_str!("../../../integrations/github-action/holdsup.yml");

pub struct Check {
    pub name: String,
    pub ok: bool,
    /// Nothing works without it.
    pub needed: bool,
    pub detail: String,
}

impl Check {
    pub fn to_json(&self) -> Json {
        json!({"name": self.name, "ok": self.ok, "needed": self.needed, "detail": self.detail})
    }
    pub fn text(&self, st: Style) -> String {
        let (v, m) = if self.ok { (Verdict::Proven, "✓") } else if self.needed { (Verdict::Broken, "✗") } else { (Verdict::Unknown, "-") };
        format!("{} {:<26} {}", st.verdict(v, m), self.name, self.detail)
    }
}

/// The first line that a program prints about its version.
fn version(program: &str, args: &[&str]) -> Result<String, String> {
    let out = sys::run(sys::command(program).args(args)).map_err(|_| format!("`{program}` is not installed"))?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    let line = text.lines().map(str::trim).find(|l| l.chars().any(|c| c.is_ascii_digit())).unwrap_or("").to_owned();
    if out.status.success() { Ok(line) } else { Err(format!("`{program}` does not run: {}", text.lines().next().unwrap_or(""))) }
}

/// The programs that each language needs, by its folder.
fn tools(dir: &str) -> &'static [(&'static str, &'static [&'static str])] {
    match dir {
        "typescript" => &[("node", &["--version"])],
        "python" => &[("python3", &["--version"])],
        "go" => &[("go", &["version"])],
        "ruby" => &[("ruby", &["--version"])],
        "php" => &[("php", &["--version"])],
        "lua" => &[("lua", &["-v"])],
        "perl" => &[("perl", &["--version"])],
        "csharp" => &[("dotnet", &["--version"])],
        "c" => &[("cc", &["--version"]), ("clang", &["--version"]), ("cbmc", &["--version"])],
        "java" => &[("javac", &["-version"]), ("jbmc", &["--version"])],
        "rust" => &[("cargo", &["--version"]), ("cargo-kani", &["--version"])],
        "kotlin" => &[("kotlinc", &["-version"])],
        "dart" => &[("dart", &["--version"])],
        "elixir" => &[("elixir", &["--version"])],
        "swift" => &[("swiftc", &["--version"])],
        "julia" => &[("julia", &["--version"])],
        "r" => &[("Rscript", &["--version"])],
        "scala" => &[("scalac", &["-version"])],
        "ocaml" => &[("ocamlopt", &["-version"])],
        "haskell" => &[("ghc", &["--version"])],
        "zig" => &[("zig", &["version"])],
        _ => &[],
    }
}

/// With `all`, also looks for the tools of languages that the project has no proof files for.
pub fn doctor(root: &Path, all: bool) -> Result<Vec<Check>, String> {
    let one = |name: &str, needed: bool, r: Result<String, String>| Check { name: name.into(), ok: r.is_ok(), needed, detail: r.unwrap_or_else(|e| e) };
    let home = langs::home();
    let mut out = vec![
        one("holdsup", true, Ok(env!("CARGO_PKG_VERSION").into())),
        one("its own files", true, if home.join("frontends").is_dir() { Ok(home.display().to_string()) } else { Err("not found. Set HOLDSUP_HOME to the folder that holds `frontends`".into()) }),
        one("solver", true, smt::solve::Solver::version(&langs::z3())),
        one("git, for gate and --changed", false, version("git", &["--version"])),
    ];
    let used: Vec<&str> = langs::find(root, &[], None)?.iter().map(|f| f.0.dir).collect();
    for l in LANGUAGES.iter().filter(|l| all || used.contains(&l.dir)) {
        for (program, args) in tools(l.dir) {
            let own = ["bin", ".tools/cbmc/usr/bin", ".tools/kani/bin"].iter().find_map(|d| sys::in_folder(&home.join(d), program));
            let path = own.unwrap_or_else(|| if *program == "python3" { sys::python() } else { program.into() }).display().to_string();
            let set = std::env::var(format!("HOLDSUP_{}", program.to_uppercase())).unwrap_or(path);
            out.push(one(&format!("{}: {program}", l.name), used.contains(&l.dir), version(&set, args)));
        }
        if l.dir == "c" && cfg!(target_os = "linux") {
            out.push(one(&format!("{}: MemorySanitizer", l.name), false, backends::second_run()));
        }
    }
    Ok(out)
}

/// What marks a project of each language, and what a first proof file looks like.
const STARTS: &[(&[&str], &str, &str, &str)] = &[
    (
        &["package.json", "tsconfig.json"],
        "typescript",
        "price.proof.ts",
        "import { contract, int } from \"holdsup\";\nimport { applyDiscount } from \"./price\";\n\ncontract(applyDiscount, {\n  inputs: { price: int(0, 1_000_000), off: int(0, 100) },\n  ensures: {\n    \"never negative\": (result) => result >= 0,\n  },\n});",
    ),
    (
        &["pyproject.toml", "setup.py", "requirements.txt"],
        "python",
        "price_proof.py",
        "from holdsup import contract, ints\nfrom price import apply_discount\n\ncontract(\n    apply_discount,\n    inputs={\"price\": ints(0, 1_000_000), \"off\": ints(0, 100)},\n    ensures={\"never negative\": lambda result: result >= 0},\n)",
    ),
    (&["go.mod"], "go", "", ""),
    (&["Cargo.toml"], "rust", "", ""),
    (&["pom.xml", "build.gradle"], "java", "", ""),
    (&["build.gradle.kts"], "kotlin", "", ""),
    (&["Gemfile"], "ruby", "", ""),
    (&["composer.json"], "php", "", ""),
    (&["pubspec.yaml"], "dart", "", ""),
    (&["mix.exs"], "elixir", "", ""),
    (&["Package.swift"], "swift", "", ""),
    (&["CMakeLists.txt", "Makefile"], "c", "", ""),
];

/// Never changes a file that is already there, except for a line in `.gitignore`.
pub fn init(root: &Path, ci: bool, agents: bool) -> Result<String, String> {
    let mut out = String::new();
    let ignore = root.join(".gitignore");
    let old = std::fs::read_to_string(&ignore).unwrap_or_default();
    if !old.lines().any(|l| [".holdsup", ".holdsup/", "/.holdsup", "/.holdsup/"].contains(&l.trim())) {
        let gap = if old.is_empty() || old.ends_with('\n') { "" } else { "\n" };
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&ignore).map_err(|e| format!("can't write .gitignore: {e}"))?;
        write!(f, "{gap}.holdsup/\n").map_err(|e| format!("can't write .gitignore: {e}"))?;
        out += "Added .holdsup/ to .gitignore\n";
    }
    let mut files: Vec<(String, &str)> = Vec::new();
    if ci {
        files.push((".github/workflows/holdsup.yml".into(), WORKFLOW));
    }
    if agents {
        files.push(("AGENTS.md".into(), AGENTS));
        files.extend(SKILL.iter().map(|(p, t)| (format!(".claude/skills/holdsup/{p}"), *t)));
    }
    for (path, text) in files {
        let full = root.join(&path);
        std::fs::create_dir_all(full.parent().expect("inside the project")).map_err(|e| e.to_string())?;
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&full) {
            Ok(mut f) => {
                f.write_all(text.as_bytes()).map_err(|e| format!("can't write {path}: {e}"))?;
                out += &format!("Wrote {path}\n");
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && std::fs::read_to_string(&full).is_ok_and(|old| old == text) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => out += &format!("{path} is already there, so it stays as it is. Add this to it:\n\n{text}\n"),
            Err(e) => return Err(format!("can't write {path}: {e}")),
        }
    }
    let found: Vec<_> = STARTS.iter().filter(|s| s.0.iter().any(|m| root.join(m).is_file())).collect();
    if found.is_empty() {
        out += "\nNo language found here. holdsup looks for files such as package.json, pyproject.toml or go.mod.\n";
    }
    for (_, dir, file, start) in found {
        let l = LANGUAGES.iter().find(|l| l.dir == *dir);
        out += &format!("\n{}: put contracts in files whose names end with {}\n", l.map_or("Rust", |l| l.name), l.map_or("_proof.rs", |l| l.endings[0]));
        if !file.is_empty() {
            out += &format!("For a function `applyDiscount` that could be {file}:\n\n{start}\n");
        }
        out += &format!("More examples: {}\n", langs::home().join("examples").join(dir).display());
    }
    Ok(out + "\nThen run `holdsup check`. `holdsup doctor` tells you if a tool is missing.\n")
}
