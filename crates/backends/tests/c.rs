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
        let says = |r: &&engine::Report| r.assumptions.iter().any(|a| a.starts_with("no other code changed") && a.contains(&format!("`{}`", r.function)));
        reports.iter().filter(|r| r.rule == "one").filter(says).map(|r| r.function.clone()).collect()
    };
    let found = [named("a.proof.c", c), named("a.proof.cpp", cpp)];
    std::fs::remove_dir_all(&d).unwrap();
    assert_eq!(found[0], ["rate", "shared", "calls", "kept", "word"]);
    assert!(found[1].contains(&"rate".to_owned()) && found[1].contains(&"open".to_owned()), "{:?}", found[1]);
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
    ];
    std::fs::remove_dir_all(&d).unwrap();
    let want = ["`CONTRACT(tax` in line 4 ", "`CONTRACT(tax` in line 3 ", "`ENSURES(\"more\"` in line 3 ", "`INT(int` in line 3 ", "`CONTRACT(more` in line 2 ", "`ENSURES(\"less\"` in line 6 ", "`CONTRACT(tax` in line 5 ", "fine"];
    for (got, want) in got.iter().zip(want) {
        assert!(got.starts_with(want), "{got}\n  is not\n{want}");
    }
}
