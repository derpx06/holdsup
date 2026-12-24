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
