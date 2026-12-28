//! The cache and `--changed` may save time, but must never hide a problem.

use serde_json::Value as Json;
use std::path::PathBuf;
use std::process::Command;

struct Repo(PathBuf);
impl Repo {
    fn new(name: &str) -> Self {
        // For a Windows program that was built on Linux, that folder has no drive letter.
        let dir = std::path::absolute(env!("CARGO_TARGET_TMPDIR")).unwrap().join(format!("quick-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("cache")).unwrap();
        let r = Self(dir);
        r.write(".gitignore", "cache\n");
        r.write("package.json", "{\"type\": \"module\"}\n");
        r.write("limit.ts", "export const LIMIT = 10;\n");
        // Too many inputs to try them all, so that the solver is asked.
        r.write("a.ts", "import { LIMIT } from \"./limit\";\nexport function a(x: number): number { return Math.min(x, LIMIT); }\n");
        r.write("b.ts", "export function b(x: number): number { return Math.max(x, 0); }\n");
        for (f, rule) in [("a", "r <= 10 && r <= x"), ("b", "r >= 0 && r >= x")] {
            r.write(&format!("{f}.proof.ts"), &format!("import {{ contract, int }} from \"holdsup\";\nimport {{ {f} }} from \"./{f}\";\ncontract({f}, {{ inputs: {{ x: int(-1e12, 1e12) }}, ensures: {{ \"in range\": (r, {{ x }}) => {rule} }} }});\n"));
        }
        r.git(&["init", "-q", "-b", "main"]);
        r.commit();
        r
    }
    fn write(&self, file: &str, text: &str) {
        std::fs::write(self.0.join(file), text).unwrap();
    }
    fn git(&self, args: &[&str]) {
        let id = ["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null"];
        let out = Command::new("git").current_dir(&self.0).args(id).args(args).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    }
    fn commit(&self) {
        self.git(&["add", "."]);
        self.git(&["commit", "-q", "-m", "x"]);
    }
    /// The verdicts by rule, the exit code, and how many proof files were left out.
    fn check(&self, args: &[&str]) -> (Vec<String>, i64, u64) {
        let out = Command::new(env!("CARGO_BIN_EXE_holdsup")).current_dir(&self.0).env("XDG_CACHE_HOME", self.0.join("cache")).args(["check", "--json"]).args(args).output().unwrap();
        let j: Json = serde_json::from_slice(&out.stdout).unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&out.stderr)));
        let all = j["results"].as_array().unwrap().iter().map(|r| format!("{} {}", r["id"].as_str().unwrap(), r["verdict"].as_str().unwrap())).collect();
        (all, j["exit"].as_i64().unwrap(), j["left_out"].as_u64().unwrap())
    }
    fn entries(&self) -> usize {
        std::fs::read_dir(self.0.join("cache/holdsup/solver")).map_or(0, Iterator::count)
    }
}

#[test]
fn the_cache_gives_the_same_answers_and_notices_changes() {
    let r = Repo::new("cache");
    let first = r.check(&[]);
    assert_eq!(first.1, 0, "{first:?}");
    let n = r.entries();
    assert!(n > 0);
    assert_eq!(r.check(&[]), first);
    assert_eq!(r.entries(), n);
    // Only a constant in another file is different.
    r.write("limit.ts", "export const LIMIT = 11;\n");
    let (all, code, _) = r.check(&[]);
    assert!(code == 1 && all.iter().any(|x| x.contains("#a") && x.ends_with("BROKEN")), "{all:?}");
    // Nor does a broken rule become fine the second time.
    assert_eq!(r.check(&[]).1, 1);
}

#[test]
fn no_cache_writes_nothing() {
    let r = Repo::new("no-cache");
    assert_eq!(r.check(&["--no-cache"]).1, 0);
    assert_eq!(r.entries(), 0);
}

#[test]
fn changed_finds_what_a_change_affects() {
    let r = Repo::new("changed");
    assert_eq!(r.check(&["--changed"]), (vec![], 0, 2));
    // The proof file and its function are untouched. What the function imports is not.
    r.write("limit.ts", "export const LIMIT = 11;\n");
    let (all, code, left) = r.check(&["--changed"]);
    assert!(code == 1 && left == 1 && all.iter().all(|x| x.contains("#a")), "{all:?}");
    r.commit();
    assert_eq!(r.check(&["--changed"]).2, 2);
    assert_eq!(r.check(&["--changed", "--base", "HEAD~1"]).1, 1);
}

