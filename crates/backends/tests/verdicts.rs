//! The verdicts that the suites under `tests/` have no folder for, on the examples and on small files made here.

use backends::{Settings, check};
use engine::Verdict::{self, *};
use std::path::{Path, PathBuf};

fn home() -> PathBuf {
    sys::real(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap()
}

fn verdicts(language: &str, root: &Path, file: &str) -> Vec<(String, Verdict)> {
    let home = home();
    let s = Settings { root, home: &home, inputs: 60, timeout: None, visit: None };
    let (reports, problems) = check(language, &[root.join(file)], &s).unwrap();
    assert!(problems.is_empty(), "{}", problems[0].message);
    for r in &reports {
        // Whatever is proven says under which conditions, and whatever is broken was seen for real.
        assert!(!matches!(r.verdict, Proven | Bounded) || r.assumptions.len() > 2, "{}", r.id);
        assert!(r.verdict != Broken || r.replayed, "{}", r.id);
    }
    reports.into_iter().map(|r| (format!("{}/{}", r.function, r.rule), r.verdict)).collect()
}

fn example(language: &str, folder: &str, file: &str, names: [&str; 4]) {
    let [apply, fixed, contradiction, total] = names;
    let want = [
        (apply, "never fails", Proven),
        (apply, "never negative", Broken),
        (apply, "never above the price", Proven),
        (fixed, "never fails", Proven),
        (fixed, "never negative", Proven),
        (fixed, "never above the price", Proven),
        (contradiction, "never fails", Vacuous),
        (contradiction, "never negative", Vacuous),
        (total, "never fails", Bounded),
        (total, "never negative", Bounded),
    ];
    let want: Vec<_> = want.map(|(f, r, v)| (format!("{f}/{r}"), v)).to_vec();
    assert_eq!(verdicts(language, &home().join(folder), file), want);
}

#[test]
#[cfg(target_os = "linux")]
fn c_example() {
    example("c", "examples/c", "discount.proof.c", ["apply_discount", "apply_discount_fixed", "contradiction", "total"]);
}

/// Everywhere else, no contract may count as checked, whatever is installed.
#[test]
#[cfg(not(target_os = "linux"))]
fn c_needs_linux() {
    let home = home();
    let root = home.join("examples/c");
    let (reports, problems) = check("c", &[root.join("discount.proof.c")], &Settings { root: &root, home: &home, inputs: 60, timeout: None, visit: None }).unwrap();
    assert!(reports.is_empty() && problems.len() == 1);
    let p = &problems[0];
    assert!(p.file == "discount.proof.c" && p.message.starts_with("holdsup can only check C and C++ on Linux so far"), "{} {}", p.file, p.message);
}

#[test]
fn java_example() {
    example("java", "examples/java", "src/test/java/shop/DiscountProof.java", ["apply", "applyFixed", "contradiction", "total"]);
}

fn one_file(language: &str, name: &str, text: &str) -> Vec<(String, Verdict)> {
    let d = std::env::temp_dir().join(format!("holdsup-verdicts-{language}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let d = sys::real(&d).unwrap();
    std::fs::write(d.join(name), text).unwrap();
    let found = verdicts(language, &d, name);
    std::fs::remove_dir_all(&d).unwrap();
    found
}

fn is(of: &[(String, Verdict)], id: &str) -> Verdict {
    of.iter().find(|r| r.0 == id).unwrap().1
}

/// Recursion that is too deep, loops without an end (which the real program shows, so nothing is claimed), and rules that no run gets to.
#[test]
#[cfg(target_os = "linux")]
fn never_more_than_bounded_in_c() {
    let c = r#"#include <holdsup.h>
static int spin(int x) { while (x > 3) {} return x; }
CONTRACT(spin) { INT(int, x, 0, 5); CALL(r, spin(x)); ENSURES("small", r <= 3); }
static int down(int x) { return x == 0 ? 0 : down(x - 1); }
CONTRACT(deep) { INT(int, x, 0, 40); CALL(r, down(x)); ENSURES("zero", r == 0); }
CONTRACT(deep_enough, UNROLL(40)) { INT(int, x, 0, 40); CALL(r, down(x)); ENSURES("zero", r == 0); }
CONTRACT(not_reached) { INT(int, x, 0, 5); CALL(r, x); if (x > 5) ENSURES("anything", r == 77); }
CONTRACT(no_values) { INT(int, x, 5, 0); CALL(r, x); ENSURES("anything", r == 77); }
static void check(int r) { ENSURES("hidden", r < 10); }
CONTRACT(helper) { INT(int, x, 0, 100000000); CALL(r, x); check(r); }
static int rare(int x) { return x * 2 == 15308642 ? -1 : x; }
CONTRACT(rare) { INT(int, x, 0, 100000000); CALL(r, rare(x)); ENSURES("never negative", r >= 0); }
"#;
    let c = one_file("c", "a.proof.c", c);
    assert_eq!([is(&c, "spin/small"), is(&c, "deep/zero"), is(&c, "deep_enough/zero")], [Unknown, Bounded, Proven]);
    // A rule in a helper is not in CBMC's list for the contract, so nobody would check it.
    assert!(c.iter().any(|r| r.0.starts_with("helper/") && r.1 == Error), "{c:?}");
    assert_eq!(is(&c, "rare/never negative"), Broken);
    assert_eq!([is(&c, "not_reached/anything"), is(&c, "no_values/anything")], [Vacuous, Vacuous]);
}

#[test]
fn never_more_than_bounded_in_java() {
    let java = r#"import static holdsup.Holdsup.*;
import holdsup.*;
class AProof {
  static int spin(int x) { while (x > 3) {} return x; }
  static int down(int x) { return x == 0 ? 0 : down(x - 1); }
  @Contract static void spin_(@Range(min = 0, max = 5) int x) { int r = spin(x); ensures("small", r <= 3); }
  @Contract static void deep(@Range(min = 0, max = 40) int x) { int r = down(x); ensures("zero", r == 0); }
  @Contract static void not_reached(@Range(min = 0, max = 5) int x) { if (x > 5) ensures("anything", x == 77); }
}
"#;
    let java = one_file("java", "AProof.java", java);
    assert_eq!([is(&java, "spin_/small"), is(&java, "deep/zero"), is(&java, "not_reached/anything")], [Unknown, Bounded, Vacuous]);
}
