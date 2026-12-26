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
@Contract static void swallowed(@Range(min = 0, max = 100000000) int x) { try { int r = returned(f(x)); if (r < 0) throw new RuntimeException(); ensures("never negative", r >= 0); } catch (RuntimeException e) {} }"#,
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
    assert!(good.verdict == Proven && good.assumptions.iter().any(|a| a == "the program uses the compiled classes that are in `out+1` now"), "{:?} {:?}", good.reason, good.assumptions);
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

/// Files in the usual layout, some of them compiled into jars, and what a proof in `app/src/test/java` that uses `lib.Lib` gets.
fn project(name: &str, options: &str, jars: &[(&str, &str)], files: &[(&str, &str)]) -> Result<Report, String> {
    let home = home();
    let d = folder(name);
    for (jar, text) in jars {
        let class = text.split("class ").nth(1).and_then(|t| t.split(' ').next()).unwrap();
        write(&d, &format!("{jar}-source/lib/{class}.java"), text);
        run(&d, &format!("javac --release 17 -d {jar}-classes {jar}-source/lib/{class}.java"));
        run(&d, &format!("jar --create --file {jar}.jar -C {jar}-classes ."));
    }
    for (file, text) in files.iter().filter(|(f, _)| !f.is_empty()) {
        write(&d, file, text);
    }
    write(&d, "settings.gradle", "");
    let options = if options.is_empty() { String::new() } else { format!("// holdsup: {}\n", options.replace('^', "../../../../..")) };
    let claim = "@Contract static void f(@Range(min = 0, max = 100000000) int x) { int r = returned(lib.Lib.f(x)); ensures(\"zero\", r == 0); }";
    let proof = d.join("app/src/test/java/lib/XProof.java");
    // More classes for the proof file itself.
    let more = files.iter().find(|(f, _)| f.is_empty()).map_or("", |(_, t)| t);
    write(&d, "app/src/test/java/lib/XProof.java", &format!("{options}package lib;\nimport static holdsup.Holdsup.*;\nimport holdsup.*;\nclass XProof {{\n{claim}\n}}\n{more}"));
    let (reports, problems) = check("java", &[proof], &Settings { root: &d, home: &home, inputs: 20, timeout: None, visit: None }).unwrap();
    std::fs::remove_dir_all(&d).unwrap();
    match problems.into_iter().next() {
        Some(p) => Err(p.message),
        None => Ok(reports.into_iter().find(|r| r.rule == "zero").unwrap()),
    }
}

