//! What a proof about Java says it rests on, and where it says that something is not supported.

use backends::{Settings, check};
use engine::{Report, Verdict::*};
use std::path::{Path, PathBuf};

/// Real paths, as holdsup's commands make them. Java can't read the ones that `canonicalize` gives on Windows.
fn home() -> PathBuf {
    sys::real(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap()
}

fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("holdsup-java-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    sys::real(&d).unwrap()
}

fn reports(name: &str, body: &str) -> Vec<Report> {
    let home = home();
    let d = folder(name);
    let file = d.join("XProof.java");
    std::fs::write(&file, format!("import static holdsup.Holdsup.*;\nimport holdsup.*;\nclass XProof {{\n{body}\n}}\n")).unwrap();
    let (reports, problems) = check("java", &[file], &Settings { root: &d, home: &home, inputs: 20, timeout: None, visit: None }).unwrap();
    std::fs::remove_dir_all(&d).unwrap();
    assert!(problems.is_empty(), "{}", problems[0].message);
    reports
}

/// A rule that is skipped for some inputs says for which. The number that it takes isn't in the code.
#[test]
fn a_skipped_rule_is_an_assumption() {
    let all = reports(
        "skipped",
        r#"static int f(int x) { return x * 3 == 22962963 ? -1 : 0; }
@Contract static void early(@Range(min = 0, max = 100000000) int x) { int r = returned(f(x)); if (r < 0) return; ensures("never negative", r >= 0); }
@Contract static void swallowed(@Range(min = 0, max = 100000000) int x) { try { int r = returned(f(x)); if (r < 0) throw new RuntimeException(); ensures("never negative", r >= 0); } catch (RuntimeException e) {} }
@Contract static void either(@Range(min = 0, max = 100000000) int x) { int r = returned(f(x)); if (r < 0) ensures("small", r == -1); else ensures("small", r == 0); }"#,
    );
    let skipped = |r: &&Report| r.verdict == Proven && r.assumptions.iter().any(|a| a.contains("ends before it") && a.contains("7654321"));
    let names: Vec<&str> = all.iter().filter(skipped).map(|r| r.function.as_str()).collect();
    assert_eq!(names, ["early", "swallowed"]);
    assert!(all.iter().all(|r| r.verdict == Proven), "{:?}", all.iter().map(|r| &r.reason).collect::<Vec<_>>());
}

#[test]
fn a_refusal_names_the_line() {
    let all = reports("line", "static int f(double x) {\n  int n = 0;\n  if (x == 7654321)\n    n = (int) Math.sqrt(x);\n  return n;\n}\n@Contract static void c(double x) { returned(f(x)); }");
    assert_eq!((all[0].verdict, all[0].file.as_str(), all[0].line), (Unknown, "XProof.java", 7));
}

/// Two files in a plain folder, checked from the folder above it, as someone does who just tries it.
#[test]
fn a_plain_folder_works() {
    let home = home();
    let d = folder("plain");
    std::fs::create_dir_all(d.join("good")).unwrap();
    for f in ["Shop.java", "ShopProof.java"] {
        std::fs::copy(home.join("tests/java/library/project/good").join(f), d.join("good").join(f)).unwrap();
    }
    let (reports, problems) = check("java", &[d.join("good/ShopProof.java")], &Settings { root: &d, home: &home, inputs: 20, timeout: None, visit: None }).unwrap();
    std::fs::remove_dir_all(&d).unwrap();
    assert!(problems.is_empty(), "{}", problems[0].message);
    assert!(!reports.is_empty() && reports.iter().all(|r| r.verdict == Proven));
}

/// Other code could change these after the class was loaded.
#[test]
fn static_fields_are_an_assumption() {
    let all = reports(
        "statics",
        r#"static int plain = 1; static final int[] ITEMS = {1, 2}; static class Box { int n = 1; } static final Box BOX = new Box(); static final int FIXED = 1;
static int one() { return plain; } static int two() { return ITEMS[0]; } static int three() { return BOX.n; } static int four() { return FIXED; }
@Contract static void field(int x) { int r = returned(one()); ensures("one", r == 1); }
@Contract static void item(int x) { int r = returned(two()); ensures("one", r == 1); }
@Contract static void object(int x) { int r = returned(three()); ensures("one", r == 1); }
@Contract static void constant(int x) { int r = returned(four()); ensures("one", r == 1); }"#,
    );
    assert!(all.iter().all(|r| r.verdict == Proven), "{:?}", all.iter().map(|r| &r.reason).collect::<Vec<_>>());
    let says = |f: &str| all.iter().filter(|r| r.function == f).all(|r| r.assumptions.iter().any(|a| a.contains("no other code changed them")));
    assert_eq!(["field", "item", "object", "constant"].map(says), [true, true, true, false]);
}

fn write(d: &Path, name: &str, text: &str) {
    let file = d.join(name);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

fn run(d: &Path, command: &str) {
    let mut words = command.split(' ');
    let o = std::process::Command::new(words.next().unwrap()).args(words).current_dir(d).output().unwrap();
    assert!(o.status.success(), "{command}: {}", String::from_utf8_lossy(&o.stderr));
}

/// Makes a folder with other class files, and checks a claim in it that is only false for 7654321, and only if holdsup reads them as Java does.
fn beside(name: &str, options: &str, make: &dyn Fn(&Path)) -> Result<Report, String> {
    let home = home();
    let d = folder(name);
    make(&d);
    let claim = "@Contract static void f(@Range(min = 0, max = 100000000) int x) { int r = returned(lib.Lib.f(x)); ensures(\"zero\", r == 0); }";
    write(&d, "XProof.java", &format!("// holdsup: {options}\nimport static holdsup.Holdsup.*;\nimport holdsup.*;\nclass XProof {{\n{claim}\n}}\n"));
    let (reports, problems) = check("java", &[d.join("XProof.java")], &Settings { root: &d, home: &home, inputs: 20, timeout: None, visit: None }).unwrap();
    std::fs::remove_dir_all(&d).unwrap();
    match problems.into_iter().next() {
        Some(p) => Err(p.message),
        None => Ok(reports.into_iter().find(|r| r.rule == "zero").unwrap()),
    }
}

const GOOD: &str = "package lib; public class Lib { public static int f(int x) { return 0; } }";
const BAD: &str = "package lib; public class Lib { public static int f(int x) { return x * 3 == 22962963 ? 1 : 0; } }";

/// A jar can have other classes for newer versions of Java, and can name more jars. The JVM knows both, and JBMC neither.
#[test]
fn jars_are_read_as_java_reads_them() {
    let newer = beside("newer", "-cp lib.jar", &|d| {
        write(d, "a/Lib.java", GOOD);
        write(d, "b/Lib.java", BAD);
        run(d, "javac --release 17 -d old a/Lib.java");
        run(d, "javac --release 17 -d new b/Lib.java");
        run(d, "jar --create --file lib.jar -C old . --release 17 -C new .");
    });
    assert_eq!(newer.unwrap().verdict, Broken);
    let named = beside("named", "-cp api.jar", &|d| {
        write(d, "core/Core.java", &BAD.replace("Lib", "Core"));
        write(d, "Lib.java", "package lib; public class Lib { public static int f(int x) { return Core.f(x); } }");
        run(d, "javac --release 17 -d one core/Core.java");
        run(d, "javac --release 17 -cp one -d two Lib.java");
        write(d, "more.txt", "Class-Path: core.jar\n");
        run(d, "jar --create --file core.jar -C one .");
        run(d, "jar --create --file api.jar --manifest more.txt -C two .");
    });
    assert_eq!(named.unwrap().verdict, Broken);
    let good = beside("good", "-cp out+1", &|d| {
        write(d, "Lib.java", GOOD);
        run(d, "javac --release 17 -d out+1 Lib.java");
    });
    let good = good.unwrap();
    assert!(good.verdict == Proven && good.assumptions.iter().any(|a| a.contains("compiled classes") && a.contains("`out+1")), "{:?} {:?}", good.reason, good.assumptions);
}

/// The compiler takes the newer one of a class file and its source, but the build of the project would compile the source again.
#[test]
fn old_class_files_do_not_hide_the_source() {
    for through in ["", "Through"] {
        let r = beside("old", "-cp target/classes -sourcepath src", &|d| {
            write(d, "src/lib/Lib.java", if through.is_empty() { GOOD } else { "package lib; public class Lib { public static int f(int x) { return Through.f(x); } }" });
            write(d, "src/lib/Through.java", &GOOD.replace("Lib", "Through"));
            run(d, "javac --release 17 -sourcepath src -d target/classes src/lib/Lib.java src/lib/Through.java");
            write(d, &format!("src/lib/{}.java", if through.is_empty() { "Lib" } else { through }), &BAD.replace("Lib", if through.is_empty() { "Lib" } else { through }));
            for f in ["src/lib/Lib.java", "src/lib/Through.java"] {
                let old = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
                std::fs::File::options().write(true).open(d.join(f)).and_then(|f| f.set_modified(old)).unwrap();
            }
        });
        assert_eq!(r.unwrap().verdict, Broken, "{through}");
    }
}

/// The prover gets a class with this name from holdsup.
#[test]
fn names_of_holdsup_are_taken() {
    for options in ["-sourcepath src", "-cp out"] {
        let r = beside("taken", options, &|d| {
            write(d, "src/holdsup/Exact.java", "package holdsup; public class Exact { public static int toInt(double x) { return x * 3 == 22962963 ? 1 : 0; } }");
            write(d, "src/lib/Lib.java", "package lib; public class Lib { public static int f(int x) { return holdsup.Exact.toInt(x); } }");
            run(d, "javac --release 17 -d out src/holdsup/Exact.java src/lib/Lib.java");
        });
        let e = r.map(|r| (r.verdict, r.reason)).unwrap_err();
        assert!(e.contains("`holdsup.Exact`") && e.contains("Rename it"), "{e}");
    }
}

#[test]
fn an_annotation_processor_is_an_error() {
    let r = beside("processor", "-cp lib.jar", &|d| {
        write(d, "Lib.java", GOOD);
        run(d, "javac --release 17 -d out Lib.java");
        write(d, "out/META-INF/services/javax.annotation.processing.Processor", "lib.Checks\n");
        run(d, "jar --create --file lib.jar -C out .");
    });
    let e = r.map(|r| r.verdict).unwrap_err();
    assert!(e.contains("annotation processor"), "{e}");
}
