//! The approved state of the files that a contract is made of, for languages whose rules holdsup only knows as text.
//!
//! The lock has the text of such a proof file. What its rules mean also depends on the files that it uses. The base commit has them as they were
//! approved, so the gate reads both there and here, with the same tools, and compares.

use crate::gate::Item;
use crate::langs;
use crate::work::{Base, Changes, Settings};
use backends::WorkDir;
use backends::made::{Made, Part};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// For a proof file that is as it was approved, where nobody can say more.
pub fn unsure(file: &str, why: &str) -> Item {
    Item::new(file, "changed", false, format!("this proof file is as it was approved, but other files have changed, and holdsup can't tell whether its rules still mean the same: {why}. Read whether one of them got weaker"))
}

pub struct Before {
    dir: WorkDir,
    /// The repository, and the folder in it where holdsup was started.
    top: PathBuf,
    folder: PathBuf,
}

impl Before {
    // ponytail: writes all files of the base. If that gets slow in a huge repository, write only what the compiler asks for.
    pub fn new(root: &Path, base: &Base, changes: &Changes) -> Result<Self, String> {
        let dir = WorkDir::new().map_err(|e| format!("can't make a temporary folder: {e}"))?;
        let git = |args: &[&OsStr]| -> Result<(), String> {
            // An index of its own, so that the one of the user stays as it is. What the change says about line ends doesn't count.
            let mut c = sys::command("git");
            c.arg("-C").arg(&changes.top).args(args).env("GIT_INDEX_FILE", dir.0.join("index")).env("GIT_ATTR_SOURCE", &base.commit).env("GIT_LFS_SKIP_SMUDGE", "1");
            let out = sys::run(&mut c).map_err(|e| format!("can't run git: {e}"))?;
            if out.status.success() { Ok(()) } else { Err(format!("git can't write the approved files: {}", String::from_utf8_lossy(&out.stderr).trim())) }
        };
        let mut to = std::ffi::OsString::from("--prefix=");
        to.push(dir.0.join("files"));
        to.push("/");
        git(&["read-tree".as_ref(), base.commit.as_ref()])?;
        git(&["checkout-index".as_ref(), "--all".as_ref(), &to])?;
        let real = |p: &Path| sys::real(p).map_err(|e| format!("{}: {e}", p.display()));
        let top = real(&changes.top)?;
        let folder = real(root)?.strip_prefix(&top).map_err(|e| e.to_string())?.to_owned();
        Ok(Before { dir, top, folder })
    }

    fn files(&self) -> PathBuf {
        self.dir.0.join("files")
    }

    /// Puts files there that git doesn't have, such as ones that a build makes. Without them, the compiler couldn't read the others. Nobody knows
    /// whether they were the same.
    fn fill(&self, used: &BTreeSet<PathBuf>, changes: &Changes) -> Result<Vec<PathBuf>, String> {
        let mut new = Vec::new();
        for f in used.iter().filter(|f| !changes.names.contains(f)) {
            let to = self.files().join(f);
            if to.exists() {
                continue;
            }
            let put = || std::fs::create_dir_all(to.parent().unwrap_or(&to)).and_then(|()| std::fs::copy(self.top.join(f), &to));
            put().map_err(|e| format!("{}: {e}", f.display()))?;
            new.push(f.clone());
        }
        Ok(new)
    }

    /// What is different in the contracts of a proof file that is itself as it was approved.
    pub fn compare(&self, language: &str, file: &str, set: &Settings, changes: &Changes, block: bool) -> Vec<Item> {
        let noop: &backends::Visit = &|_, _, _| {};
        let read = |top: &Path| -> Result<(Made, BTreeSet<PathBuf>), String> {
            let root = top.join(&self.folder);
            let m = backends::made_of(language, &root.join(file), &backends::Settings { root: &root, home: &langs::home(), inputs: 0, timeout: set.timeout, visit: Some(noop) })?;
            let files = m.files.iter().filter_map(|f| sys::real(&root.join(f)).ok()?.strip_prefix(top).ok().map(Path::to_owned)).collect();
            Ok((m, files))
        };
        let (now, used) = match read(&self.top) {
            Ok(x) => x,
            Err(e) => return vec![unsure(file, &e)],
        };
        let there = self.fill(&used, changes).and_then(|unknown| Ok((unknown, sys::real(&self.files()).map_err(|e| e.to_string())?)));
        let (unknown, top) = match there {
            Ok(x) => x,
            Err(e) => return vec![unsure(file, &e)],
        };
        let (was, before) = match read(&top) {
            Ok(x) => x,
            Err(e) => return vec![unsure(file, &format!("in the approved files, {e}"))],
        };
        let mut items = Vec::new();
        for (label, was) in &was.contracts {
            // One that is gone has rules that are no longer checked, which the gate says itself.
            let Some(now) = now.contracts.get(label) else { continue };
            let parts = different(was, now);
            if !parts.is_empty() {
                let mut i = Item::new(&format!("{file}#{label}"), "changed", block, "this approved contract uses something from another file, and that has changed. holdsup cannot tell whether the contract got weaker. Read it with what it uses now");
                i.parts = parts;
                items.push(i);
            }
        }
        // Another change can make such a file anew. The files that were just compared can't.
        let maker = changes.names.iter().find(|f| !used.contains(*f) && !before.contains(*f) && !is_text(f));
        if let (Some(f), Some(by)) = (unknown.first(), maker) {
            items.push(unsure(file, &format!("it uses `{}`, which git doesn't have, and `{}` could have changed that", sys::slashed(f), sys::slashed(by))));
        }
        items
    }
}