/// Which one Java uses depends on the order of a class path that only the build knows.
#[test]
fn two_different_classes_with_one_name_are_an_error() {
    let (main, core) = ("app/src/main/java/lib/Lib.java", "core/src/main/java/lib/Lib.java");
    let second = &format!("package lib; class LibTest {{ }} {}", BAD.trim_start_matches("package lib; public "));
    // It is compiled into the code that uses it, so no class file mentions it.
    let constant = |n: i32| format!("package lib; public class More {{ public static final int MORE = {n}; }}");
    let through = "package lib; public class Lib { public static int f(int x) { return More.f(x); } }";
    let uses = "package lib; public class Lib { public static int f(int x) { return x * 3 == 22962963 ? More.MORE : 0; } }";
    type Case<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)], &'a [(&'a str, &'a str)]);
    let cases: &[Case] = &[
        ("another module", "-sourcepath ^/core/src/main/java", &[], &[(main, BAD), (core, GOOD)]),
        ("a test hides it", "", &[], &[(main, GOOD), ("app/src/test/java/lib/LibTest.java", second)]),
        ("a test in another folder hides it", "", &[], &[(main, GOOD), ("app/src/test/java/LibTest.java", second)]),
        ("a test hides one in a jar", "-cp ^/a.jar", &[("a", &GOOD.replace("Lib", "More"))], &[(main, through), ("app/src/test/java/lib/LibTest.java", &second.replace("class Lib ", "class More "))]),
        ("two jars", "-cp ^/a.jar -cp ^/b.jar", &[("a", GOOD), ("b", BAD)], &[]),
        ("a module and a jar", "-sourcepath ^/core/src/main/java -cp ^/b.jar", &[("b", BAD)], &[(core, GOOD)]),
        ("the project and a jar", "-cp ^/b.jar", &[("b", BAD)], &[(main, GOOD)]),
        ("the proof file hides it", "", &[], &[(main, BAD), ("", "class Lib { static int f(int x) { return 0; } }")]),
        ("a fake for more tests", "", &[], &[(main, GOOD), ("app/src/testFixtures/java/lib/Lib.java", BAD)]),
        ("a fake in Kotlin", "", &[], &[(main, GOOD), ("app/src/test/kotlin/Fakes.kt", "package lib\nobject Lib { fun f(x: Int) = 1 }")]),
        ("a module that nobody named", "", &[], &[(main, GOOD), (core, BAD)]),
        ("a jar that nobody named", "", &[("a", BAD)], &[(main, GOOD)]),
        ("the project and a jar in a build folder", "-cp ^/build/b.jar", &[("build/b", BAD)], &[(main, GOOD)]),
        ("a constant in two modules", "-sourcepath ^/core/src/main/java", &[], &[(main, uses), ("app/src/main/java/lib/More.java", &constant(1)), ("core/src/main/java/lib/More.java", &constant(0))]),
    ];
    let mut wrong = vec![];
    for (i, (name, options, jars, files)) in cases.iter().enumerate() {
        match project(&format!("two{i}"), options, jars, files) {
            Err(e) if e.contains("the two are not the same") => {}
            other => wrong.push(format!("{name}: {:?}", other.map(|r| r.verdict))),
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The value of a constant is copied into the class that uses it, so nothing in there says where it is from.
#[test]
fn constants_in_two_jars_are_an_error() {
    let r = beside("constants", "-cp a.jar -cp b.jar", &|d| {
        for (jar, n) in [("a", 0), ("b", 1)] {
            write(d, &format!("{jar}/lib/More.java"), &format!("package lib; public class More {{ public static final int MORE = {n}; }}"));
            run(d, &format!("javac --release 17 -d {jar}-out {jar}/lib/More.java"));
            run(d, &format!("jar --create --file {jar}.jar -C {jar}-out ."));
        }
        write(d, "lib/Lib.java", "package lib; public class Lib { public static int f(int x) { return x * 3 == 22962963 ? More.MORE : 0; } }");
    });
    let e = r.map(|r| r.verdict).unwrap_err();
    assert!(e.contains("`lib.More`") && e.contains("the two are not the same"), "{e}");
}

/// javac copies the constants of one version, and the build can take those of another.
#[test]
fn constants_for_each_version_are_an_error() {
    let r = beside("versions", "-cp a.jar", &|d| {
        for n in [0, 1] {
            write(d, &format!("{n}/lib/More.java"), &format!("package lib; public class More {{ public static final int MORE = {n}; }}"));
            run(d, &format!("javac --release 17 -d out{n} {n}/lib/More.java"));
        }
        run(d, "jar --create --file a.jar -C out0 . --release 21 -C out1 .");
        write(d, "lib/Lib.java", "package lib; public class Lib { public static int f(int x) { return x * 3 == 22962963 ? More.MORE : 0; } }");
    });
    let e = r.map(|r| r.verdict).unwrap_err();
    assert!(e.contains("`lib.More`") && e.contains("each version of Java"), "{e}");
}

/// Lombok adds a check to such a method, and nothing in the source shows it.
#[test]
fn code_for_lombok_is_an_error() {
    for (name, uses) in [("import", "import lombok.NonNull; public class Lib { static int g(@NonNull Object o) { return 0; }"), ("whole", "public class Lib { static int g(@lombok.NonNull Object o) { return 0; }")] {
        let r = beside(&format!("lombok-{name}"), "-cp out", &|d| {
            write(d, "a/NonNull.java", "package lombok; public @interface NonNull {}");
            run(d, "javac --release 17 -d out a/NonNull.java");
            write(d, "lib/Lib.java", &format!("package lib; {uses} public static int f(int x) {{ return g(x > 5 ? null : new int[0]); }} }}"));
        });
        let e = r.map(|r| r.verdict).unwrap_err();
        assert!(e.contains("Lombok") && e.contains("Contracts.check"), "{name}: {e}");
    }
}

/// `check` as it runs in a test of a project. It gets the class path from the environment, so it needs a process of its own.
#[test]
#[ignore = "the_classes_of_the_tests_are_what_counts starts it"]
fn one_with_a_class_path() {
    let (home, d) = (home(), PathBuf::from(std::env::var_os("HOLDSUP_TRY").unwrap()));
    let (reports, problems) = check("java", &[d.join("app/src/test/java/lib/XProof.java")], &Settings { root: &d, home: &home, inputs: 20, timeout: None, visit: None }).unwrap();
    println!("got {:?} {:?}", problems.iter().map(|p| &p.message).collect::<Vec<_>>(), reports.iter().map(|r| (r.verdict, &r.reason, &r.assumptions)).collect::<Vec<_>>());
}

/// The library for tests hands over the class path of the tests. What is in there runs, so that is what a proof has to be about.
#[test]
fn the_classes_of_the_tests_are_what_counts() {
    let (d, main) = (folder("path"), "app/src/main/java/lib/Lib.java");
    let claim = "@Contract static void f(@Range(min = 0, max = 100000000) int x) { int r = returned(lib.Lib.f(x)); ensures(\"zero\", r == 0); }";
    let own = "class Lib { static int f(int x) { return 0; } }";
    for (folder, option, text) in [("good", "-g", GOOD), ("plain", "-g:none", GOOD), ("bad", "-g", BAD), ("own", "-g", &*format!("package lib; {own}"))] {
        write(&d, &format!("{folder}-source/Lib.java"), text);
        run(&d, &format!("javac --release 17 {option} -d {folder} {folder}-source/Lib.java"));
    }
    let mut wrong = vec![];
    for (name, source, more, path, want) in [
        ("what the build made, not the source", GOOD, "", vec!["bad"], "Broken"),
        ("a build with more than its source", BAD, "", vec!["good"], "Proven"),
        ("only the source", BAD, "", vec!["nothing"], "Broken"),
        ("two that differ", GOOD, "", vec!["good", "bad"], "the two are not the same"),
        ("two that differ, the other way round", GOOD, "", vec!["bad", "good"], "the two are not the same"),
        ("the same without debug information", GOOD, "", vec!["good", "plain"], "Proven"),
        ("the proof file hides it", BAD, own, vec!["own", "bad"], "the two are not the same"),
        ("only the proof file has it", BAD, own, vec!["bad"], "the two are not the same"),
    ] {
        write(&d, main, source);
        write(&d, "app/src/test/java/lib/XProof.java", &format!("package lib;\nimport static holdsup.Holdsup.*;\nimport holdsup.*;\nclass XProof {{\n{claim}\n}}\n{more}"));
        let path = std::env::join_paths(path.iter().map(|p| d.join(p))).unwrap();
        let mut c = std::process::Command::new(std::env::current_exe().unwrap());
        let o = c.args(["--exact", "one_with_a_class_path", "--ignored", "--nocapture"]).env("HOLDSUP_CLASSPATH", path).env("HOLDSUP_TRY", &d).output().unwrap();
        let text = String::from_utf8_lossy(&o.stdout).into_owned();
        let got = text.lines().find_map(|l| l.split_once("got ")).map_or(text.as_str(), |g| g.1);
        // `never fails` is proven in all of them.
        let verdict = if got.contains("(Broken") { "Broken" } else if got.contains("(Unknown") { "Unknown" } else { "Proven" };
        if !(got.contains(want) || got.starts_with("[] [(") && verdict == want) {
            wrong.push(format!("{name}: {got}"));
        }
    }
    std::fs::remove_dir_all(&d).unwrap();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A line break in it is the end of the text for Java.
#[test]
fn a_rule_can_have_any_name() {
    let all = reports("odd", "@Contract static void f(int x) { ensures(\"a\\nb \\\\ \\\"c\\\" \\r \\t \\0 \\u00e9 \\\\u000a\", x == x); }");
    assert!(all.iter().any(|r| r.verdict == Proven && r.rule == "a\nb \\ \"c\" \r \t \0 \u{e9} \\u000a"), "{:?}", all.iter().map(|r| (&r.rule, &r.reason)).collect::<Vec<_>>());
}

/// A broken one would be shown with the text of the other.
#[test]
fn two_rules_with_one_name_are_an_error() {
    let home = home();
    let d = folder("names");
    let rules = "if (r < 0) ensures(\"small\", r == -1);\n  else ensures(\"small\", r == 0);";
    write(&d, "XProof.java", &format!("import static holdsup.Holdsup.*;\nimport holdsup.*;\nclass XProof {{\n@Contract static void f(int x) {{ int r = returned(Math.min(x, 0));\n  {rules} }}\n}}\n"));
    let (_, problems) = check("java", &[d.join("XProof.java")], &Settings { root: &d, home: &home, inputs: 20, timeout: None, visit: None }).unwrap();
    std::fs::remove_dir_all(&d).unwrap();
    assert_eq!(problems.iter().map(|p| (p.line, p.message.as_str())).collect::<Vec<_>>(), [(6, "two rules of `f` are called `small`. Give each its own name")]);
}

/// On Windows it is `;`. Without this, javac takes `lib.Lib` from the folder that the first half of the name leads to.
#[test]
fn a_path_that_java_would_split_is_an_error() {
    let sep = if cfg!(windows) { ";" } else { ":" };
    let d = folder("split");
    let home = home();
    let shop = format!("shop{sep}old");
    let claim = "@Contract static void f(int x) { int r = returned(lib.Lib.f(x)); ensures(\"zero\", r == 0); }";
    let proof = |options: &str| format!("{options}import static holdsup.Holdsup.*;\nimport holdsup.*;\nclass XProof {{\n{claim}\n}}\n");
    write(&d, &format!("{shop}/XProof.java"), &proof(""));
    write(&d, &format!("{shop}/lib/Lib.java"), BAD);
    write(&d, "shop/lib/Lib.java", GOOD);
    write(&d, "XProof.java", &proof(&format!("// holdsup: -sourcepath {shop}\n")));
    for file in [d.join(&shop).join("XProof.java"), d.join("XProof.java")] {
        let (reports, problems) = check("java", &[file], &Settings { root: &d, home: &home, inputs: 20, timeout: None, visit: None }).unwrap();
        let said = problems.first().map_or("", |p| &p.message);
        assert!(said.contains(&format!("{shop}` has a `{sep}` in it")), "{said:?} {:?}", reports.iter().map(|r| r.verdict).collect::<Vec<_>>());
    }
    std::fs::remove_dir_all(&d).unwrap();
}

/// Paths that write themselves as on Windows. Looking for `src/test/java` in the text of one finds nothing there.
#[test]
fn the_usual_folders_are_found_on_windows() {
    let d = folder("windows");
    write(
        &d,
        "holdsup/Windows.java",
        r#"package holdsup;
import java.lang.reflect.*;
import java.nio.file.Path;
class Windows {
  static Path of(Path p) {
    return (Path) Proxy.newProxyInstance(Windows.class.getClassLoader(), new Class<?>[] {Path.class}, (self, m, args) -> {
      if (m.getName().equals("toString")) return p.toString().replace('/', '\\');
      Object o = m.invoke(p, args);
      return o instanceof Path q ? of(q) : o;
    });
  }
  public static void main(String[] a) {
    for (String set : new String[] {"test", "integrationTest"}) {
      Path root = of(Path.of("/shop/src/" + set + "/java"));
      System.out.println(Prepare.inSet(root) + " " + Prepare.main(root));
    }
    System.out.println(Prepare.inSet(of(Path.of("/shop/java"))) + " " + Prepare.inSet(of(Path.of("/java"))));
  }
}
"#,
    );
    let sources = home().join("frontends/java");
    let path = std::env::join_paths([sources.join("src"), sources.join("tool"), d.clone()]).unwrap();
    run(&d, &format!("javac -nowarn -d out -sourcepath {} holdsup/Windows.java", path.to_str().unwrap()));
    let o = std::process::Command::new("java").args(["-cp", "out", "holdsup.Windows"]).current_dir(&d).output().unwrap();
    std::fs::remove_dir_all(&d).unwrap();
    let main = r"true \shop\src\main\java";
    assert_eq!(String::from_utf8_lossy(&o.stdout).lines().collect::<Vec<_>>(), [main, main, "false false"], "{}", String::from_utf8_lossy(&o.stderr));
}

/// The same code twice is no problem.
#[test]
fn equal_copies_are_fine() {
    let core = "core/src/main/java/lib/Lib.java";
    let r = project("equal", "-sourcepath ^/core/src/main/java -cp ^/a.jar -cp ^/b.jar", &[("a", GOOD), ("b", GOOD)], &[(core, GOOD), ("app/src/main/java/lib/Lib.java", GOOD)]);
    assert_eq!(r.map(|r| r.verdict), Ok(Proven));
}

#[test]
fn a_module_info_is_fine() {
    let info = "module app { exports lib; requires java.logging; }";
    let r = project("module", "", &[], &[("app/src/main/java/module-info.java", info), ("app/src/main/java/lib/Lib.java", GOOD)]);
    assert!(r.as_ref().is_ok_and(|r| r.verdict == Proven), "{:?}", r.map(|r| r.reason));
}

/// A jar can have other classes for each version.
#[test]
fn the_version_of_java_is_an_assumption() {
    let all = reports("version", "@Contract static void f(int x) { ensures(\"itself\", x == x); }");
    let says = |r: &Report| r.assumptions.iter().any(|a| a.starts_with("the program runs on Java ") && a.contains("as it does here"));
    assert!(all.iter().all(|r| r.verdict == Proven && says(r)), "{:?}", all[0].assumptions);
}

/// Other libraries have one with this name, too.
#[test]
fn an_annotation_of_the_same_name_is_an_error() {
    let home = home();
    let d = folder("annotation");
    write(&d, "XProof.java", "import static holdsup.Holdsup.*;\nclass XProof {\n  @interface Contract { String value(); }\n  @Contract(\"_ -> 1\") static int one(int x) { return 1; }\n  @holdsup.Contract static void f(int x) { ensures(\"one\", one(x) == 1); }\n}\n");
    let (_, problems) = check("java", &[d.join("XProof.java")], &Settings { root: &d, home: &home, inputs: 20, timeout: None, visit: None }).unwrap();
    std::fs::remove_dir_all(&d).unwrap();
    assert!(problems.len() == 1 && problems[0].line == 4 && problems[0].message.contains("not the one from holdsup"), "{:?}", problems.iter().map(|p| (p.line, &p.message)).collect::<Vec<_>>());
}