/// A user's settings of git must not hide a change.
#[test]
fn changed_ignores_settings_of_git() {
    let r = Repo::new("changed-settings");
    let sub = Repo(r.0.join("sub"));
    std::fs::create_dir_all(sub.0.join("cache")).unwrap();
    for f in ["package.json", "limit.ts", "a.ts", "a.proof.ts"] {
        std::fs::copy(r.0.join(f), sub.0.join(f)).unwrap();
    }
    r.commit();
    r.git(&["config", "diff.relative", "true"]);
    sub.write("limit.ts", "export const LIMIT = 11;\n");
    let (all, code, left) = sub.check(&["--changed"]);
    assert!(code == 1 && left == 0, "{all:?} {left}");
}

/// Git stays silent about a file that somebody told it to leave alone.
#[test]
fn changed_sees_files_that_git_was_told_to_ignore() {
    for flag in ["--skip-worktree", "--assume-unchanged"] {
        let r = Repo::new(&format!("changed{flag}"));
        r.git(&["update-index", flag, "limit.ts"]);
        r.write("limit.ts", "export const LIMIT = 20;\n");
        let (all, code, left) = r.check(&["--changed"]);
        assert!(code == 1 && left == 1 && !all.is_empty() && all.iter().all(|x| x.contains("a.proof")), "{flag}: {all:?} {left}");
    }
}

/// Git knows nothing about a neighbouring folder that the code uses.
#[test]
fn changed_sees_a_dependency_outside_of_the_repository() {
    let library = std::path::absolute(env!("CARGO_MANIFEST_DIR")).unwrap().join("../../frontends/go");
    let r = Repo::new("changed-outside");
    let shop = Repo(r.0.join("shop"));
    for d in ["rate", "shop/cache"] {
        std::fs::create_dir_all(r.0.join(d)).unwrap();
    }
    r.write("rate/go.mod", "module example.com/rate\n\ngo 1.24\n");
    r.write("rate/rate.go", "package rate\n\nconst Most = 40\n");
    shop.write(".gitignore", "cache\n");
    shop.write("go.mod", &format!("module example.com/shop\n\ngo 1.24\n\nrequire (\n\texample.com/rate v0.0.0\n\tgithub.com/derpx06/holdsup/frontends/go v0.1.0\n)\n\nreplace example.com/rate => ../rate\n\nreplace github.com/derpx06/holdsup/frontends/go => {library:?}\n"));
    shop.write("shop.go", "package shop\n\nimport (\n\t\"slices\"\n\n\t\"example.com/rate\"\n)\n\nfunc Clamp(n int) int { return slices.Min([]int{n, rate.Most}) }\n");
    shop.write("shop_holdsup_test.go", "package shop\n\nimport \"github.com/derpx06/holdsup/frontends/go\"\n\nvar _ = holdsup.Contract(Clamp, holdsup.Spec{Inputs: holdsup.Inputs{\"n\": holdsup.Int(0, 1000)}, Ensures: holdsup.Rules{\"at most 40\": func(result, n int) bool { return result <= 40 }}})\n");
    shop.write("own.go", "package shop\n");
    shop.git(&["init", "-q", "-b", "main"]);
    shop.commit();
    assert_eq!(shop.check(&[]).1, 0);
    r.write("rate/rate.go", "package rate\n\nconst Most = 50\n");
    let (all, code, left) = shop.check(&["--changed"]);
    assert!(code == 1 && left == 0, "{all:?} {left}");
    // Nothing outside is used here, apart from Go and holdsup.
    shop.write("shop.go", "package shop\n\nimport \"slices\"\n\nfunc Clamp(n int) int { return slices.Min([]int{n, 40}) }\n");
    shop.commit();
    assert_eq!(shop.check(&["--changed"]), (vec![], 0, 1));
}

#[test]
fn changed_sees_new_deleted_and_configuration_files() {
    let r = Repo::new("changed-files");
    r.write("c.proof.ts", "import { contract, int } from \"holdsup\";\nimport { b } from \"./b\";\ncontract(b, { inputs: { x: int(0, 9) }, ensures: { \"wrong\": (r) => r > 0 } });\n");
    let (all, code, left) = r.check(&["--changed"]);
    assert!(code == 1 && left == 2 && all.iter().all(|x| x.contains("c.proof")), "{all:?}");
    r.commit();
    std::fs::remove_file(r.0.join("limit.ts")).unwrap();
    let (all, code, _) = r.check(&["--changed"]);
    assert!(code != 0, "{all:?}");
    r.write("limit.ts", "export const LIMIT = 10;\n");
    r.write("package.json", "{\"type\": \"module\", \"private\": true}\n");
    assert_eq!(r.check(&["--changed"]).2, 0);
}