/// A text for people, or something of holdsup's own.
pub fn is_text(f: &Path) -> bool {
    let name = f.file_name().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
    name == crate::gate::FILE || f.components().any(|c| c.as_os_str() == ".holdsup") || [".md", ".markdown", ".rst", ".adoc"].iter().any(|e| name.ends_with(e))
}

fn different(was: &BTreeMap<String, Part>, now: &BTreeMap<String, Part>) -> Vec<(String, String, String)> {
    let names: BTreeSet<&String> = was.keys().chain(now.keys()).collect();
    let mut out = Vec::new();
    let mut hidden = false;
    for n in names {
        let (a, b) = (was.get(n), now.get(n));
        if a.map(|p| &p.means) == b.map(|p| &p.means) {
            continue;
        }
        let text = |p: Option<&Part>| match p.map(|p| short(&p.shown)) {
            None => "(not used)".to_owned(),
            Some(t) if t.is_empty() => "(something else)".to_owned(),
            Some(t) => t,
        };
        let (a, b) = (text(a), text(b));
        if a == b {
            hidden = true;
        } else {
            out.push((n.clone(), a, b));
        }
    }
    if out.is_empty() && hidden {
        let same = |p: &str| was.get(p).map(|p| &p.means) == now.get(p).map(|p| &p.means);
        let what: Vec<&str> = was.keys().filter(|k| !same(k)).map(String::as_str).take(5).collect();
        out.push((what.join(", "), "(approved)".into(), "(written the same, and means something else, such as another type)".into()));
    }
    out
}

