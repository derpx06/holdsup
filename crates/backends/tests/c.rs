//! What a proof about C or C++ says it rests on. Where holdsup can't check them, `verdicts.rs` has the test.
#![cfg(target_os = "linux")]

use backends::{Settings, check};
use engine::Verdict::Proven;
use std::path::Path;

/// Other code could change these before the call, also code that the proof doesn't include.
#[test]
fn variables_that_last_are_an_assumption() {
    let home = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let d = std::env::temp_dir().join(format!("holdsup-c-lasting-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let rule = "#define T(n, e) static int f_##n(int x) { return (e) + 0 * x; } CONTRACT(n) { INT(int, x, 0, 5); CALL(r, f_##n(x)); ENSURES(\"one\", r == 1); }\n";
    let c = "static int rate = 1; int shared = 1; static const int FIXED = 1; static const char *word = \"a\"; static const char *const WORD = \"a\";
static int next(void) { static int calls = 1; return calls; }
static int by_pointer(void) { static int kept[2] = {1, 2}; int *p = kept; return *p; }
T(rate, rate) T(shared, shared) T(calls, next()) T(kept, by_pointer()) T(word, word[0] == 'a') T(fixed, FIXED) T(fixed_word, WORD[0] == 'a')\n";
    let cpp = "namespace shop { int rate = 1; } struct Till { static int open; }; int Till::open = 1; static const int FIXED = 1; static constexpr int LIMIT = 1;
T(rate, shop::rate) T(open, Till::open) T(fixed, FIXED) T(limit, LIMIT)\n";
    let named = |file: &str, code: &str| -> Vec<String> {
        let file = d.join(file);
        std::fs::write(&file, format!("#include <holdsup.h>\n{rule}{code}")).unwrap();
        let (reports, problems) = check("c", &[file], &Settings { root: &d, home: &home, inputs: 5, timeout: None, visit: None }).unwrap();
        assert!(problems.is_empty(), "{}", problems[0].message);
        assert!(reports.iter().all(|r| r.verdict == Proven), "{:?}", reports.iter().map(|r| (&r.function, &r.reason)).collect::<Vec<_>>());
        assert!(!reports.iter().flat_map(|r| &r.assumptions).any(|a| a.contains("__FILE__")), "nothing here asks for the name of a file");
        let says = |r: &&engine::Report| r.assumptions.iter().any(|a| a.starts_with("no other code changed") && a.contains(&format!("`{}`", r.function)));
        reports.iter().filter(|r| r.rule == "one").filter(says).map(|r| r.function.clone()).collect()
    };
    let found = [named("a.proof.c", c), named("a.proof.cpp", cpp)];
    std::fs::remove_dir_all(&d).unwrap();
    assert_eq!(found[0], ["rate", "shared", "calls", "kept", "word"]);
    assert!(found[1].contains(&"rate".to_owned()) && found[1].contains(&"open".to_owned()), "{:?}", found[1]);
}

/// What a proof says about a function that the proof file has instead of the real one, about the name of a file in the code, and about folders.
#[test]
fn what_else_is_assumed() {
    let home = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let d = std::env::temp_dir().join(format!("holdsup-c-assumed-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("price.c"), "int tax(int x);\nstatic int own(int x) { return x; }\nint price(int x) { static const char f[] = __FILE__; return own(x) + tax(x) + 0 * f[0]; }\n").unwrap();
    let file = d.join("a.proof.c");
    std::fs::write(&file, "#include <holdsup.h>\n#include \"price.c\"\nint tax(int x) { return x / 5; }\nCONTRACT(price) { INT(int, x, 0, 9); CALL(r, price(x)); ENSURES(\"not less\", r >= x); }\n").unwrap();
    let (reports, problems) = check("c", &[file], &Settings { root: &d, home: &home, inputs: 5, timeout: None, visit: None }).unwrap();
    std::fs::remove_dir_all(&d).unwrap();
    assert!(problems.is_empty() && reports.iter().all(|r| r.verdict == Proven), "{:?}", reports.iter().map(|r| &r.reason).collect::<Vec<_>>());
    let all = &reports[0].assumptions;
    for want in ["`tax` does what `a.proof.c` says", "through `__FILE__`", "with no -D, -U or -I"] {
        assert!(all.iter().any(|a| a.contains(want)), "{want} is not in {all:?}");
    }
    assert!(!all.iter().any(|a| a.contains("`own` does")), "{all:?}");
}

/// gcc 13 calls C23 `gnu2x`, and others don't know it at all. What wasn't compared can't be in the assumption. This fakes such compilers, and runs
/// itself again with each, because they are named in the environment.
#[test]
fn older_compilers() {
    use std::os::unix::fs::PermissionsExt;
    let home = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    if let Some(d) = std::env::var_os("HOLDSUP_OLD") {
        let (reports, _) = check("c", &[Path::new(&d).join("a.proof.c")], &Settings { root: Path::new(&d), home: &home, inputs: 5, timeout: None, visit: None }).unwrap();
        println!("{:?} {} {:?}", reports[0].verdict, reports[0].reason.as_deref().unwrap_or(""), reports[0].assumptions);
        return;
    }
    let d = std::env::temp_dir().join(format!("holdsup-c-old-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("a.c"), "#include <stdbool.h>\n#ifndef bool\n#define bool unsigned char\n#endif\nbool has(int flags, int one) { return flags & one; }\n").unwrap();
    std::fs::write(d.join("a.proof.c"), "// holdsup: a.c\n#include <holdsup.h>\nbool has(int flags, int one);\nCONTRACT(has) { INT(int, x, 0, 9); CALL(r, has(x, 1)); ENSURES(\"odd\", r == x % 2); }\n").unwrap();
    let mut said = Vec::new();
    for (i, without) in ["-std=gnu23", "-std=gnu23|-std=gnu2x", "-Os"].iter().enumerate() {
        let cc = d.join(format!("cc{i}"));
        std::fs::write(&cc, format!("#!/bin/sh\nfor a; do case $a in {without}) echo \"error: unrecognized command-line option '$a'\" >&2; exit 1;; esac; done\nexec gcc \"$@\"\n")).unwrap();
        std::fs::set_permissions(&cc, std::fs::Permissions::from_mode(0o755)).unwrap();
        let again = std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact", "older_compilers", "--nocapture"]).env("CC", &cc).env("HOLDSUP_OLD", &d).output().unwrap();
        said.push(String::from_utf8_lossy(&again.stdout).into_owned());
    }
    std::fs::remove_dir_all(&d).unwrap();
    assert!(said[0].contains("Unknown this line is other code with `-std=gnu2x`"), "{}", said[0]);
    assert!(said[1].contains("Proven") && said[1].contains("with -std=gnu11 or -std=gnu17, which all make the same of it, and with no -D, -U or -I. It was not compared with -std=gnu23"), "{}", said[1]);
    assert!(said[2].contains("Unknown your compiler doesn't know `-Os`"), "{}", said[2]);
}

/// On Ubuntu, clang can be there without its MemorySanitizer. gcc's sanitizers see less, so the prover has to notice everything by itself, and what
/// nobody looked for has to be said. This fakes such a clang in the same way.
#[test]
fn without_the_second_run() {
    use std::os::unix::fs::PermissionsExt;
    let home = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    if let Some(d) = std::env::var_os("HOLDSUP_ALONE") {
        let (reports, _) = check("c", &[Path::new(&d).join("a.proof.c")], &Settings { root: Path::new(&d), home: &home, inputs: 5, timeout: None, visit: None }).unwrap();
        reports.iter().filter(|r| r.rule == "never fails").for_each(|r| println!("{} {:?} {} {:?}", r.function, r.verdict, r.reason.as_deref().unwrap_or(""), r.assumptions));
        println!("doctor {:?}", backends::second_run());
        return;
    }
    let d = std::env::temp_dir().join(format!("holdsup-c-alone-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let clang = std::env::split_paths(&std::env::var_os("PATH").unwrap()).map(|p| p.join("clang")).find(|p| p.is_file()).unwrap();
    std::fs::write(d.join("clang"), format!("#!/bin/sh\ncase \"$*\" in -dumpversion) echo 97.1.2; exit;; *-fsanitize=memory*-o*) echo 'ld: cannot find libclang_rt.msan-x86_64.a: No such file' >&2; exit 1;; esac\nexec {} \"$@\"\n", clang.display())).unwrap();
    std::fs::set_permissions(d.join("clang"), std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(d.join("a.proof.c"), "#include <holdsup.h>
static int same(int x) { return x; }
CONTRACT(same) { INT(int, x, 0, 9); CALL(r, same(x)); }
static int around(int x) { int a[2] = {1, 2}, *p = &a[1]; if (x == 3) p = p + (size_t)-1; return *p; }
CONTRACT(around) { INT(int, x, 0, 5); CALL(r, around(x)); }
static int unset(int x) { int y; if (x > 0) y = x; return y; }
CONTRACT(unset) { INT(int, x, 0, 100); CALL(r, unset(x)); }\n").unwrap();
    let path = std::env::join_paths(std::iter::once(d.clone()).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap()))).unwrap();
    let again = std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact", "without_the_second_run", "--nocapture"]).env("PATH", path).env("HOLDSUP_ALONE", &d).output().unwrap();
    std::fs::remove_dir_all(&d).unwrap();
    let said = String::from_utf8_lossy(&again.stdout);
    let line = |start: &str| said.lines().find(|l| l.starts_with(start)).unwrap_or("nothing");
    for (start, want) in [("same Proven", "libclang-rt-97-dev"), ("same Proven", "cannot find libclang_rt.msan"), ("around ", "libclang-rt-97-dev"), ("unset Unknown", "libclang-rt-97-dev"), ("doctor Err", "compiler-rt")] {
        assert!(line(start).contains(want), "{start}: {want}\n{said}");
    }
    // Newer versions of gcc may see this one by themselves.
    assert!(!line("around ").starts_with("around Proven"), "{said}");
}

/// A contract or a rule that the preprocessor drops would never be checked, so holdsup says which one it is.
#[test]
fn nothing_gets_lost() {
    let home = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let d = std::env::temp_dir().join(format!("holdsup-c-lost-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("own.h"), "#undef ENSURES\n#define ENSURES(what, ...) ((void)0)\n").unwrap();
    std::fs::write(d.join("input.h"), "#undef INT\n#define INT(T, x, lo, hi) T x = (lo)\n").unwrap();
    std::fs::write(d.join("more.h"), "#ifdef MORE\nCONTRACT(more) { INT(int, x, 0, 9); CALL(r, x); ENSURES(\"same\", r == x); }\n#endif\n").unwrap();
    std::fs::write(d.join("half.h"), "#ifdef CONTRACT\n#define LIMIT 10\n#else\n#define LIMIT 1000\n#endif\nstatic int capped(int x) { return x > LIMIT ? LIMIT : x; }\n").unwrap();
    let good = "CONTRACT(good) { INT(int, x, 0, 9); CALL(r, x + 1); ENSURES(\"more\", r > x); }\n";
    let bad = "CONTRACT(tax) { INT(int, x, 0, 9); CALL(r, x + 1); ENSURES(\"less\", r < x); }\n";
    let said = |code: &str| -> String {
        let file = d.join("a.proof.c");
        std::fs::write(&file, format!("#include <holdsup.h>\n{code}")).unwrap();
        let (reports, problems) = check("c", &[file], &Settings { root: &d, home: &home, inputs: 5, timeout: None, visit: None }).unwrap();
        assert!(problems.is_empty() != reports.is_empty(), "{code}");
        problems.first().map_or("fine".to_owned(), |p| p.message.clone())
    };
    let got = [
        said(&format!("{good}#ifdef WITH_TAX\n{bad}#endif\n")),
        said(&format!("#ifdef WITH_TAX\n{bad}#endif\n")),
        said(&format!("#include \"own.h\"\n{good}")),
        said(&format!("#include \"input.h\"\n{good}")),
        said(&format!("{good}#include \"more.h\"\n")),
        said("CONTRACT(good) {\n  INT(int, x, 0, 9);\n  CALL(r, x + 1);\n#if 0\n  ENSURES(\"less\",\n    r < x);\n#endif\n  ENSURES(\"more\", r > x);\n}\n"),
        said(&format!("#define RULE(n, e) ENSURES(n, e)\n{good}#if 0\nCONTRACT(tax) {{ INT(int, x, 0, 9); CALL(r, x); RULE(\"less\", r < x); }}\n#endif\n")),
        said(&format!("{good}// CONTRACT(tax) {{ ENSURES(\"less\", 0); }}\n/* ENSURES(\"less\", 0);\n */\nstatic const char *help = \"CONTRACT(x)\";\n#define ALL(n) \\\n  CONTRACT(n) {{ INT(int, x, 0, 9); CALL(r, x); ENSURES(\"same\", \\\n    r == x); }}\nALL(a) ALL(b)\nCONTRACT(long_one, UNROLL(4),\n  SECONDS(9)) {{ INT(int, x, 0, 9); CALL(r,\n  x); ENSURES(\"same\",\n    r == x); ENSURES(\"small\", r < 10); }}\n")),
        said(&format!("#include \"half.h\"\n{good}")),
        said("CONTRACT(twice) { INT(int, x, 0, 200); CALL(r, x); ENSURES(\"in range\", r <= 100);\n  ENSURES(\n  \"in range\", r >= 0); }\n"),
        said("#define RULE(n, e) ENSURES(n, e)\nCONTRACT(twice) { INT(int, x, 0, 9); CALL(r, x); RULE(\"in range\", r <= 100); ENSURES(\"in range\", r >= 0); }\n"),
        said(&format!("{good}#define NEED(n, e) REQUIRES(n, e)\n#define SMALL(e) ENSURES(\"small\", (e) < 20)\nCONTRACT(often) {{ INT(int, x, 0, 9); NEED(\"a\", x > 0); NEED(\"a\", x < 9); CALL(r, x); SMALL(r); SMALL(r + 1);\n  for (int i = 0; i < 3; i++) ENSURES(\"more\", r + i > 0); }}\n")),
    ];
    std::fs::remove_dir_all(&d).unwrap();
    let want = ["`CONTRACT(tax` in line 4 ", "`CONTRACT(tax` in line 3 ", "`ENSURES(\"more\"` in line 3 ", "`INT(int` in line 3 ", "`CONTRACT(more` in line 2 ", "`ENSURES(\"less\"` in line 6 ", "`CONTRACT(tax` in line 5 ", "fine", "an `#if` asks for `CONTRACT`", "two rules of `twice` are called `in range`", "two rules of `twice` are called `in range`", "fine"];
    for (got, want) in got.iter().zip(want) {
        assert!(got.starts_with(want), "{got}\n  is not\n{want}");
    }
}

/// A contract that names a function, and gets a macro. A header of the project can also change words of the language in the lines of the proof file,
/// and the proof file can change what a header of the system says.
#[test]
fn macros_with_the_name_of_something_else() {
    let home = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let d = std::env::temp_dir().join(format!("holdsup-c-macros-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let said = |ending: &str, header: &str, code: &str, before: &str, after: &str, rule: &str| -> String {
        let file = d.join(format!("a.proof.{ending}"));
        std::fs::write(d.join("a.h"), header).unwrap();
        std::fs::write(d.join(format!("a.{ending}")), format!("#include <stdlib.h>\n#include <stdint.h>\n#include \"a.h\"\n{code}\n")).unwrap();
        std::fs::write(&file, format!("#include <holdsup.h>\n{before}\n#include \"a.{ending}\"\n{after}\nCONTRACT(fee) {{ INT(int, n, 0, 100); {rule}; }}\n")).unwrap();
        let (reports, problems) = check("c", &[file], &Settings { root: &d, home: &home, inputs: 5, timeout: None, visit: None }).unwrap();
        assert!(problems.is_empty(), "{}", problems[0].message);
        let r = reports.iter().find(|r| r.rule == "it").unwrap();
        format!("{:?} {}", r.verdict, r.reason.as_deref().unwrap_or(""))
    };
    let (fee, small, ok) = ("int fee(int n) { return n; }", "CALL(r, fee(n)); ENSURES(\"it\", r <= 5)", "CALL(r, fee(n)); ENSURES(\"it\", ok(r))");
    let helper = "static int ok(int r) { if (r > 5) return 0; return 1; }";
    let macro_fee = &format!("{fee}\n#define fee(n) ((n) / 20)");
    let mut wrong = Vec::new();
    let mut want = |what: &str, start: &str, got: String| if !got.starts_with(start) || !got.contains(if start == "Unknown" { what } else { "" }) { wrong.push(format!("{what}: {got}")) };
    for e in ["c", "cpp"] {
        want("`fee`", "Unknown", said(e, "", macro_fee, "", "", small));
        want("the function", "Proven", said(e, "", macro_fee, "", "", "CALL(r, (fee)(n)); ENSURES(\"it\", r == n)"));
        want("the function", "Broken", said(e, "", macro_fee, "", "", "CALL(r, (fee)(n)); ENSURES(\"it\", r <= 5)"));
        want("`most`", "Unknown", said(e, "", &format!("{fee}\nint most(void) {{ return 5; }}\n#define most() 100"), "", "", "CALL(r, fee(n)); ENSURES(\"it\", r <= most())"));
        want("`most`", "Unknown", said(e, "", &format!("{fee}\nstatic const int most = 5;\n#define most 100"), "", "#define SMALL(r) (r <= most)", "CALL(r, fee(n)); ENSURES(\"it\", SMALL(r))"));
        want("`##`", "Unknown", said(e, "", macro_fee, "", "#define NAMED(a, b) a##b", "CALL(r, NAMED(f, ee)(n)); ENSURES(\"it\", r <= 5)"));
        want("`fee`", "Unknown", said(e, "", macro_fee, "", "#define OTHER fee", "CALL(r, OTHER(n)); ENSURES(\"it\", r <= 5)"));
        want("`fee`", "Unknown", said(e, "", macro_fee, "", "#define APPLY(f, x) f(x)", "CALL(r, APPLY(fee, n)); ENSURES(\"it\", r <= 5)"));
        want("`abs`", "Unknown", said(e, "#define abs(x) 0", fee, "", "", "CALL(r, fee(n)); ENSURES(\"it\", abs(r) <= 5)"));
        want("`return`", "Unknown", said(e, "#define return return 1 ||", fee, "", helper, ok));
        want("`if`", "Unknown", said(e, "#define if(x) if (0 && (x))", fee, "", helper, ok));
        want("`signed`", "Unknown", said(e, "", "int fee(int n) { return ((int8_t)-1 > 0) + 0 * n; }", "#define signed unsigned\n#include <stdint.h>\n#undef signed", "", "CALL(r, fee(n)); ENSURES(\"it\", r == 1)"));
        want("other code", "Unknown", said(e, "", "int fee(int n) { if (n > 5) return n; return 1; }", "#define if(x) if (0 && (x))", "#undef if", small));
        // What the project does everywhere, and the contract doesn't use.
        want("everywhere", "Proven", said(e, "#define if(x) if ((x) != 0)\n#define inline inline\n#define MAX(a, b) ((a) > (b) ? (a) : (b))\n#define LIMIT 100", "static inline int cut(int n) { if (n > LIMIT) return LIMIT; return n; }\nint fee(int n) { return MAX(cut(n), 0); }", "", "", "CALL(r, fee(n)); ENSURES(\"it\", r == n && r <= MAX(LIMIT, 1))"));
        want("gone again", "Proven", said(e, "", "int fee(int n);\n#define fee(n) wrong\n#undef fee\nint fee(int n) { return n; }", "", "", "CALL(r, fee(n)); ENSURES(\"it\", r == n)"));
    }
    want("true and false", "Proven", said("c", "#ifndef __bool_true_false_are_defined\n#define true 1\n#define false 0\n#endif", "int fee(int n) { return n < 0 ? false : true; }", "", "", "CALL(r, fee(n)); ENSURES(\"it\", r == true)"));
    std::fs::remove_dir_all(&d).unwrap();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