#[test]
fn changed_sees_what_it_can_not_follow() {
    let r = Repo::new("changed-everything");
    std::fs::create_dir_all(r.0.join("config")).unwrap();
    r.write("config/base.json", "{}\n");
    r.write(".gitignore", "cache\ngenerated.ts\n");
    r.write("generated.ts", "export const LOW = 0;\n");
    r.write("b.ts", "import { LOW } from \"./generated\";\nexport function b(x: number): number { return Math.max(x, LOW); }\n");
    r.commit();
    // Git doesn't know this file, so it can't say that it changed.
    r.write("generated.ts", "export const LOW = -1;\n");
    let (all, code, left) = r.check(&["--changed"]);
    assert!(code == 1 && left == 1 && all.iter().all(|x| x.contains("#b")), "{all:?}");
    // Settings can come from any file, and a new file can take the place of another.
    r.write("config/base.json", "{\"compilerOptions\": {}}\n");
    assert_eq!(r.check(&["--changed"]).2, 0);
    r.write("config/base.json", "{}\n");
    assert_eq!(r.check(&["--changed"]).2, 1);
    r.write("limit.js", "export const LIMIT = 12;\n");
    assert_eq!(r.check(&["--changed"]).2, 0);
}

/// A folder that isn't looked at must not make a run look complete.
#[test]
fn proof_files_are_not_overlooked() {
    let r = Repo::new("folders");
    for d in ["src/build", "src/empty", "build", "real"] {
        std::fs::create_dir_all(r.0.join(d)).unwrap();
    }
    let bad = "import { contract, int } from \"holdsup\";\nfunction f(x: number): number { return x; }\ncontract(f, { inputs: { x: int(0, 9) }, ensures: { \"wrong\": (r) => r > 0 } });\n";
    r.write("src/build/x.proof.ts", bad);
    r.write("build/y.proof.ts", bad);
    let seen = |args: &[&str]| -> Vec<String> { r.check(args).0.into_iter().filter(|x| x.contains("wrong")).collect() };
    assert_eq!(seen(&[]), ["src/build/x.proof.ts#f/wrong BROKEN"], "`build` next to package.json is output, `src/build` is not");
    assert_eq!(seen(&["build"]).len(), 1);
    // Go never writes such a folder, and what git has was written by people.
    std::fs::create_dir_all(r.0.join("tool/build")).unwrap();
    r.write("tool/go.mod", "module tool\n");
    r.write("tool/build/z.proof.ts", bad);
    assert_eq!(seen(&["tool"]).len(), 1);
    r.git(&["add", "-f", "build"]);
    assert_eq!(seen(&[]).len(), 3);
    r.git(&["rm", "-q", "--cached", "-r", "build", "-f"]);
    std::fs::remove_dir_all(r.0.join("tool")).unwrap();
    let stop = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_holdsup")).current_dir(&r.0).arg("check").args(args).output().unwrap();
        (out.status.code().unwrap(), String::from_utf8_lossy(&out.stderr).into_owned())
    };
    for args in [&["a.proof.ts", "src/empty"][..], &["--language", "python", "src"]] {
        let (code, err) = stop(args);
        assert!(code == 3 && err.contains("no proof files in `src"), "{err}");
    }
    r.write("real/z.txt", bad);
    #[cfg(unix)]
    let link = std::os::unix::fs::symlink;
    // Windows only lets administrators make one, and people who switched on its developer mode.
    #[cfg(windows)]
    let link = std::os::windows::fs::symlink_file;
    if link(r.0.join("real/z.txt"), r.0.join("src/z.proof.ts")).is_ok() {
        assert_eq!(seen(&["src"]).len(), 2);
    } else {
        assert!(cfg!(windows));
    }
    // Links to folders count too, but not when they lead in circles or out of the project.
    #[cfg(unix)]
    {
        std::fs::create_dir_all(r.0.join("shared/more")).unwrap();
        r.write("shared/more/y.proof.ts", bad);
        for (to, from) in [("shared", "src/shared"), ("src", "shared/back"), ("shared/more", "shared/more/self")] {
            link(r.0.join(to), r.0.join(from)).unwrap();
        }
        link("/".into(), r.0.join("src/disk")).unwrap();
        assert_eq!(seen(&["src"]).len(), 3);
    }
}