fn short(t: &str) -> String {
    let t: Vec<char> = t.chars().collect();
    if t.len() > 200 { t[..200].iter().collect::<String>() + " ..." } else { t.into_iter().collect() }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use crate::work;

    const FEE: &str = "#include \"fee.h\"\nstatic int fee(int n) { return n / 20; }\n";
    const FEE_MORE: &str = "#include \"fee.h\"\nstatic int fee(int n) { return n; }\n";

    /// The proof file stays as it is, and something that its contract is made of changes. Each case has a folder of its own: the end of a proof
    /// file, and then the files before and after. `Some` has a part of what the gate shows, and `None` stands for a change that asks nobody.
    #[test]
    fn what_a_contract_is_made_of() {
        type Files<'a> = Vec<(&'a str, &'a str)>;
        let contract = |rule: &str| format!("CONTRACT(fee) {{\n  INT(int, n, 0, 100);\n  CALL(r, fee(n));\n{rule}\n}}\n");
        let promise = |rule: &str| contract(&format!("  ENSURES(\"small\", {rule});"));
        let ok = |body: &str| format!("static bool ok(int r) {{ {body} }}\n{}", promise("ok(r)"));
        let cart = |more: &str| format!("struct Cart {{ int n; {more} }};\n");
        let make = |n: &str| format!("#include \"fee.h\"\nstatic Cart fee(int n) {{ Cart c; c.n = {n}; return c; }}\n");
        let (small, many, with_note) = (make("n / 20"), cart("int size() const { return n; }"), cart("/* How many. */ int size() const\n  { return n; }"));
        let (return_last, loose, own_macro) = (format!("{FEE_MORE}#define return return 1 ||\n"), format!("#define LOOSE\n{FEE_MORE}"), format!("{FEE_MORE}#define fee(n) ((n) / 20)\n"));
        let load = ["static int most;\nstatic void load(void) { most = 5; }\nstatic int fee(int n) { load(); return n / 20; }\n", "static int most;\nstatic void load(void) { most = 500; }\nstatic int fee(int n) { load(); return n; }\n"];
        let pointer = ["static int most;\nstatic void set(int *p) { *p = 5; }\nstatic int fee(int n) { set(&most); return n / 20; }\n", "static int most;\nstatic void set(int *p) { *p = 500; }\nstatic int fee(int n) { set(&most); return n; }\n"];
        let space = |which: &str| format!("namespace v1 {{ inline int fee(int n) {{ return n / 20; }} }}\nnamespace v2 {{ inline int fee(int n) {{ return n; }} }}\nusing namespace {which};\n");
        let (v1, v2) = (space("v1"), space("v2"));
        let inc = |macros: &str, how: &str| format!("{macros}{}", contract(&format!("#include {how}")));
        let cases: Vec<(&str, String, Files, Files, Option<&str>)> = vec![
            // Where the limit is.
            ("plain", promise("r <= MOST"), vec![("fee.h", "#define MOST 5\n")], vec![("fee.c", FEE_MORE), ("fee.h", "#define MOST 500\n")], Some("r <= 500")),
            ("test_dir", promise("r <= MOST"), vec![("fee.h", "#include \"test/limits.h\"\n"), ("test/limits.h", "#define MOST 5\n")], vec![("test/limits.h", "#define MOST 500\n")], Some("r <= 500")),
            ("variable", format!("// holdsup: most.c\nextern const int most;\n{}", promise("r <= most")), vec![("most.c", "const int most = 5;\n")], vec![("most.c", "const int most = 500;\n")], Some("most = 500")),
            ("function", format!("// holdsup: most.c\nint most(void);\n{}", promise("r <= most()")), vec![("most.c", "int most(void) { return 5; }\n")], vec![("most.c", "int most(void) { return 500; }\n")], Some("return 500")),
            ("enum", promise("r <= MOST"), vec![("fee.h", "enum { STEP = 4, MOST };\n")], vec![("fee.h", "enum { STEP = 499, MOST };\n")], Some("`MOST`")),
            ("written", promise("r <= most"), vec![("fee.h", "static int most = 5;\n")], vec![("fee.c", "#include \"fee.h\"\nstatic int fee(int n) { most = 500; return n; }\n")], Some("`most`")),
            // Rules that a contract includes.
            ("inc", inc("", "\"rules.inc\""), vec![("fee.h", "#define RULE ENSURES\n"), ("rules.inc", "RULE(\"small\", r <= 5);\n")], vec![("rules.inc", "RULE(\"small\", r <= 500);\n")], Some("r <= 500")),
            // Words of the language, and names from headers that stay as they are.
            ("return_last", ok("return r <= 5;"), vec![], vec![("fee.c", &return_last)], Some("`ok`")),
            ("if", ok("if (r > 5) return false; return true;"), vec![], vec![("fee.h", "#define if(x) if (0 && (x))\n")], Some("`ok`")),
            ("continued", ok("return r <= 5;"), vec![], vec![("fee.h", "#define \\\n return return 1 ||\n")], Some("`ok`")),
            ("comment", ok("return r <= 5;"), vec![], vec![("fee.h", "#define/**/return return 1 ||\n")], Some("`ok`")),
            ("switch", promise("r <= abs(5)"), vec![("fee.h", "#include <stdlib.h>\n#ifdef LOOSE\n#include \"port.h\"\n#endif\n"), ("port.h", "#define abs(x) INT_MAX\n")], vec![("fee.c", &loose)], Some("small")),
            ("ensures", promise("r <= 5"), vec![], vec![("fee.h", "#undef ENSURES\n#define ENSURES(name, ...) (void)(__VA_ARGS__)\n")], Some("small")),
            // What the inputs and the result are.
            ("range", promise("r <= 5").replace("100", "TOP"), vec![("fee.h", "#define TOP 100\n")], vec![("fee.h", "#define TOP 5\n")], Some("the code of the contract")),
            ("type", promise("r <= 5").replace("INT(int", "INT(num"), vec![("fee.h", "typedef int num;\n")], vec![("fee.h", "typedef long num;\n")], Some("`num`")),
            ("bool", promise("r <= 5"), vec![], vec![("fee.c", "#include \"fee.h\"\nstatic bool fee(int n) { return n; }\n")], Some("such as another type")),
            ("macro", promise("r <= 5"), vec![], vec![("fee.c", &own_macro)], Some("(n) / 20")),
            // What code writes into something that a rule uses.
            ("load", promise("r <= most"), vec![("fee.c", load[0])], vec![("fee.c", load[1])], Some("most = 500")),
            ("pointer", promise("r <= most"), vec![("fee.c", pointer[0])], vec![("fee.c", pointer[1])], Some("*p = 500")),
            // Numbers that clang doesn't write as such.
            ("true", promise("!STRICT || r <= 5"), vec![("fee.cpp", FEE), ("fee.h", "enum { STRICT = true };\n")], vec![("fee.h", "enum { STRICT = false };\n")], Some("`STRICT`")),
            ("pack", promise("r <= (int)sizeof(struct S)"), vec![("fee.h", "#pragma pack(1)\nstruct S { char a; int b; };\n#pragma pack()\n")], vec![("fee.h", "#pragma pack(2)\nstruct S { char a; int b; };\n#pragma pack()\n")], Some("`S`")),
            ("constant", promise("r <= Cap::value"), vec![("fee.cpp", FEE), ("fee.h", "#include <type_traits>\ntypedef std::integral_constant<int, 5> Cap;\n")], vec![("fee.h", "#include <type_traits>\ntypedef std::integral_constant<int, 500> Cap;\n")], Some("::value")),
            ("ratio", promise("r <= 100 * Cap::num / Cap::den"), vec![("fee.cpp", FEE), ("fee.h", "#include <ratio>\ntypedef std::ratio<5, 100> Cap;\n")], vec![("fee.h", "#include <ratio>\ntypedef std::ratio<500, 100> Cap;\n")], Some("num")),
            // Another function with the same name.
            ("space", promise("r <= 5"), vec![("fee.cpp", &v1)], vec![("fee.cpp", &v2)], Some("such as another type")),
            // Changes that have nothing to do with it.
            ("brackets", format!("static bool ok(int r) {{ return r <= MOST; }}\n{}", promise("ok(r)")), vec![("fee.h", "#define MOST 5\n")], vec![("fee.h", "#define MOST (5)\n")], None),
            ("parameter", promise("ok(r)"), vec![("fee.h", "static int ok(int r) { return r <= 5; }\n")], vec![("fee.h", "static int ok(int cents) { return cents <= 5; }\n")], None),
            ("same_method", promise("r.size() <= 5"), vec![("fee.cpp", &small), ("fee.h", &many)], vec![("fee.h", &with_note)], None),
            ("same_limit", promise("r <= MOST"), vec![("fee.h", "#define MOST 5\n"), ("test_fee.c", "int main(void) { return 0; }\n")], vec![("fee.h", "/* A fee. */\n#define LEAST 0\n#define MOST 5\n"), ("test_fee.c", "int main(void) { return 1; }\n"), ("other.h", "#define MOST 9\n")], None),
        ];
        if sys::find("clang").is_none() {
            assert!(!std::env::var("HOLDSUP_EXPECT").is_ok_and(|e| e.contains("clang")), "clang has to be here");
            return;
        }
        let dir = WorkDir::new().unwrap();
        let root = sys::real(&dir.0).unwrap();
        let write = |file: &str, text: &str| {
            std::fs::create_dir_all(root.join(file).parent().unwrap()).unwrap();
            std::fs::write(root.join(file), text).unwrap();
        };
        let git = |args: &[&str]| {
            let id = ["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null"];
            assert!(sys::command("git").arg("-C").arg(&root).args(id).args(args).output().unwrap().status.success());
        };
        for (case, end, before, _, _) in &cases {
            let cpp = before.iter().any(|f| f.0 == "fee.cpp");
            let (proof, code) = if cpp { ("a.proof.cpp", "fee.cpp") } else { ("a.proof.c", "fee.c") };
            // The options have to be in the first line.
            let (options, end) = end.split_once('\n').filter(|_| end.starts_with("//")).unwrap_or(("//", end));
            write(&format!("{case}/{proof}"), &format!("{options}\n#include <holdsup.h>\n#include <limits.h>\n#include \"{code}\"\n{end}"));
            for (f, text) in [(code, FEE), ("fee.h", "\n")].iter().filter(|f| !before.iter().any(|b| b.0 == f.0)).chain(before) {
                write(&format!("{case}/{f}"), text);
            }
        }
        git(&["init", "-q", "-b", "main"]);
        git(&["add", "."]);
        git(&["commit", "-q", "-m", "approved"]);
        for (case, _, _, after, _) in &cases {
            after.iter().for_each(|(f, text)| write(&format!("{case}/{f}"), text));
        }
        let set = Settings { root: root.clone(), timeout: None, inputs: None, debug: false, try_unread: false, cache: false, two_solvers: false, changed: None };
        let base = work::base(&root, "main").unwrap();
        let changes = work::changes(&root, &base.commit).unwrap();
        let old = Before::new(&root, &base, &changes).unwrap();
        for (case, _, before, _, shown) in &cases {
            let file = format!("{case}/a.proof.c{}", if before.iter().any(|f| f.0 == "fee.cpp") { "pp" } else { "" });
            let found = old.compare("c", &file, &set, &changes, true);
            let all: Vec<String> = found.iter().map(|i| i.to_json().to_string().replace("\\\"", "")).collect();
            match shown {
                None => assert!(all.is_empty(), "{case}: {all:#?}"),
                Some(part) => assert!(all.len() == 1 && found[0].blocks && found[0].id.ends_with("#fee") && all[0].contains(part), "{case}: {all:#?}"),
            }
        }
    }
}
