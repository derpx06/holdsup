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
/// What Go programs import.
const GO: &str = "github.com/derpx06/holdsup/frontends/go";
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
    let found = langs::find(root, &[], None);
    if let Err(e) = &found {
        out.push(one("this project's proof files", true, Err(e.clone())));
    }
    let used: Vec<&str> = found.unwrap_or_default().iter().map(|f| f.0.dir).collect();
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

/// The test file that runs a project's contracts.
struct Hook {
    file: String,
    text: String,
    run: &'static str,
    install: &'static str,
    /// Whether the project has the library that the file imports.
    ready: bool,
}

/// `None` for a language whose test file the user writes, as its page in the skill shows.
fn hook(root: &Path, dir: &str, library: &str) -> Option<Hook> {
    let read = |f: &str| std::fs::read_to_string(root.join(f)).unwrap_or_default();
    let hook = |file: &str, text: String, run, install, ready| Some(Hook { file: file.into(), text, run, install, ready });
    match dir {
        "typescript" => {
            let package: serde_json::Value = serde_json::from_str(&read("package.json")).unwrap_or_default();
            let has = |name: &str| ["dependencies", "devDependencies"].iter().any(|k| !package[k][name].is_null());
            let import = |from: &str| format!("import {{ checkContracts }} from \"holdsup/{from}\";\n\ncheckContracts(\".\");\n");
            let (file, text, run) = if has("vitest") {
                ("contracts.test.ts", import("vitest"), "npx vitest run")
            } else if has("jest") {
                // Jest's own way of loading files is `require`, which a package of modules only allows in a .cjs file. Before version 30,
                // Jest doesn't look at those, so there the file has to be a module.
                let major = |v: &serde_json::Value| v.as_str()?.trim_start_matches(|c: char| !c.is_ascii_digit()).split('.').next()?.parse::<u32>().ok();
                let installed: serde_json::Value = serde_json::from_str(&read("node_modules/jest/package.json")).unwrap_or_default();
                let version = major(&installed["version"]).or_else(|| ["dependencies", "devDependencies"].iter().find_map(|k| major(&package[k]["jest"])));
                let required = "const { checkContracts } = require(\"holdsup/jest\");\n\ncheckContracts(\".\");\n".to_string();
                match package["type"] == "module" {
                    // Jest runs a module only with this flag, which the project's own tests of that kind need too.
                    true if version.is_some_and(|v| v < 30) => ("contracts.test.js", import("jest"), "NODE_OPTIONS=--experimental-vm-modules npx jest"),
                    true => ("contracts.test.cjs", required, "npx jest"),
                    false => ("contracts.test.js", required, "npx jest"),
                }
            } else {
                ("contracts.test.mjs", import("node"), "node --test")
            };
            hook(file, text, run, "npm install --save-dev holdsup", has("holdsup"))
        }
        "python" => {
            let manifests = ["pyproject.toml", "setup.py", "requirements.txt", "requirements-dev.txt"].map(read).concat();
            // Installed in a folder of the project, such as its .venv, or named as something that it needs.
            let ready = manifests.contains("holdsup") || library.strip_prefix("python=").is_some_and(|p| Path::new(p).starts_with(root));
            let (text, run) = if manifests.contains("pytest") {
                ("from holdsup.testing import check_contracts\n\ntest_contracts = check_contracts(\".\")\n".to_string(), "pytest")
            } else {
                ("from holdsup.testing import ContractTests\n\n\nclass TestContracts(ContractTests):\n    paths = [\".\"]\n".to_string(), "python -m unittest")
            };
            hook("test_contracts.py", text, run, "pip install holdsup", ready)
        }
        "go" => {
            // The package of the folder, so that the test file can stand next to its code. Go knows which of its files count.
            let mut go = std::process::Command::new("go");
            let listed = go.args(["list", "-e", "-mod=readonly", "-f", "{{.Name}}", "."]).current_dir(root).output().ok();
            let package = listed.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).filter(|p| !p.is_empty());
            let package = package.map_or("contracts_test".into(), |p| format!("{p}_test"));
            let text = format!("package {package}\n\nimport (\n\t\"testing\"\n\n\t\"{GO}/holdsuptest\"\n)\n\nfunc TestContracts(t *testing.T) {{ holdsuptest.Check(t, \"./...\") }}\n");
            let run = if root.join("vendor").is_dir() { "go mod vendor && go test ./..." } else { "go test ./..." };
            hook("contracts_test.go", text, run, "go get github.com/derpx06/holdsup/frontends/go", read("go.mod").contains(GO))
        }
        "rust" => hook(
            "tests/contracts.rs",
            "#[test]\nfn contracts() {\n    holdsup::check(\".\", &[]);\n}\n".into(),
            "cargo test",
            "cargo add --dev holdsup && cargo add --optional holdsup",
            read("Cargo.toml").contains("holdsup"),
        ),
        _ => None,
    }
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
    (&["go.mod", "go.work"], "go", "", ""),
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
        writeln!(f, "{gap}.holdsup/").map_err(|e| format!("can't write .gitignore: {e}"))?;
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
    let library = std::env::var("HOLDSUP_LIBRARY").unwrap_or_default();
    // A project is of a language if it has a file that says so. Without any, it is the language whose package started holdsup.
    let mut found: Vec<_> = STARTS.iter().filter(|s| s.0.iter().any(|m| root.join(m).is_file())).collect();
    if found.is_empty() {
        found = STARTS.iter().filter(|s| library.starts_with(&format!("{}=", s.1))).collect();
    }
    if found.is_empty() {
        out += "\nNo language found here. holdsup looks for files such as package.json, pyproject.toml or go.mod.\n";
    }
    for (_, dir, file, start) in found {
        let l = LANGUAGES.iter().find(|l| l.dir == *dir);
        out += &format!("\n{}: put contracts in files whose names end with {}\n", l.map_or("Rust", |l| l.name), l.map_or("_proof.rs", |l| l.endings[0]));
        if !file.is_empty() {
            out += &format!("For a function `applyDiscount` that could be {file}:\n\n{start}\n");
        }
        let examples = langs::home().join("examples").join(dir);
        let examples = if examples.is_dir() { examples.display().to_string() } else { format!("https://github.com/derpx06/holdsup/tree/main/examples/{dir}") };
        out += &format!("More examples: {examples}\n");
        if *dir == "go" && !root.join("go.mod").is_file() && root.join("go.work").is_file() {
            out += "\nThis folder has a go.work and no go.mod, so run `holdsup init` in each module's folder to get its test file.\n";
            continue;
        }
        let Some(h) = hook(root, dir, &library) else { continue };
        if !h.ready {
            // A test file that imports what isn't there would break the project's tests.
            out += &format!("\nTo run the contracts with your tests, first: {}\nThen run `holdsup init` again, and it writes {}.\n", h.install, h.file);
            continue;
        }
        let full = root.join(&h.file);
        std::fs::create_dir_all(full.parent().expect("inside the project")).map_err(|e| e.to_string())?;
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&full) {
            Ok(mut f) => {
                f.write_all(h.text.as_bytes()).map_err(|e| format!("can't write {}: {e}", h.file))?;
                out += &format!("\nWrote {}. It checks every contract when `{}` runs it. If your test settings name which files run, check that this is one.\n", h.file, h.run);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("can't write {}: {e}", h.file)),
        }
    }
    Ok(out + "\nThen run `holdsup check`. `holdsup doctor` tells you if a tool is missing.\n")
}
