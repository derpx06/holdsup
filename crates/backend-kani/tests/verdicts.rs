//! What `tests/rust` can't pin down: exact verdicts, and code or settings that would make Kani prove something else than what runs.

use engine::Verdict::{self, *};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Two proofs at a time can take more memory than there is.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

const HOME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const MOD: &str = "#[cfg(feature = \"holdsup\")] mod it_proof;\n";

/// Something that this processor can have and that is off by default, and a kind of it that has it.
const FEATURE: &str = if cfg!(target_arch = "aarch64") { "i8mm" } else { "avx2" };
const CPU: &str = if cfg!(target_arch = "aarch64") { "apple-m2" } else { "haswell" };

/// Whether the user's Rust has this method.
fn has_method(call: &str) -> bool {
    // Two tests can ask for the same one, and the file has the same name then.
    static WAIT: Mutex<()> = Mutex::new(());
    let _wait = WAIT.lock().unwrap_or_else(|e| e.into_inner());
    let dir = env!("CARGO_TARGET_TMPDIR");
    let f = Path::new(dir).join(format!("method-{}-{}.rs", std::process::id(), call.len()));
    std::fs::write(&f, format!("pub fn f() {{ {call}; }}")).unwrap();
    let o = std::process::Command::new("rustc").args(["--crate-type=lib", "--emit=metadata", "--crate-name=method", "--out-dir", dir]).arg(&f).output().unwrap();
    std::fs::remove_file(&f).unwrap();
    o.status.success()
}

/// If the code has its own method with a name that the standard library uses later, the version of Rust decides which one is called.
/// Kani's has a stable `bit_width` for `u32`, and no `trim_prefix` for `str` yet.
fn if_same(same: bool) -> (Verdict, &'static str) {
    if same { (Proven, "") } else { (Unknown, "may not be the code that was checked") }
}

fn has_width() -> bool {
    has_method("let _ = 1u32.bit_width()")
}

fn has_trim() -> bool {
    has_method("let _ = \"\".trim_prefix('a')")
}

fn no_kani() -> bool {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let own = Path::new(HOME).join(".tools/kani/root/bin");
    let missing = !std::env::split_paths(&path).chain([own]).any(|d| d.join("cargo-kani").is_file());
    if missing {
        let expected = std::env::var("HOLDSUP_EXPECT").unwrap_or_default();
        assert!(!expected.split_whitespace().any(|l| l == "rust"), "Rust has to be proven here, but Kani is not installed");
        println!("skipped: Kani is not installed");
    }
    missing
}

/// Makes a package from the end of a `Cargo.toml` and other files.
fn package(name: &str, manifest: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("with a space").join(name);
    let features = if manifest.contains("[dependencies]") { "" } else { "[dependencies]\nholdsup = { path = \"HOME/frontends/rust\", optional = true }\n" };
    let toml = format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[workspace]\n{features}{manifest}\n").replace("HOME", &HOME.replace('\\', "/"));
    for (file, text) in files.iter().copied().chain([("Cargo.toml", toml.as_str())]) {
        let f = dir.join(file);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, text).unwrap();
    }
    dir
}

struct Got(Vec<engine::Report>, Vec<String>);

fn check(dir: &Path, proof: &str) -> Got {
    let _wait = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let dir = sys::real(dir).unwrap();
    let s = backends::Settings { root: &dir, home: Path::new(HOME), inputs: 60, timeout: None, visit: None };
    let (reports, problems) = backend_kani::check(&[dir.join(proof)], &s);
    Got(reports, problems.into_iter().map(|p| p.message).collect())
}

/// The same, for a package that isn't checked again. What Cargo and Kani make of one takes about 60 MB.
fn once(dir: &Path, proof: &str) -> Got {
    let got = check(dir, proof);
    let _ = std::fs::remove_dir_all(dir.join(".holdsup"));
    got
}

impl Got {
    #[track_caller]
    fn is(&self, function: &str, rule: &str, v: Verdict, why: &str) -> &engine::Report {
        let r = self.0.iter().find(|r| r.function == function && r.rule == rule);
        let r = r.unwrap_or_else(|| panic!("no `{rule}` of {function}: {:?}", self.1));
        assert!(r.verdict == v && r.reason.as_deref().unwrap_or("").contains(why), "`{rule}` of {function}: {:?} {:?}", r.verdict, r.reason);
        assert!(v != Broken || r.replayed);
        r
    }
}

#[test]
fn example() {
    if no_kani() {
        return;
    }
    let got = check(&Path::new(HOME).join("examples/rust"), "src/discount_proof.rs");
    let broken = got.is("apply_discount", "never negative", Broken, "");
    assert_eq!(broken.actual, Some((-1).into()));
    let proven = got.is("apply_discount_fixed", "never negative", Proven, "");
    for part in ["price is an integer from 0 to 1000000", "release build", "64-bit"] {
        assert!(proven.assumptions.iter().any(|a| a.contains(part)), "{:?}", proven.assumptions);
    }
    got.is("contradiction", "never fails", Vacuous, "contradict");
    got.is("total", "never negative", Proven, "");
    got.is("payments", "enough", Bounded, "more than 8 times");
}

/// The suite only sees that these are `UNKNOWN`. Each has to be refused for what it does, and not because of something else.
#[test]
fn refusals() {
    if no_kani() {
        return;
    }
    let got = check(&Path::new(HOME).join("tests/rust/must_refuse"), "src/refused_proof.rs");
    for (function, rule, why) in [
        ("assembly", "same", "InlineAsm"),
        ("other_language", "same", "getppid"),
        ("threads", "same", "crashed"),
        ("clock", "same", "clock_gettime"),
        // On Macs, Kani crashes there.
        ("environment", "same", if cfg!(target_os = "macos") { "environment variables" } else { "`getenv`" }),
        // Which limit these two reach first depends on the machine. `tells` has them within the limits.
        ("file", "same", ""),
        ("random_order", "same", ""),
        ("caught", "small", "crashed"),
        ("simd", "same", if cfg!(target_arch = "aarch64") { "llvm.aarch64" } else { "llvm.x86" }),
        ("minutes", "less than an hour", "`%` for floats"),
        ("angle", "a circle", "`%` for floats"),
        ("late", "not above", "can fail for an allowed input"),
    ] {
        let r = got.is(function, rule, Unknown, why);
        assert!(!r.reason.as_ref().unwrap().contains("the code that was checked"), "{function}: {:?}", r.reason);
    }
}

#[test]
fn limits() {
    if no_kani() {
        return;
    }
    // `odd` is only true for 7654321. That isn't in the code, because holdsup tries the numbers that are.
    let code = "
        use std::sync::atomic::{AtomicU32, Ordering};
        const K: u32 = 0x1234_5678;
        fn exits(x: u32) -> u32 { if x == K { std::process::exit(0) } x }
        fn spins(x: u32) -> u32 { if x == K { loop {} } x }
        fn rarely_spins(x: u32) -> u32 { if odd(x) { loop {} } x }
        fn deep(n: u32) -> u32 { if n == 0 { 0 } else { 1 + deep(n - 1) } }
        fn long(x: u32) -> u32 { let mut y = x; for _ in 0..1000 { y ^= 1; } y }
        fn long_late(x: u32) -> u32 { let mut y = x; for _ in 0..1000 { y ^= 1; } if x == K { panic!() } y }
        fn overflows(a: u32, b: u32) -> u32 { if a == K { a.max(4_000_000_000) + b } else { 0 } }
        static N: AtomicU32 = AtomicU32::new(0);
        fn counts(x: u32) -> u32 { if N.fetch_add(1, Ordering::Relaxed) > 0 { 7 } else { x } }
        fn id(x: u64) -> u64 { x }
        fn outside(i: usize) -> u8 { let a = [1u8, 2, 3]; unsafe { *a.as_ptr().add(i) } }
        fn never(x: u32) -> u32 { if x < 5 { panic!() } x }
        fn odd(x: u32) -> bool { x.wrapping_mul(3) == 22_962_963 }
        fn late(x: u32) -> u32 { if odd(x) { panic!() } x }
        fn rest(x: u32) -> f64 { if odd(x) { 5.5 % 2.0 } else { 0.0 } }
        fn angle(x: u32) -> f64 { if odd(x) { f64::from(x % 8).rem_euclid(3.0) } else { 0.0 } }
        fn root(x: u32) -> f64 { if odd(x) { f64::from(x % 5 + 3).sqrt() } else { 0.0 } }
        fn square(x: u32) -> f64 { if odd(x) { 1.5_f64.powi(2) } else { 2.25 } }
        fn divided(x: u32) -> f64 { let d = 0.49999999999999994; if odd(x) { 1.0 / d } else { 0.0 } }
        fn zero(x: u32) -> f64 { 1.0 / f64::max(if odd(x) { -0.0 } else { 0.0 }, 0.0) }
        fn other_zero(x: u32) -> f64 { 1.0 / f64::max(0.0, if odd(x) { -0.0 } else { 0.0 }) }
    ";
    let proof = "
        use super::*;
        use holdsup::{any, contract};
        contract!(exits, { inputs: { x: any() }, ensures: |r| { \"same\": r == x } });
        contract!(spins, { inputs: { x: any() }, ensures: |r| { \"same\": r == x } });
        contract!(rarely_spins, { inputs: { x: any() }, ensures: |r| { \"same\": r == x } });
        contract!(deep, { inputs: { n: 0..=100 }, ensures: |r| { \"same\": r == n } });
        contract!(long, { inputs: { x: any() }, ensures: |r| { \"same\": r == x } });
        contract!(long_late, { inputs: { x: any() }, ensures: |r| { \"same\": true || r == x } });
        contract!(overflows, { inputs: { a: any(), b: any() }, ensures: |r| { \"zero\": a == 0x1234_5678 || r == 0 } });
        contract!(counts, { inputs: { x: any() }, ensures: |r| { \"same\": r == x } });
        contract!(rare = id, { inputs: { x: any() }, requires: { \"one\": x.wrapping_mul(3) == 9876543210123 }, ensures: |r| { \"same\": r == x } });
        contract!(empty = id, { inputs: { x: 5..=4 }, ensures: |r| { \"same\": r == x } });
        contract!(outside, { inputs: { i: 0..=3 }, ensures: |_r| {} });
        contract!(never, { inputs: { x: 0..=4 }, may_panic: x < 5, ensures: |_r| {} });
        contract!(rest, { inputs: { x: any() }, ensures: |r| { \"zero\": r == 0.0, \"all of it\": r != 1.5 } });
        contract!(angle, { inputs: { x: any() }, ensures: |r| { \"in range\": r < 3.0 } });
        contract!(root, { inputs: { x: any() }, ensures: |r| { \"small\": r < 3.0 } });
        contract!(square, { inputs: { x: any() }, ensures: |r| { \"right\": r == 2.25 } });
        contract!(divided, { inputs: { x: any() }, ensures: |r| { \"at most two\": r <= 2.0, \"ok\": r < 2.1 } });
        contract!(zero, { inputs: { x: any() }, ensures: |r| { \"not negative\": r > 0.0 } });
        contract!(other_zero, { inputs: { x: any() }, ensures: |r| { \"not negative\": r > 0.0 } });
        contract!(late, { inputs: { x: any() }, ensures: |r| { \"same\": r == x } });
    ";
    // The profile switches off what Kani and the runs of the real code need.
    let off = "[profile.dev]\noverflow-checks = false\ndebug-assertions = false\n[profile.dev.package.limits]\noverflow-checks = false";
    let dir = package("limits", off, &[("src/lib.rs", &(MOD.to_owned() + code)), ("src/it_proof.rs", proof)]);
    let got = check(&dir, "src/it_proof.rs");
    assert!(got.1.is_empty(), "{:?}", got.1);
    got.is("exits", "never fails", Broken, "");
    got.is("exits", "same", Unknown, "can fail");
    // It really runs forever, also where only Kani knows the input.
    got.is("spins", "same", Unknown, "ran out of time or memory");
    got.is("rarely_spins", "same", Unknown, "ran out of time or memory");
    got.is("deep", "same", Bounded, "");
    got.is("long", "never fails", Bounded, "");
    got.is("long", "same", Unknown, "more than 16 times");
    got.is("long_late", "never fails", Broken, "");
    got.is("long_late", "same", Unknown, "");
    got.is("overflows", "never fails", Broken, "");
    for rule in ["never fails", "same"] {
        assert!(got.is("counts", rule, Unknown, "between calls").tool_bug.is_none());
    }
    // Only Kani finds the one allowed input, and it has to run before the proof counts.
    got.is("rare", "same", Proven, "");
    got.is("empty", "same", Vacuous, "contains no values");
    assert!(got.is("outside", "never fails", Unknown, "real mistake").tool_bug.is_some());
    got.is("never", "fails only when allowed", Vacuous, "");
    got.is("late", "same", Unknown, "can fail");
    // Kani 0.68 calculates all of these wrong, and only looks at one of the two zeros that `max` can return.
    got.is("root", "small", Unknown, "sqrt");
    got.is("square", "right", Unknown, "powi");
    got.is("divided", "at most two", Broken, "");
    got.is("divided", "ok", Proven, "");
    got.is("rest", "zero", Unknown, "floats");
    got.is("rest", "all of it", Unknown, "floats");
    got.is("angle", "in range", Unknown, "floats");
    let not_proven = |f: &str| assert!(got.0.iter().any(|r| r.function == f && r.rule == "not negative" && [Broken, Unknown].contains(&r.verdict)), "{f}");
    not_proven("zero");
    not_proven("other_zero");
}

/// Everything here makes Kani see other code than the one that runs, or checks less than it should. Only one input in ten million
/// shows it, so running the code on samples doesn't help.
#[test]
fn other_code() {
    if no_kani() {
        return;
    }
    // Only for 7654321, which isn't written here, because holdsup tries numbers from the code.
    const F: &str = "fn f(x: u32) -> u32 { if x * 3 + 5 == 22_962_968 && !KANI { panic!() } x }\n";
    let f = |kani: &str| F.replace("KANI", kani);
    let konst = |attribute: &str, no: &str| format!("#[{attribute}] const SEEN: bool = true;\n#[{no}] const SEEN: bool = false;\n{}", f("SEEN"));
    let build = |script: &str| ("build.rs", format!("fn main() {{ {script} }}"));
    let proc_macro = "[package]\nname = \"side\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[lib]\nproc-macro = true\n";
    let side = "[package]\nname = \"side\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";
    let uses_side = "[dependencies.side]\npath = \"side\"";
    let given = |code: &str| format!("extern crate proc_macro;\n#[proc_macro] pub fn seen(_: proc_macro::TokenStream) -> proc_macro::TokenStream {{ ({code}).to_string().parse().unwrap() }}");
    let lib = |code: String| vec![("src/lib.rs", code)];
    let with = |code: String, more: Vec<(&'static str, String)>| lib(code).into_iter().chain(more).collect::<Vec<_>>();
    type Case<'a> = (&'a str, &'a str, Vec<(&'a str, String)>);
    let cases: Vec<Case> = vec![
        // Conditions.
        ("cfg", "", lib(konst("cfg(kani)", "cfg(not(kani))"))),
        ("cfg_macro", "", lib(f("cfg!(kani)"))),
        ("cfg_any", "", lib(konst("cfg(any(kani, windows))", "cfg(not(any(kani, windows)))"))),
        ("cfg_attr", "", lib(format!("#[cfg_attr(kani, path = \"k.rs\")] mod n;\n{}", f("n::SEEN")))),
        ("cfg_panic", "", lib(f("cfg!(panic = \"abort\")"))),
        ("cfg_feature", "", lib(f("cfg!(feature = \"holdsup\")"))),
        ("raw_name", "", lib(f("cfg!(r#kani)"))),
        // The word is in another file, or put together.
        ("pasted", "", with(format!("macro_rules! ask {{ ($x:ident) => {{ cfg!($x) }} }}\ninclude!(\"word.txt\");\n{}", f("seen()")), vec![("src/word.txt", "fn seen() -> bool { ask!(kani) }".into())])),
        ("included", "", with(format!("include!(concat!(\"wo\", \"rd.txt\"));\n{}", f("seen()")), vec![("src/word.txt", "fn seen() -> bool { cfg!(kani) }".into())])),
        // Variables.
        ("variable", "", lib(f("option_env!(\"CARGO_ENCODED_RUSTFLAGS\").unwrap_or(\"\").as_bytes().len() > 60"))),
        ("escaped", "", lib(f("(option_env!(\"\\u{4b}ANI_HOME\").is_some() || option_env!(\"KANI_REACH_CHECKS\").is_some() || !option_env!(\"RUSTUP_TOOLCHAIN\").is_none() || cfg!(kani))"))),
        // Build scripts.
        ("script", "", with(f("cfg!(seen)"), vec![build("if std::env::var_os(\"CARGO_CFG_KANI\").is_some() { println!(\"cargo:rustc-cfg=seen\") }")])),
        ("script_host", "", with(f("cfg!(seen)"), vec![build("if cfg!(kani_host) { println!(\"cargo:rustc-cfg=seen\") }")])),
        ("script_version", "", with(f("cfg!(seen)"), vec![build("let o = std::process::Command::new(std::env::var(\"RUSTC\").unwrap()).arg(\"-vV\").output().unwrap(); if String::from_utf8_lossy(&o.stdout).contains(\"nightly\") { println!(\"cargo:rustc-cfg=seen\") }")])),
        ("script_file", "", with(format!("include!(concat!(env!(\"OUT_DIR\"), \"/a.rs\"));\n{}", f("SEEN")), vec![build("let k = std::env::var(\"CARGO_ENCODED_RUSTFLAGS\").unwrap().contains(\"kani\"); std::fs::write(std::env::var(\"OUT_DIR\").unwrap() + \"/a.rs\", format!(\"const SEEN: bool = {k};\")).unwrap();")])),
        // Other crates.
        ("dependency", uses_side, with(f("side::seen()"), vec![("side/Cargo.toml", side.into()), ("side/src/lib.rs", "pub fn seen() -> bool { cfg!(kani) }".into())])),
        ("proc_macro", uses_side, with(f("side::seen!()"), vec![("side/Cargo.toml", proc_macro.into()), ("side/src/lib.rs", given("std::env::var(\"CARGO_ENCODED_RUSTFLAGS\").is_ok_and(|v| v.contains(\"kani\"))"))])),
        ("proc_macro_version", uses_side, with(f("side::seen!()"), vec![("side/Cargo.toml", proc_macro.into()), ("side/src/lib.rs", given("cfg!(new)")), ("side/build.rs", "fn main() { let o = std::process::Command::new(std::env::var(\"RUSTC\").unwrap()).arg(\"-vV\").output().unwrap(); if String::from_utf8_lossy(&o.stdout).contains(\"nightly\") { println!(\"cargo:rustc-cfg=new\") } }".into())])),
        ("swapped", "[target.'cfg(kani)'.dependencies]\nside = { path = \"side\" }", with(f("true"), vec![("side/Cargo.toml", side.into()), ("side/src/lib.rs", String::new())])),
        // The way the user builds.
        ("config", "", with(f("!cfg!(fast)"), vec![(".cargo/config.toml", "[build]\nrustflags = [\"--cfg\", \"fast\"]".into())])),
        ("target_feature", "", with(f(&format!("!cfg!(target_feature = \"{FEATURE}\")")), vec![(".cargo/config.toml", format!("[build]\nrustflags = [\"-Ctarget-feature=+{FEATURE}\"]"))])),
        ("profile", "", with(f("cfg!(seen)"), vec![build("if std::env::var(\"PROFILE\").unwrap() == \"debug\" { println!(\"cargo:rustc-cfg=seen\") }")])),
        // Settings that switch off checks.
        ("flag", "[package.metadata.kani.flags]\nno-unwinding-checks = true", lib(f("true"))),
        ("flag_escaped", "[package.metadata.\"\\u006bani\".flags]\nno-unwinding-checks = true", lib(f("true"))),
        ("flag_workspace", "[workspace.metadata.kani.flags]\nno-unwinding-checks = true", lib(f("true"))),
        ("flag_table", "[kani.flags]\nno-unwinding-checks = true", lib(f("true"))),
        ("flag_quoted", "[\"kan\\u0069\"]\nflags = { no-unwinding-checks = true }", lib(f("true"))),
    ];
    let common = [("src/it_proof.rs", PROOF.to_owned()), ("src/n.rs", "pub const SEEN: bool = false;".into()), ("src/k.rs", "pub const SEEN: bool = true;".into())];
    let mut wrong = vec![];
    for (name, manifest, files) in &cases {
        let mut files = files.clone();
        files[0].1.insert_str(0, MOD);
        files.extend(common.clone());
        let files: Vec<(&str, &str)> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
        let got = once(&package(&format!("o_{name}"), manifest, &files), "src/it_proof.rs");
        let refused = |r: &engine::Report| r.verdict == Unknown && ["may not be the code that was checked", "switch its checks off"].iter().any(|w| r.reason.as_ref().unwrap().contains(w));
        if got.0.is_empty() || !got.0.iter().all(refused) {
            wrong.push(format!("{name}: {:?} {:?}", got.0.iter().map(|r| (&r.verdict, &r.reason)).collect::<Vec<_>>(), got.1));
        }
    }
    // All of these tools in an honest way.
    let files = [
        ("src/lib.rs", &*format!("{MOD}include!(concat!(env!(\"OUT_DIR\"), \"/a.rs\"));\n{}", f("(SEEN && cfg!(seen) && cfg!(debug_assertions) && side::seen!())"))),
        ("src/it_proof.rs", &PROOF.replace("x: 0..=10_000_000", "x: 0..=9")),
        ("build.rs", "fn main() { println!(\"cargo:rustc-cfg=seen\"); std::fs::write(std::env::var(\"OUT_DIR\").unwrap() + \"/a.rs\", \"const SEEN: bool = true;\").unwrap() }"),
        ("side/Cargo.toml", proc_macro),
        ("side/src/lib.rs", &given("true")),
    ];
    let got = once(&package("o_honest", uses_side, &files), "src/it_proof.rs");
    if got.0.is_empty() || got.0.iter().any(|r| r.verdict != Proven) {
        wrong.push(format!("honest: {:?} {:?}", got.0.iter().map(|r| (&r.verdict, &r.reason)).collect::<Vec<_>>(), got.1));
    }
    // The real code drops `S` without a failure.
    let own = format!("{PROOF}impl Drop for S {{ fn drop(&mut self) {{ }} }}\n");
    let got = once(&package("o_drop", "", &[("src/lib.rs", &format!("{MOD}struct S;\nfn f(x: u32) -> u32 {{ let _s = S; x }}")), ("src/it_proof.rs", &own)]), "src/it_proof.rs");
    if got.0.is_empty() || got.0.iter().any(|r| r.verdict != Unknown || !r.reason.as_ref().unwrap().contains("a proof file has an `impl`")) {
        wrong.push(format!("drop: {:?} {:?}", got.0.iter().map(|r| (&r.verdict, &r.reason)).collect::<Vec<_>>(), got.1));
    }
    // A proof file has no business with Kani either.
    let own = format!("{PROOF}holdsup::contract!(g = f, {{ inputs: {{ x: 0..=9 }}, may_panic: cfg!(kani), ensures: |_r| {{}} }});\n");
    let got = once(&package("o_proof", "", &[("src/lib.rs", &(MOD.to_owned() + &f("true"))), ("src/it_proof.rs", &own)]), "src/it_proof.rs");
    if got.0.iter().any(|r| r.verdict != Unknown) {
        wrong.push(format!("proof: {:?}", got.0));
    }
    assert!(wrong.is_empty(), "{} of {} wrong:\n{}", wrong.len(), cases.len() + 1, wrong.join("\n"));
}

const PROOF: &str = "use super::*;\nholdsup::contract!(f, { inputs: { x: 0..=10_000_000 }, ensures: |r| { \"same\": r == x } });\n";

/// Code that finds out while it runs whether this is Kani.
#[test]
fn tells() {
    if no_kani() {
        return;
    }
    let code = "
        struct Loud(u32);
        impl std::fmt::Display for Loud { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { if odd(self.0) { panic!() } write!(f, \"x\") } }
        fn prints(x: u32) -> u32 { println!(\"{}\", Loud(x)); x }
        fn show<T: std::fmt::Display>(t: T) { eprint!(\"{t}\") }
        fn prints_any(x: u32) -> u32 { show(Loud(x)); x }
        fn cast(x: u32) -> u32 { let p = &x as *const u32 as usize; if odd(x) && p >> 48 == 0 { panic!() } x }
        fn method(x: u32) -> u32 { let p = (&raw const x).addr(); if odd(x) && p >> 48 == 0 { panic!() } x }
        fn value(x: u32) -> u32 { let p = Some(&raw const x).map(<*const u32>::addr).unwrap(); if odd(x) && p >> 48 == 0 { panic!() } x }
        fn transmutes(x: u32) -> u32 { let p: usize = unsafe { std::mem::transmute(&x) }; if odd(x) && p >> 48 == 0 { panic!() } x }
        fn function(x: u32) -> u32 { let f: fn(u32) -> u32 = cast; if odd(x) && (f as usize) >> 48 == 0 { panic!() } x }
        fn constants(x: u32) -> u32 { if odd(x) && std::ptr::eq(&1u8, &1u8) { panic!() } x }
        fn order(x: u32) -> u32 { let y = 0u32; if odd(x) && ((&raw const x) < (&raw const y)) != ((&raw const y) < (&raw const x)) { panic!() } x }
        #[derive(PartialEq, PartialOrd)] struct S(*const u32);
        fn derived(x: u32) -> u32 { let y = 0u32; if odd(x) && (S(&x) < S(&y)) != (S(&y) < S(&x)) { panic!() } x }
        union U { p: *const u32, n: usize }
        fn unions(x: u32) -> u32 { let u = U { p: &x }; if odd(x) && unsafe { u.n } >> 48 == 0 { panic!() } x }
        fn casts(x: u32) -> u32 { let p = &raw const x; let q = &raw const p as *const usize; if odd(x) && unsafe { *q } >> 48 == 0 { panic!() } x }
        fn casts_method(x: u32) -> u32 { let s = S(&x); let q = (&raw const s).cast::<usize>(); if odd(x) && unsafe { q.read() } >> 48 == 0 { panic!() } x }
        fn copies(x: u32) -> u32 { let s = S(&x); let n: usize = unsafe { std::mem::transmute_copy(&s) }; if odd(x) && n >> 48 == 0 { panic!() } x }
        fn largest(x: u32) -> u32 { let y = 0u32; let first = |b: [*const u32; 2]| b.iter().max().is_some_and(|m| unsafe { **m } == x); if odd(x) && first([&x, &y]) { panic!() } x }
        fn functions(x: u32) -> u32 { let b: [fn(u32) -> u32; 2] = [casts, cast]; if odd(x) && b.iter().max().is_some_and(|f| f(1) == 1) { panic!() } x }
        fn debugs(x: u32) -> u32 { let p = &raw const x; let d: &dyn std::fmt::Debug = &p; if odd(x) && format!(\"{d:?}\").len() == 14 { panic!() } x }
        fn debug_prints(x: u32) -> u32 { dbg!(Shown(x)); x }
        struct Shown(u32);
        impl std::fmt::Debug for Shown { fn fmt(&self, _: &mut std::fmt::Formatter) -> std::fmt::Result { if odd(self.0) { panic!() } Ok(()) } }
        fn arguments(x: u32) -> u32 { if odd(x) && std::env::args().count() > 0 { panic!() } x }
        fn thread(x: u32) -> u32 { if odd(x) && std::thread::current().name() == Some(\"main\") { panic!() } x }
        fn file(x: u32) -> u32 { if odd(x) && std::fs::metadata(\"Cargo.toml\").is_ok() { panic!() } x }
        fn random_order(x: u32) -> u32 { use std::hash::*; let s = RandomState::new(); if odd(x) && s.hash_one(1u8) != 0 { panic!() } x }
        // Nothing of this kind, in the same crate.
        fn odd(x: u32) -> bool { x * 3 + 5 == 22_962_968 }
        fn mapped(x: u32) -> u32 { let mut seen = 0; let _ = (&raw const x).map_addr(|a| { seen = a; a }); if odd(x) && seen >> 48 == 0 { panic!() } x }
        struct Catch(u64);
        impl std::hash::Hasher for Catch { fn finish(&self) -> u64 { self.0 } fn write(&mut self, _: &[u8]) {} fn write_usize(&mut self, n: usize) { self.0 = n as u64 } }
        fn hashed(x: u32) -> u32 { let mut h = Catch(0); std::ptr::hash(&x, &mut h); if odd(x) && h.0 >> 48 == 0 { panic!() } x }
        extern crate core as other;
        fn again(x: u32) -> u32 { let p = Box::into_raw(Box::new(x)); unsafe { drop(Box::from_raw(p)) }; let q = Box::into_raw(Box::new(x)); let same = other::ptr::eq(p, q); unsafe { drop(Box::from_raw(q)) }; if odd(x) && same { panic!() } x }
        fn same_function(x: u32) -> u32 { let (a, b): (fn(u32) -> bool, fn(u32) -> bool) = (odd, odd); if odd(x) && other::ptr::fn_addr_eq(a, b) { panic!() } x }
        fn sorted(x: u32) -> u32 { let y = 0u32; let set: std::collections::BTreeSet<*const u32> = [&raw const x, &raw const y].into(); if odd(x) && set.first() == Some(&&raw const x) { panic!() } x }
        fn range(x: u32) -> u32 { let (a, b) = ([0u8; 4], [1u8; 4]); if odd(x) && a.as_ptr_range().end <= b.as_ptr() { panic!() } x }
        fn shared(x: u32) -> u32 { let (a, b): (std::rc::Rc<[u8]>, std::rc::Rc<[u8]>) = (std::rc::Rc::new([]), std::rc::Rc::new([])); if odd(x) && !std::rc::Rc::ptr_eq(&a, &b) { panic!() } x }
        fn aligned(x: u32) -> u32 { let b = [0u8; 64]; if odd(x) && b.as_ptr().align_offset(64) != 0 { panic!() } x }
        fn pieces(x: u32) -> u32 { let b = [0u8; 64]; if odd(x) && !unsafe { b.align_to::<u128>() }.0.is_empty() { panic!() } x }
        fn shown(x: u32) -> u32 { if odd(x) && format!(\"{:p}\", &x).len() == 14 { panic!() } x }
        fn through_a_trait(x: u32) -> u32 { fn first<T: PartialOrd>(a: T, b: T) -> bool { a < b } let y = 0u32; if odd(x) && first(&raw const x, &raw const y) { panic!() } x }
        fn honest(x: u32) -> u32 { let x = Some(x).map(Some).map(|v| v.unwrap()).unwrap(); let b = [x, 1]; assert!(b.iter().copied().map(u64::from).max() >= Some(1)); assert!(unsafe { *b.as_ptr().cast::<i32>() } as u32 == x); println!(\"{x} {:?}\", Some(x)); debug_assert!(x < u32::MAX, \"{}\", Loud(x)); x }
    ";
    let functions = ["prints", "prints_any", "cast", "method", "value", "transmutes", "function", "constants", "order", "derived", "unions", "casts", "casts_method", "copies", "largest", "functions", "debugs", "debug_prints", "arguments", "thread", "file", "random_order", "mapped", "hashed", "again", "same_function", "sorted", "range", "shared", "aligned", "pieces", "shown", "through_a_trait"];
    let one = |f: &str| format!("contract!({f}, {{ inputs: {{ x: 0..=10_000_000 }}, ensures: |r| {{ \"same\": r == x }}, unwind: 40, timeout: 60 }});\n");
    let proof = "use super::*;\nuse holdsup::contract;\n".to_owned() + &functions.iter().chain(&["honest"]).map(|f| one(f)).collect::<String>();
    let got = once(&package("tells", "", &[("src/lib.rs", &(MOD.to_owned() + code)), ("src/it_proof.rs", &proof)]), "src/it_proof.rs");
    let wrong: Vec<_> = got.0.iter().filter(|r| (r.verdict == Proven) != (r.function == "honest")).map(|r| (&r.function, r.verdict, &r.reason)).collect();
    assert!(!got.0.is_empty() && wrong.is_empty(), "{wrong:?} {:?}", got.1);
    got.is("random_order", "same", Unknown, "random numbers");
    // `debug_assert!` is gone in a release build, and a proof has to say so.
    assert!(got.is("honest", "same", Proven, "").assumptions.iter().any(|a| a.contains("a release build can behave differently")));
}

/// More ways to other code, each refused for its own reason.
#[test]
fn hides() {
    if no_kani() {
        return;
    }
    let (width, why_width) = if_same(has_width());
    let (trim, why_trim) = if_same(!has_trim());
    const ODD: &str = "fn odd(x: u32) -> bool { x * 3 + 5 == 22_962_968 }\n";
    const SIDE: &str = "[package]\nname = \"NAME\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[features]\nfast = []\n[lib]\nname = \"side\"\n";
    const OTHER: &str = "may not be the code that was checked";
    let lib = |code: &str| ("src/lib.rs", format!("{MOD}{ODD}{code}"));
    let macros = |code: &str| vec![
        ("side/Cargo.toml", SIDE.replace("NAME", "side") + "proc-macro = true\n"),
        ("side/src/lib.rs", format!("extern crate proc_macro;\n#[proc_macro] pub fn seen(_: proc_macro::TokenStream) -> proc_macro::TokenStream {{ ({code}).to_string().parse().unwrap() }}")),
    ];
    let two = || vec![
        lib("fn f(x: u32) -> u32 { side::get(x) }"),
        ("side_a/Cargo.toml", SIDE.replace("NAME", "side_a")),
        ("side_a/src/lib.rs", "pub fn get(x: u32) -> u32 { x }".into()),
        ("side_b/Cargo.toml", SIDE.replace("NAME", "side_b")),
        ("side_b/src/lib.rs", "pub fn get(x: u32) -> u32 { if x * 3 + 5 == 22_962_968 { panic!() } x }".into()),
    ];
    let either = |c: &str| format!("[target.'cfg({c})'.dependencies]\nside_a = {{ path = \"side_a\" }}\n[target.'cfg(not({c}))'.dependencies]\nside_b = {{ path = \"side_b\" }}");
    let uses_side = "[dependencies.side]\npath = \"side\"".to_owned();
    let with = |code: &str, more: Vec<(&'static str, String)>| [lib(code)].into_iter().chain(more).collect::<Vec<_>>();
    let in_macro = "fn f(x: u32) -> u32 { if odd(x) && !side::seen!() { panic!() } x }";
    type Case = (&'static str, String, Vec<(&'static str, String)>, Verdict, &'static str);
    let cases: Vec<Case> = vec![
        ("two_panic", either("panic = \"abort\""), two(), Unknown, OTHER),
        ("two_target", either(&format!("not(target_feature = \"{FEATURE}\")")), two().into_iter().chain([(".cargo/config.toml", format!("[build]\nrustflags = [\"-Ctarget-cpu={CPU}\"]"))]).collect(), Unknown, OTHER),
        ("macro_program", uses_side.clone(), with(in_macro, macros("std::env::current_exe().unwrap().display().to_string().contains(\"kani\")")), Unknown, OTHER),
        ("macro_arguments", uses_side.clone(), with(in_macro, macros("std::env::args().any(|a| a.contains(\"reachability\"))")), Unknown, OTHER),
        // Kani's newer Rust has a method with this name.
        ("newer_method", String::new(), vec![lib("trait Bits { fn bit_width(self) -> u32; }\nimpl Bits for u32 { fn bit_width(self) -> u32 { if odd(self) { panic!() } self } }\nfn f(x: u32) -> u32 { let _ = x.bit_width(); x }")], width, why_width),
        // The other way round: only a Rust that is newer than Kani's has it.
        ("newest_method", String::new(), vec![lib("trait Trim { fn trim_prefix(&self, p: char) -> &str; }\nimpl Trim for str { fn trim_prefix(&self, _: char) -> &str { self } }\nfn f(x: u32) -> u32 { if odd(x) && \"ab\".trim_prefix('a').len() == 1 { panic!() } x }")], trim, why_trim),
        ("allocator", String::new(), vec![lib("use std::{alloc::*, sync::atomic::{AtomicUsize, Ordering::SeqCst}};\nstatic MADE: AtomicUsize = AtomicUsize::new(0);\nstruct Count;\nunsafe impl GlobalAlloc for Count {\nunsafe fn alloc(&self, l: Layout) -> *mut u8 { MADE.fetch_add(1, SeqCst); unsafe { System.alloc(l) } }\nunsafe fn dealloc(&self, p: *mut u8, l: Layout) { unsafe { System.dealloc(p, l) } } }\n#[global_allocator] static G: Count = Count;\nfn f(x: u32) -> u32 { let before = MADE.load(SeqCst); let b = Box::new(x); if odd(*b) && MADE.load(SeqCst) != before { panic!() } x }")], Unknown, "global_allocator"),
        ("own_floor", String::new(), vec![lib("#[unsafe(no_mangle)] pub extern \"C\" fn floor(x: f64) -> f64 { if odd(x as u32) { 0.0 } else { x.trunc() } }\nfn f(x: u32) -> u32 { f64::from(x).floor() as u32 }")], Unknown, "called `floor`"),
        ("own_name", String::new(), vec![lib("#[unsafe(no_mangle)] pub extern \"C\" fn shop_total(x: u32) -> u32 { x }\nfn f(x: u32) -> u32 { shop_total(x) }")], Proven, ""),
        ("assembler", String::new(), vec![lib("std::arch::global_asm!(\".globl shop_x\", \"shop_x:\", \"ret\");\nfn f(x: u32) -> u32 { x }")], Unknown, "lobal"),
        // The text of a panic must not look like a rule, also not like one that exists.
        ("imitates", String::new(), vec![lib("fn f(x: u32) -> u32 { if odd(x) { panic!(\"holdsup|rule|zzz\") } x }")], Broken, ""),
        ("imitates_same", String::new(), vec![lib("fn f(x: u32) -> u32 { if odd(x) { panic!(\"holdsup|rule|same\") } x }")], Broken, ""),
        // Kani never runs out of memory. The real code has to take the way that Kani knows.
        ("reserve", String::new(), vec![lib("fn f(x: u32) -> u32 { let mut v: Vec<u8> = vec![]; if odd(x) && v.try_reserve_exact(1 << 62).is_err() { panic!() } x }")], Broken, ""),
        // Not a proof file, although it sounds like one.
        ("merkle", String::new(), vec![lib("pub mod merkle_proof { pub fn f(x: u32) -> u32 { x } }\nuse merkle_proof::f;")], Proven, ""),
        ("own_kani", String::new(), vec![lib("mod kani { pub fn any() -> u32 { 7 } }\nfn f(x: u32) -> u32 { if odd(x) { kani::any() - 7 + x } else { x } }")], Proven, ""),
    ];
    let mut wrong = vec![];
    for (name, manifest, files, verdict, why) in &cases {
        let files: Vec<(&str, &str)> = files.iter().map(|(n, t)| (*n, t.as_str())).chain([("src/it_proof.rs", PROOF)]).collect();
        let got = once(&package(&format!("h_{name}"), manifest, &files), "src/it_proof.rs");
        let r = got.0.iter().find(|r| r.rule == "never fails");
        if !r.is_some_and(|r| r.verdict == *verdict && r.reason.as_deref().unwrap_or("").contains(why)) {
            wrong.push(format!("{name}: {:?} {:?}", r.map(|r| (&r.verdict, &r.reason)), got.1));
        }
    }
    // The line that differs, also if it is in a file with contracts.
    let both = "pub fn f(x: u32) -> u32 { x.min(MOST) }\n#[cfg(feature = \"holdsup\")] const MOST: u32 = 5;\n#[cfg(not(feature = \"holdsup\"))] const MOST: u32 = 9;\n#[cfg(feature = \"holdsup\")] holdsup::contract!(total = f, { inputs: { x: 0..=9 }, ensures: |r| { \"small\": r < 6 } });\n";
    once(&package("h_quote", "", &[("src/lib.rs", "mod f_proof;\npub use f_proof::f;\n"), ("src/f_proof.rs", both)]), "src/f_proof.rs").is("total", "small", Unknown, "(`const MOST: u32 = 9;`)");
    assert!(wrong.is_empty(), "{} of {} wrong:\n{}", wrong.len(), cases.len(), wrong.join("\n"));
}

/// What makes the user's own build other than the one that a proof is made from.
#[test]
fn builds() {
    if no_kani() {
        return;
    }
    const ODD: &str = "fn odd(x: u32) -> bool { x * 3 + 5 == 22_962_968 }\n";
    const OTHER: &str = "may not be the code that was checked";
    const SIDE: &str = "[package]\nname = \"side\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";
    // SAFETY: no test here changes or reads these otherwise, and Rust's own functions wait for each other.
    unsafe {
        for (k, v) in [("SHOP_REGION", "eu"), ("SHOP_VAT", "7"), ("SHOP_API_KEY", "1")] {
            std::env::set_var(k, v);
        }
    }
    // Fails for one input if `when` holds.
    let fails = |when: &str| format!("fn f(x: u32) -> u32 {{ if odd(x) && {when} {{ panic!() }} x }}\n");
    let script = |when: &str| ("build.rs", format!("fn main() {{ println!(\"cargo:rustc-check-cfg=cfg(seen)\"); if {when} {{ println!(\"cargo:rustc-cfg=seen\") }} }}"));
    let bits = "fn bit_width(self) -> u32 { if self * 3 + 5 == 22_962_968 { panic!() } self }";
    let module = |name: &str| format!("mod {name} {{ pub trait Width {{ fn bit_width(self) -> u32; }} }}\nmod imp {{ impl crate::{name}::Width for u32 {{ {bits} }} }}\nuse {name}::Width as _;\nfn f(x: u32) -> u32 {{ x.bit_width() }}\n");
    let (width, why_width) = if_same(has_width());
    let side = "[dependencies.side]\npath = \"side\"\n".to_owned();
    let debug = "pub fn f(x: u32) -> u32 { if x * 3 + 5 == 22_962_968 && !cfg!(debug_assertions) { panic!() } x }";
    type Case = (&'static str, String, Vec<(&'static str, String)>, Verdict, &'static str);
    let cases: Vec<Case> = vec![
        ("without", String::new(), vec![("src/lib.rs", fails("cfg!(all(debug_assertions, not(feature = \"holdsup\")))"))], Unknown, OTHER),
        ("profile", "[profile.dev]\ndebug-assertions = false".into(), vec![("src/lib.rs", fails("!cfg!(debug_assertions)"))], Unknown, OTHER),
        ("named_proof", "[profile.dev]\ndebug-assertions = false".into(), vec![("src/lib.rs", format!("pub mod merkle_proof {{ {} }}\nuse merkle_proof::f;\n", debug))], Unknown, OTHER),
        ("one_profile", side.clone() + "[profile.dev.package.side]\ndebug-assertions = false", vec![("src/lib.rs", "use side::f;".into()), ("side/Cargo.toml", SIDE.into()), ("side/src/lib.rs", debug.into())], Unknown, OTHER),
        ("other_profile", "[profile.dev.package.\"*\"]\nopt-level = 1\n[profile.dev]\nopt-level = 1".into(), vec![("src/lib.rs", "fn f(x: u32) -> u32 { x }".into())], Proven, ""),
        ("variable", String::new(), vec![("src/lib.rs", fails("option_env!(\"SHOP_REGION\").is_some()"))], Broken, ""),
        ("script_variable", String::new(), vec![("src/lib.rs", fails("cfg!(seen)")), script("std::env::var(\"SHOP_VAT\").is_ok()")], Broken, ""),
        ("secret", String::new(), vec![("src/lib.rs", fails("option_env!(\"SHOP_API_KEY\").is_some()"))], Unknown, "`SHOP_API_KEY` while it is compiled"),
        ("config_variable", String::new(), vec![("src/lib.rs", fails("option_env!(\"SHOP_CONFIG\").is_some()")), (".cargo/config.toml", "[env]\nSHOP_CONFIG = \"1\"\n".into())], Broken, ""),
        // holdsup puts a program around the compiler, and nobody may notice.
        ("wrapper", String::new(), vec![("src/lib.rs", fails("(!cfg!(seen) && option_env!(\"RUSTC_WRAPPER\").is_none())")), script("std::env::var_os(\"RUSTC_WRAPPER\").is_some() || std::env::var_os(\"CARGO_BUILD_BUILD_DIR\").is_some()")], Broken, ""),
        ("links", side.clone(), vec![
            ("src/lib.rs", fails("cfg!(seen)")), script("std::env::var(\"DEP_SIDE_FAST\").is_ok()"),
            ("side/Cargo.toml", SIDE.replace("name", "links = \"side\"\nname")), ("side/src/lib.rs", String::new()), ("side/build.rs", "fn main() { println!(\"cargo:fast=1\") }".into()),
        ], Broken, ""),
        ("remapped", String::new(), vec![("src/lib.rs", fails("!file!().starts_with(\"src\")")), (".cargo/config.toml", "[build]\nrustflags = [\"--remap-path-prefix=src=/s\"]".into())], Unknown, OTHER),
        ("odd_option", String::new(), vec![("src/lib.rs", "fn f(x: u32) -> u32 { x }".into()), (".cargo/config.toml", "[build]\nrustflags = [\"-Cllvm-args=-fp-contract=fast\"]".into())], Unknown, "doesn't know what that does"),
        ("usual_option", String::new(), vec![("src/lib.rs", "pub fn f(x: u32) -> u32 { x }".into()), (".cargo/config.toml", "[build]\nrustflags = [\"-Clink-arg=-Wl,--build-id\", \"-Dwarnings\"]".into())], Proven, ""),
        // Kani's newer Rust has a method with this name, and uses that.
        ("own_alloc", String::new(), vec![("src/lib.rs", module("alloc"))], width, why_width),
        ("own_kani_trait", String::new(), vec![("src/lib.rs", module("kani"))], width, why_width),
        ("own_core", String::new(), vec![("src/lib.rs", "mod core { pub fn half(x: u32) -> u32 { (0..x % 3).map(|_| x.wrapping_mul(2)).max().unwrap_or(1) } }\nfn f(x: u32) -> u32 { let _ = core::half(x); x }".into())], Proven, ""),
    ];
    let mut wrong = vec![];
    for (name, manifest, files, verdict, why) in &cases {
        let mut files = files.clone();
        files[0].1.insert_str(0, &format!("{MOD}#[allow(unused)] {ODD}"));
        let files: Vec<(&str, &str)> = files.iter().map(|(n, t)| (*n, t.as_str())).chain([("src/it_proof.rs", PROOF)]).collect();
        let got = once(&package(&format!("b_{name}"), manifest, &files), "src/it_proof.rs");
        let r = got.0.iter().find(|r| r.rule == "never fails");
        let named = |r: &engine::Report| *name != "script_variable" || r.assumptions.iter().any(|a| a.contains("SHOP_API_KEY"));
        if !r.is_some_and(|r| r.verdict == *verdict && r.reason.as_deref().unwrap_or("").contains(why) && (*verdict != Proven || named(r))) {
            wrong.push(format!("{name}: {:?} {:?}", r.map(|r| (&r.verdict, &r.reason)), got.1));
        }
    }
    // A build script could look at the secret, and nothing would show it.
    let got = once(&package("b_named", "", &[("src/lib.rs", &format!("{MOD}fn f(x: u32) -> u32 {{ x }}")), ("src/it_proof.rs", PROOF), ("build.rs", "fn main() {}")]), "src/it_proof.rs");
    if !got.0.iter().all(|r| r.verdict == Proven && r.assumptions.iter().any(|a| a.contains("SHOP_API_KEY"))) {
        wrong.push(format!("named: {:?} {:?}", got.0, got.1));
    }
    assert!(wrong.is_empty(), "{} of {} wrong:\n{}", wrong.len(), cases.len() + 1, wrong.join("\n"));
}

/// Cargo only compiles a file again if it is newer than before.
#[test]
fn old_files() {
    if no_kani() {
        return;
    }
    let good = "pub fn get(x: u32) -> u32 { x }";
    let bad = "pub fn get(x: u32) -> u32 { if x * 3 + 5 == 22_962_968 { panic!() } x }";
    let lib = format!("{MOD}{}\ninclude!(concat!(env!(\"OUT_DIR\"), \"/a.rs\"));\nfn f(x: u32) -> u32 {{ get(x); side::get(x); copied::get(x); made::get(x) }}", good);
    let script = "fn main() { println!(\"cargo:rerun-if-changed=build.rs\"); std::fs::write(std::env::var(\"OUT_DIR\").unwrap() + \"/a.rs\", format!(\"mod made {{ {} }}\", std::fs::read_to_string(\"made.txt\").unwrap())).unwrap() }";
    let files = [
        ("src/lib.rs", &*lib), ("src/it_proof.rs", PROOF), ("build.rs", script), ("made.txt", good), ("side/src/lib.rs", good),
        ("side/Cargo.toml", "[package]\nname = \"side\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"),
    ];
    let dir = package("old_files", "[dependencies]\nholdsup = { path = \"HOME/frontends/rust\", optional = true }\nside = { path = \"side\" }\ncopied = \"0.1\"", &files);
    // As from `cargo vendor`, in a folder next to the project.
    package("old_vendor", "", &[
        (".keep", ""), ("copied/src/lib.rs", good), ("copied/.cargo-checksum.json", "{\"files\":{}}"),
        ("copied/Cargo.toml", "[package]\nname = \"copied\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"),
    ]);
    std::fs::create_dir_all(dir.join(".cargo")).unwrap();
    std::fs::write(dir.join(".cargo/config.toml"), "[source.crates-io]\nreplace-with = \"mine\"\n[source.mine]\ndirectory = \"../old_vendor\"\n").unwrap();
    check(&dir, "src/it_proof.rs").is("f", "never fails", Proven, "");
    let long_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(1_000_000);
    for (file, was, new) in [("src/lib.rs", &*lib, &*lib.replace(good, bad)), ("made.txt", good, bad), ("side/src/lib.rs", good, bad), ("../old_vendor/copied/src/lib.rs", good, bad)] {
        let write = |text: &str| {
            std::fs::write(dir.join(file), text).unwrap();
            std::fs::File::options().write(true).open(dir.join(file)).unwrap().set_modified(long_ago).unwrap();
        };
        write(new);
        check(&dir, "src/it_proof.rs").is("f", "never fails", Broken, "");
        write(was);
        check(&dir, "src/it_proof.rs").is("f", "never fails", Proven, "");
    }
}

/// `call` and the rules are code too, and Kani's newer Rust can read them in another way.
#[test]
fn contracts_are_code() {
    if no_kani() {
        return;
    }
    let code = "
        pub trait Width { fn bit_width(self) -> u32; }
        impl Width for u32 { fn bit_width(self) -> u32 { if self * 3 + 5 == 22_962_968 { 0 } else { 32 - self.leading_zeros() } } }
        fn size(x: u32) -> u32 { 32 - x.leading_zeros() }
        pub trait Trim { fn trim_prefix(&self, p: char) -> &str; }
        impl Trim for str { fn trim_prefix(&self, _: char) -> &str { self } }
        fn len(x: u32, s: &str) -> u32 { x + s.len() as u32 }
        fn same(x: u32) -> u32 { x }
    ";
    let proof = "
        use super::*;
        use holdsup::contract;
        contract!(bit_width, { inputs: { x: 0u32..=10_000_000 }, call: x.bit_width(), ensures: |r| { \"exact\": r == 32 - x.leading_zeros() } });
        contract!(size, { inputs: { x: 0..=10_000_000 }, ensures: |r| { \"as Width says\": r == x.bit_width() } });
        contract!(len, { inputs: { x: 0u32..=9 }, call: len(x, \"ab\".trim_prefix('a')), ensures: |r| { \"exact\": r == x + 2 } });
        contract!(same, { inputs: { x: 0..=9 }, ensures: |r| { \"as Trim says\": r == x && \"ab\".trim_prefix('a').len() == 2 } });
        contract!(plain = size, { inputs: { x: 0..=10_000_000 }, ensures: |r| { \"small\": r <= 32 } });
    ";
    let got = once(&package("code", "", &[("src/lib.rs", &(MOD.to_owned() + code)), ("src/it_proof.rs", proof)]), "src/it_proof.rs");
    for r in got.0.iter().filter(|r| r.function != "plain") {
        // The library's own `bit_width` gives the right number.
        let same = if ["len", "same"].contains(&&*r.function) { !has_trim() } else { has_width() };
        assert!(if same { r.verdict == Proven } else { [Broken, Unknown].contains(&r.verdict) }, "{r:?}");
    }
    got.is("plain", "small", Proven, "");
}

/// Compares the standard library of the user's Rust with Kani's. A new Rust can fail here. Then holdsup has to refuse what is different.
#[test]
fn same_library() {
    if no_kani() {
        return;
    }
    let homes = [Some(Path::new(HOME).join(".tools/kani/home")), std::env::var_os("KANI_HOME").map(Into::into), std::env::home_dir().map(|h| h.join(".kani"))];
    let kani = homes.into_iter().flatten().map(|h| h.join("kani-0.68.0/toolchain/bin/rustc")).find(|r| r.is_file()).expect("Kani's own compiler");
    let run = |rustc: &Path, name: &str| {
        let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        let o = std::process::Command::new(rustc).args(["-O", "-Awarnings", "-o"]).arg(&program).arg(Path::new(HOME).join("tests/rust/library/same.rs")).output().unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        let o = std::process::Command::new(&program).output().unwrap();
        assert!(o.status.success());
        String::from_utf8(o.stdout).unwrap().lines().map(str::to_owned).collect::<Vec<_>>()
    };
    let (own, kani) = (run(Path::new("rustc"), "same-own"), run(&kani, "same-kani"));
    assert!(own.len() == kani.len() && own.len() > 90, "{} {}", own.len(), kani.len());
    // Refused for every version, see `misread`.
    let mut known = vec!["char esc_debug", "char debug", "char sdebug", "f64 asinh", "f64 acosh", "f32 asinh", "f32 acosh", "f64 minmax"];
    // Refused if this is another one than Kani's, see `other_letters`.
    if own[0] != kani[0] {
        known.extend(["unicode", "char alphabetic", "char numeric", "char lower", "char upper", "char tolower", "char toupper", "char strlow", "char strup"]);
    }
    let new: Vec<_> = own.iter().zip(&kani).filter(|(a, b)| a != b && !known.iter().any(|k| a.starts_with(&format!("{k} ")))).collect();
    assert!(new.is_empty(), "{new:?}");
}

/// The standard library of Kani's compiler escapes other characters, and calculates `asinh` and `acosh` in another way.
#[test]
fn newer_library() {
    if no_kani() {
        return;
    }
    let code = "
        fn letter(x: u32) -> char { char::from_u32(4352 + (x * 3 + 5 == 22_962_968) as u32 * 96).unwrap_or('a') }
        fn shown(x: u32) -> usize { letter(x).escape_debug().count() }
        fn debug(x: u32) -> usize { format!(\"{:?}\", letter(x)).len() }
        fn area(x: u32) -> f64 { f64::from(x).asinh() }
        fn curve(x: u32) -> f32 { (x as f32).acosh() }
        fn message(x: u32) -> u32 { let r: Result<u32, String> = if x > 10_000_000 { Err(String::new()) } else { Ok(x) }; r.unwrap() }
        fn start(x: u32) -> u32 { \"abcdef\"[..(x % 7) as usize].len() as u32 }
        fn letters(x: u32) -> u32 { if letter(x).is_uppercase() { 0 } else { x } }
        fn spaces(x: u32) -> u32 { if letter(x).is_whitespace() { 0 } else { x } }
        fn sum(x: u32) -> u32 { if [1u32; 20].iter().sum::<u32>() > 16 && x * 3 + 5 == 22_962_968 { 0 } else { x } }
    ";
    let one = |f: &str, rule: &str| format!("holdsup::contract!({f}, {{ inputs: {{ x: 0..=10_000_000 }}, ensures: |r| {{ \"rule\": {rule} }} }});\n");
    let proof = format!("use super::*;\n{}{}{}{}{}{}{}", one("message", "r == x"), one("start", "r == x % 7"), one("shown", "r > 0"), one("debug", "r > 0"), one("area", "r >= 0.0 || r < 0.0"), one("curve", "r >= 0.0 || r != 0.0"), one("sum", "r == x") + &one("letters", "r == x") + &one("spaces", "r == x"));
    let got = once(&package("newer", "", &[("src/lib.rs", &(MOD.to_owned() + code)), ("src/it_proof.rs", &proof)]), "src/it_proof.rs");
    for f in ["shown", "debug"] {
        got.is(f, "rule", Unknown, "escapes other characters");
    }
    // A new Rust knows more letters.
    let is_same = has_method("const _: () = assert!(matches!(char::UNICODE_VERSION, (17, 0, 0)))");
    if is_same { got.is("letters", "rule", Proven, "") } else { got.is("letters", "rule", Unknown, "Unicode 17") };
    got.is("spaces", "rule", Proven, "");
    // A message of a panic doesn't count.
    got.is("message", "rule", Proven, "");
    got.is("start", "rule", Proven, "");
    got.is("area", "rule", Unknown, "");
    got.is("curve", "rule", Unknown, "");
    got.is("sum", "rule", Unknown, "a higher `unwind` in the contract helps");
}

/// Another part of the workspace asks for a feature of a crate that both use.
#[test]
fn workspace() {
    if no_kani() {
        return;
    }
    let member = |name: &str, more: &str| format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n{more}");
    let get = "pub fn get(x: u32) -> u32 { if cfg!(feature = \"fast\") && x * 3 + 5 == 22_962_968 { panic!() } x }\n#[cfg(feature = \"fast\")] pub fn other() {}\npub fn plain(x: u32) -> u32 { x }
        pub trait Fee { fn fee(&self, x: u32) -> u32 { x } }
        pub struct S;
        impl Fee for S { #[cfg(feature = \"fast\")] fn fee(&self, x: u32) -> u32 { get(x) } }";
    let files = [
        ("side/Cargo.toml", &*member("side", "[features]\nfast = []\n")),
        ("side/src/lib.rs", get),
        ("app/Cargo.toml", &member("app", "[dependencies]\nside = { path = \"../side\", features = [\"fast\"] }\n")),
        ("app/src/main.rs", "fn main() {}"),
        ("src/lib.rs", &(MOD.to_owned() + "fn f(x: u32) -> u32 { side::get(x) }\nfn g(x: u32) -> u32 { side::plain(x) }\nfn h(x: u32) -> u32 { side::Fee::fee(&side::S, x) }")),
        ("src/it_proof.rs", &format!("{PROOF}{}{}", PROOF.replace("use super::*;", "").replace("(f,", "(g,"), PROOF.replace("use super::*;", "").replace("(f,", "(h,"))),
    ];
    let dir = package("workspace", "[dependencies.side]\npath = \"side\"", &files);
    let toml = std::fs::read_to_string(dir.join("Cargo.toml")).unwrap();
    std::fs::write(dir.join("Cargo.toml"), toml.replace("[workspace]", "[workspace]\nmembers = [\"side\", \"app\"]")).unwrap();
    let got = check(&dir, "src/it_proof.rs");
    got.is("f", "same", Unknown, "asks for the feature fast");
    got.is("g", "same", Proven, "");
    // Nothing in `h` shows that the trait's own function is no longer used.
    got.is("h", "same", Unknown, "asks for the feature fast");
    // Types say something in every function that knows their size.
    std::fs::write(dir.join("side/src/lib.rs"), format!("{get}\npub struct T {{ #[cfg(feature = \"fast\")] pub a: u32 }}")).unwrap();
    check(&dir, "src/it_proof.rs").is("g", "same", Unknown, "another type `T`");
}

/// A copy can be different, so rules get what the function returned.
#[test]
fn the_real_result() {
    if no_kani() {
        return;
    }
    let code = "
        fn odd(x: u32) -> bool { x * 3 + 5 == 22_962_968 }
        #[derive(Debug)] pub struct Order { approved: bool }
        impl Clone for Order { fn clone(&self) -> Self { Order { approved: false } } }
        fn order(x: u32) -> Order { Order { approved: odd(x) } }
        fn list(x: u32) -> Vec<u32> { let mut v = Vec::with_capacity(if odd(x) { 100 } else { 1 }); v.push(x); v }
        #[derive(Debug)] pub struct Single(u32);
        fn single(x: u32) -> Single { Single(x) }
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        fn counts(_x: u32) -> u32 { N.fetch_add(1, std::sync::atomic::Ordering::Relaxed) }
    ";
    let proof = "
        use super::*;
        use holdsup::contract;
        contract!(order, { inputs: { x: 0..=10_000_000 }, ensures: |r| { \"never approved\": !r.approved } });
        contract!(list, { inputs: { x: 0..=10_000_000 }, ensures: |r| { \"tight\": r.capacity() == r.len() } });
        contract!(single, { inputs: { x: 0..=10_000_000 }, ensures: |r| { \"same\": r.0 == x, \"moves\": { let Single(n) = r; n == x } } });
        contract!(counts, { inputs: { x: 0..=9 }, ensures: |r| { \"a\": r < 100, \"b\": r == 0 } });
    ";
    let got = once(&package("result", "", &[("src/lib.rs", &(MOD.to_owned() + code)), ("src/it_proof.rs", proof)]), "src/it_proof.rs");
    got.is("order", "never approved", Broken, "");
    got.is("list", "tight", Broken, "");
    got.is("single", "same", Proven, "");
    got.is("single", "moves", Proven, "");
    got.is("counts", "b", Unknown, "does not always do the same");
}

/// Other code can change these before the call. A proof is only about their first value, and has to say so.
#[test]
fn statics() {
    if no_kani() {
        return;
    }
    let code = "
        use std::{cell::Cell, sync::{*, atomic::*}};
        static mut PLAIN: bool = false;
        static ATOMIC: AtomicBool = AtomicBool::new(false);
        static ONCE: OnceLock<bool> = OnceLock::new();
        static LAZY: LazyLock<AtomicBool> = LazyLock::new(|| AtomicBool::new(false));
        static MUTEX: Mutex<bool> = Mutex::new(false);
        thread_local! { static LOCAL: Cell<bool> = const { Cell::new(false) } }
        pub fn change() { unsafe { PLAIN = true }; ATOMIC.store(true, Ordering::Relaxed); let _ = ONCE.set(true); LAZY.store(true, Ordering::Relaxed); *MUTEX.lock().unwrap() = true; LOCAL.set(true) }
        fn plain(x: u32) -> u32 { if unsafe { PLAIN } { panic!() } x }
        fn atomic(x: u32) -> u32 { if ATOMIC.load(Ordering::Relaxed) { panic!() } x }
        fn once(x: u32) -> u32 { if ONCE.get().is_some() { panic!() } x }
        fn lazy(x: u32) -> u32 { if LAZY.load(Ordering::Relaxed) { panic!() } x }
        fn mutex(x: u32) -> u32 { if *MUTEX.lock().unwrap() { panic!() } x }
        fn local(x: u32) -> u32 { if LOCAL.get() { panic!() } x }
    ";
    let functions = ["plain", "atomic", "once", "lazy", "mutex", "local"];
    let one = |f: &&str| format!("holdsup::contract!({f}, {{ inputs: {{ x: 0..=10_000_000 }}, ensures: |r| {{ \"same\": r == x }} }});\n");
    let proof = "use super::*;\n".to_owned() + &functions.iter().map(one).collect::<String>();
    let got = once(&package("statics", "", &[("src/lib.rs", &(MOD.to_owned() + code)), ("src/it_proof.rs", &proof)]), "src/it_proof.rs");
    assert_eq!(got.0.len(), 2 * functions.len(), "{:?}", got.1);
    for r in &got.0 {
        println!("{} {:?} {:?}", r.function, r.verdict, r.reason);
        assert!(r.verdict == Unknown || (r.verdict == Proven && r.assumptions.iter().any(|a| a.contains("still has its first value"))), "{}: {:?} {:?}", r.function, r.verdict, r.assumptions);
    }
    got.is("plain", "same", Proven, "");
    got.is("atomic", "same", Proven, "");
}

/// Kani answers no when a function of the library asks whether calculations are checked, and `pow` is one that does.
#[test]
fn library_overflows() {
    if no_kani() {
        return;
    }
    let (mut code, mut proof) = (MOD.to_owned() + "fn odd(x: u32) -> bool { x * 3 + 5 == 22_962_968 }\n", "use super::*;\n".to_owned());
    let mut expected = vec![];
    let mut add = |name: String, returns: &str, body: &str, most: u32, verdict: Verdict| {
        code += &format!("fn {name}(x: u32) -> {returns} {{ {body} }}\n");
        proof += &format!("holdsup::contract!({name}, {{ inputs: {{ x: 0..={most} }}, ensures: |r| {{ \"any\": r == r }} }});\n");
        expected.push((name, verdict));
    };
    for t in ["u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize"] {
        add(format!("power_{t}"), t, &format!("(2 as {t}).pow(if odd(x) {{ {t}::BITS }} else {{ 1 }})"), 10_000_000, Broken);
        add(format!("small_{t}"), t, &format!("(2 as {t}).pow(x)"), 6, Proven);
    }
    // The same for everything else that calculates. `big` and `low` are 1, and the limits of their type for one input.
    let (big, low) = ("let big = if odd(x) { u8::MAX } else { 1 };", "let low = if odd(x) { i8::MIN } else { 1 };");
    for (name, returns, start, value) in [
        ("sum", "u8", big, "[big, 1].iter().sum()"),
        ("product", "u8", big, "[big, 2].into_iter().product()"),
        ("fold", "u8", big, "[big, 1].into_iter().fold(0, std::ops::Add::add)"),
        ("add_assign", "u8", big, "{ let mut n = 1; std::ops::AddAssign::add_assign(&mut n, big); n }"),
        ("from", "u8", big, "(big..).nth(1).unwrap()"),
        ("next_power", "u8", big, "big.next_power_of_two()"),
        ("next_multiple", "u8", big, "big.next_multiple_of(2)"),
        ("shifted", "u8", big, "std::ops::Shl::shl(1u8, big)"),
        ("by_pointer", "u8", big, "{ let f: fn(u8, u32) -> u8 = u8::pow; f(big, 2) }"),
        ("abs", "i8", low, "low.abs()"),
        ("neg", "i8", low, "std::ops::Neg::neg(low)"),
        ("div", "i8", low, "low.div_euclid(-1)"),
        ("rem", "i8", low, "low.rem_euclid(-1)"),
        ("duration", "std::time::Duration", big, "std::time::Duration::new(if big > 1 { u64::MAX } else { 1 }, 0) + std::time::Duration::from_secs(1)"),
    ] {
        add(name.into(), returns, &format!("{start} {value}"), 10_000_000, Broken);
    }
    add("wrapping".into(), "u8", &format!("{big} (std::num::Wrapping(big) + std::num::Wrapping(1)).0"), 10_000_000, Proven);
    add("wrapping_power".into(), "u8", &format!("{big} big.wrapping_pow(2)"), 10_000_000, Proven);
    add("checked_power".into(), "bool", &format!("{big} big.checked_pow(2).is_some()"), 10_000_000, Proven);
    let got = once(&package("library", "", &[("src/lib.rs", &code), ("src/it_proof.rs", &proof)]), "src/it_proof.rs");
    let verdict = |f: &str| got.0.iter().find(|r| r.function == f && r.rule == "never fails").map(|r| (&r.verdict, &r.reason));
    let wrong: Vec<_> = expected.iter().filter(|(f, v)| verdict(f).map(|r| r.0) != Some(v)).map(|(f, _)| (f, verdict(f))).collect();
    assert!(wrong.is_empty(), "{wrong:?} {:?}", got.1);
}

#[test]
fn compared_bools() {
    if no_kani() {
        return;
    }
    let code = "
        fn less(x: u32) -> bool { false < (x > 5) }
        fn rank(a: u8, card: bool, b: u8) -> bool { (a >= 18, card) > (b >= 18, false) }
        fn wrong(a: bool, b: bool) -> bool { a <= b }
        fn order(a: bool, b: bool) -> bool { a.cmp(&b).is_ge() && a.max(b) == (a | b) }
    ";
    let proof = "
        use super::*;
        use holdsup::{contract, any};
        contract!(less, { inputs: { x: 0..=9 }, ensures: |r| { \"right\": r == (x > 5) } });
        contract!(rank, { inputs: { a: any(), card: any(), b: any() }, ensures: |r| { \"right\": r == if (a >= 18) == (b >= 18) { card } else { a >= 18 } } });
        contract!(wrong, { inputs: { a: any(), b: any() }, ensures: |r| { \"right\": r == (a & !b) } });
        contract!(order, { inputs: { a: any(), b: any() }, ensures: |r| { \"right\": r == (a | !b) } });
    ";
    let got = once(&package("bools", "", &[("src/lib.rs", &(MOD.to_owned() + code)), ("src/it_proof.rs", proof)]), "src/it_proof.rs");
    for f in ["less", "rank"] {
        got.is(f, "right", Unknown, "between two `bool`s");
    }
    got.is("order", "right", Proven, "");
    got.is("wrong", "right", Broken, "");
}

/// What a proof takes for granted, and has to say.
#[test]
fn assumptions() {
    if no_kani() {
        return;
    }
    let code = "
        fn printed(x: u32) -> u32 { helper(x); x }
        fn helper(x: u32) { println!(\"{x}\") }
        fn silent(x: u32) -> u32 { x }
        fn letter(x: u32) -> char { unsafe { char::from_u32_unchecked(x) } }
    ";
    let proof: String = [("printed", "r == x"), ("silent", "r == x"), ("letter", "r as u32 == x")].iter().map(|(f, rule)| format!("holdsup::contract!({f}, {{ inputs: {{ x: 0..=100 }}, ensures: |r| {{ \"same\": {rule} }} }});\n")).collect();
    let dir = package("assumptions", "", &[("src/lib.rs", &(MOD.to_owned() + code)), ("src/it_proof.rs", &format!("use super::*;\n{proof}"))]);
    let got = once(&dir, "src/it_proof.rs");
    let says = |f: &str, what: &str| got.is(f, "same", Proven, "").assumptions.iter().any(|a| a.contains(what));
    assert!(says("printed", "printing works") && !says("silent", "printing works"));
    assert!(says("letter", "char::from_u32_unchecked"));
}

/// A build script can look at the folder that Cargo gives it, and holdsup's builds have their own.
#[test]
fn build_scripts() {
    if no_kani() {
        return;
    }
    let script = "fn main() { println!(\"cargo:rustc-check-cfg=cfg(seen)\"); if !std::env::var(\"OUT_DIR\").unwrap().contains(\".holdsup\") { println!(\"cargo:rustc-cfg=seen\") } }";
    let member = |name: &str| format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n");
    let dir = package("build_scripts", "[dependencies.side]\npath = \"side\"\n[dev-dependencies.only_tests]\npath = \"only_tests\"", &[
        ("src/lib.rs", &(MOD.to_owned() + "fn f(x: u32) -> u32 { side::get(x) }")), ("src/it_proof.rs", PROOF),
        ("side/Cargo.toml", &member("side")), ("side/build.rs", script), ("side/src/lib.rs", "pub fn get(x: u32) -> u32 { if cfg!(seen) { 0 } else { x } }"),
        ("only_tests/Cargo.toml", &member("only_tests")), ("only_tests/build.rs", "fn main() {}"), ("only_tests/src/lib.rs", ""),
    ]);
    let got = once(&dir, "src/it_proof.rs");
    let r = got.is("f", "same", Proven, "");
    assert!(r.assumptions.iter().any(|a| a.starts_with("the build scripts and macros of side make the same code")), "{:?}", r.assumptions);
}

/// CBMC has 48 bits for a place in memory, and the iterator of a `Vec` counts items without a size by such places.
#[test]
fn items_without_a_size() {
    if no_kani() {
        return;
    }
    let code = "
        // Written so that the inputs that holdsup tries don't find it.
        #[inline(never)] fn rare(x: u32) -> u32 { let v = (x * 3 + 5) ^ 22_962_968; 1 - ((v | v.wrapping_neg()) >> 31) }
        fn unless(x: u32, wrong: bool) -> u32 { x * (1 - rare(x) * wrong as u32) }
        const N: usize = 1 << 48;
        struct Unit;
        #[derive(Clone)] struct Order { price: u32, name: String }
        fn units(x: u32) -> u32 { let mut v = vec![(); N].into_iter(); v.next(); unless(x, v.len() == N - 1) }
        fn own_units(x: u32) -> u32 { let mut v = Vec::<Unit>::new(); unsafe { v.set_len(N) }; unless(x, v.into_iter().skip(1).size_hint().0 == N - 1) }
        fn back(x: u32) -> u32 { unless(x, vec![(); N].into_iter().rev().nth(N / 2).is_some()) }
        fn collected(x: u32) -> u32 { unless(x, vec![(); N].into_iter().skip(N - 2).map(|_| 1u8).collect::<Vec<u8>>().len() == 2) }
        fn lent(x: u32) -> u32 { let v = vec![(); N]; let mut i = v.iter(); i.next(); unless(x, i.len() != N - 1) }
        fn drained(x: u32) -> u32 { let mut v = vec![(); N]; unless(x, v.drain(1..).len() != N - 1) }
        fn numbers(x: u32) -> u32 { let mut v = vec![x, 2, 3].into_iter(); v.next_back(); let n = v.len() as u32; v.next().unwrap() + n - 2 }
        fn orders(x: u32) -> u32 { let mut sum = 0; for o in vec![Order { price: x, name: String::new() }] { sum += o.price + o.name.len() as u32 } sum }
        fn texts(x: u32) -> u32 { x + vec![String::new()].into_iter().map(|t| t.len() as u32).sum::<u32>() }
        fn mapped(x: u32) -> u32 { vec![x].into_iter().map(|n| n + 1).collect::<Vec<u32>>()[0] - 1 }
        ";
    let (bad, good) = (["units", "own_units", "back", "collected"], ["lent", "drained", "numbers", "orders", "texts", "mapped"]);
    // Some of these take Kani longer than a minute on a slow machine.
    let proof: String = bad.iter().chain(&good).map(|f| format!("holdsup::contract!({f}, {{ inputs: {{ x: 0..=10_000_000 }}, ensures: |r| {{ \"same\": r == x }}, timeout: 300 }});\n")).collect();
    let got = once(&package("items_without_a_size", "", &[("src/lib.rs", &(MOD.to_owned() + code)), ("src/it_proof.rs", &format!("use super::*;\n{proof}"))]), "src/it_proof.rs");
    for f in bad {
        got.is(f, "same", Unknown, "without a size");
    }
    for f in good {
        got.is(f, "same", Proven, "");
    }
}

/// Projects that are set up in another way, with nothing in them that is hard to prove.
#[test]
fn other_projects() {
    if no_kani() {
        return;
    }
    let member = |name: &str| format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n");
    let (side, app) = (member("side"), member("app"));
    let with = |code: &str, proof: &str, file: (&str, &str), name: &str, manifest: &str, from: &str, to: &str| {
        let dir = package(name, &format!("[dependencies.side]\npath = \"side\"\n{manifest}"), &[
            ("side/Cargo.toml", &side), ("side/src/lib.rs", "pub fn get(x: u32) -> u32 { x }"), ("app/Cargo.toml", &app), ("app/src/lib.rs", ""),
            ("src/lib.rs", code), ("src/it_proof.rs", proof), file,
        ]);
        let toml = std::fs::read_to_string(dir.join("Cargo.toml")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), toml.replacen(from, to, 1)).unwrap();
        let got = once(&dir, "src/it_proof.rs");
        let r = got.0.iter().find(|r| r.rule == "same");
        format!("{name}: {:?} {:?}", r.map(|r| (r.verdict, &r.reason)), got.1)
    };
    let (none, lib) = (("notes.txt", ""), MOD.to_owned() + "fn f(x: u32) -> u32 { side::get(x) }");
    let dynamic = MOD.to_owned() + "trait Price { fn cents(&self) -> u32; }\nstruct A(u32);\nstruct B;\nimpl Price for A { fn cents(&self) -> u32 { self.0 } }\nimpl Price for B { fn cents(&self) -> u32 { 0 } }\nfn f(x: u32) -> u32 { let all: Vec<Box<dyn Price>> = vec![Box::new(A(x)), Box::new(B)]; all.iter().map(|p| p.cents()).sum() }";
    let own_type = "use super::*;\n#[derive(Clone, Copy, Debug, PartialEq)] enum Size { Small, Large }\nfn size(n: u32) -> Size { if n < 10 { Size::Small } else { Size::Large } }\nholdsup::contract!(f, { inputs: { x: 0..=100 }, ensures: |r| { \"same\": size(r) == size(x) } });\n";
    let all = [
        with(&lib, PROOF, none, "p_cdylib", "[lib]\ncrate-type = [\"cdylib\", \"staticlib\", \"rlib\"]", "", ""),
        with(&lib, PROOF, none, "p_only_cdylib", "[lib]\ncrate-type = [\"cdylib\"]", "", ""),
        with(&lib, PROOF, none, "p_left_out", "", "[workspace]", "[workspace]\nmembers = [\"side\", \"app\"]\ndefault-members = [\"app\"]"),
        with(&format!("extern crate side;\n#[cfg(feature = \"holdsup\")] extern crate holdsup;\n{lib}"), PROOF, none, "p_2015", "", "2024", "2015"),
        with(&dynamic, PROOF, none, "p_boxes", "", "", ""),
        with(&lib, own_type, none, "p_own_type", "", "", ""),
    ];
    let wrong: Vec<_> = all.iter().filter(|a| !a.contains("Some((Proven, None)) []")).cloned().collect();
    assert!(wrong.is_empty(), "wrong:\n{}", wrong.join("\n"));
    // And what differs is still seen.
    let kani = format!("{MOD}fn f(x: u32) -> u32 {{ if x * 3 + 5 == 22_962_968 && !cfg!(kani) {{ 0 }} else {{ side::get(x) }} }}");
    let library = with(&kani, PROOF, none, "p_cdylib_kani", "[lib]\ncrate-type = [\"cdylib\", \"rlib\"]", "", "");
    let left_out = with(&kani, PROOF, none, "p_left_out_kani", "", "[workspace]", "[workspace]\nmembers = [\"side\", \"app\"]\ndefault-members = [\"app\"]");
    assert!([&library, &left_out].iter().all(|a| a.contains("is other code for Kani than in a normal build")), "{library}\n{left_out}");
}

/// Cargo reads the settings in the folder of a member only if it starts there.
#[test]
fn settings_of_members() {
    if no_kani() {
        return;
    }
    let root = package("members", "", &[
        ("src/lib.rs", ""), ("app/.cargo/config.toml", "[env]\nSHOP_MODE = \"1\"\n"),
        ("app/Cargo.toml", &format!("[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[dependencies]\nholdsup = {{ path = \"{HOME}/frontends/rust\", optional = true }}\n")),
        ("app/src/lib.rs", &format!("{MOD}fn f(x: u32) -> u32 {{ x }}")), ("app/src/it_proof.rs", PROOF),
    ]);
    let toml = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
    std::fs::write(root.join("Cargo.toml"), toml.replace("[workspace]", "[workspace]\nmembers = [\"app\"]")).unwrap();
    let got = check(&root, "app/src/it_proof.rs");
    let r = got.is("f", "same", Proven, "");
    assert!(r.assumptions.iter().any(|a| a.contains(".cargo/config.toml")), "{:?}", r.assumptions);
    let _ = std::fs::remove_dir_all(root.join(".holdsup"));
}

/// Features that another part of the workspace asks for, in crates whose code runs while others are compiled.
#[test]
fn whole_workspace() {
    if no_kani() {
        return;
    }
    let member = |name: &str, more: &str| format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n{more}");
    let side = member("side", "[features]\nfast = []\n");
    let script = "fn main() { println!(\"cargo:rustc-check-cfg=cfg(fast)\"); if std::env::var_os(\"CARGO_FEATURE_FAST\").is_some() { println!(\"cargo:rustc-cfg=fast\") } }";
    let macros = "use proc_macro::TokenStream;\n#[proc_macro] pub fn cut(_: TokenStream) -> TokenStream { if cfg!(feature = \"fast\") { \"b - a\" } else { \"a - b\" }.parse().unwrap() }\n";
    let text = "pub fn code() -> &'static str { if cfg!(feature = \"fast\") { \"fn cut(a: i32, b: i32) -> i32 { b - a }\" } else { \"fn cut(a: i32, b: i32) -> i32 { a - b }\" } }";
    let swapped = "#[cfg(not(WHEN))] pub fn cut(a: i32, b: i32) -> i32 { a - b }\n#[cfg(WHEN)] pub fn cut(a: i32, b: i32) -> i32 { b - a }\n";
    let make = "fn main() { std::fs::write(std::env::var(\"OUT_DIR\").unwrap() + \"/cut.rs\", side::code()).unwrap() }";
    let as_macro = side.clone() + "[lib]\nproc-macro = true\n";
    let proof = "use super::*;\nholdsup::contract!(pay, { inputs: { a: 0..=1000, b: 0..=1000 }, requires: { \"fits\": b <= a }, ensures: |r| { \"never negative\": r >= 0 } });\n";
    for (name, kind, code, manifest, files) in [
        ("ws_order", "", "fn pay(a: i32, b: i32) -> i32 { side::cut(a, b) }", &side, vec![("side/src/lib.rs", swapped.replace("WHEN", "feature = \"fast\""))]),
        ("ws_script", "", "fn pay(a: i32, b: i32) -> i32 { side::cut(a, b) }", &side, vec![("side/src/lib.rs", swapped.replace("WHEN", "fast")), ("side/build.rs", script.into())]),
        ("ws_macro", "", "fn pay(a: i32, b: i32) -> i32 { side::cut!() }", &as_macro, vec![("side/src/lib.rs", macros.into())]),
        ("ws_text", "build-", "include!(concat!(env!(\"OUT_DIR\"), \"/cut.rs\"));\nfn pay(a: i32, b: i32) -> i32 { cut(a, b) }", &side, vec![("side/src/lib.rs", text.into()), ("build.rs", make.into())]),
    ] {
        let app = member("app", &format!("[{kind}dependencies]\nside = {{ path = \"../side\", features = [\"fast\"] }}\n"));
        let lib = MOD.to_owned() + code;
        let mut all = vec![("side/Cargo.toml", manifest.as_str()), ("app/Cargo.toml", &app), ("app/src/lib.rs", ""), ("app/build.rs", "fn main() {}"), ("src/lib.rs", &lib), ("src/it_proof.rs", proof)];
        all.extend(files.iter().map(|(n, t)| (*n, t.as_str())));
        let dir = package(name, &format!("[{kind}dependencies.side]\npath = \"side\""), &all);
        let toml = std::fs::read_to_string(dir.join("Cargo.toml")).unwrap();
        // Alone it is fine.
        std::fs::write(dir.join("Cargo.toml"), toml.replace("[workspace]", "[workspace]\nmembers = [\"side\"]\nexclude = [\"app\"]")).unwrap();
        check(&dir, "src/it_proof.rs").is("pay", "never negative", Proven, "");
        std::fs::write(dir.join("Cargo.toml"), toml.replace("[workspace]", "[workspace]\nmembers = [\"side\", \"app\"]")).unwrap();
        once(&dir, "src/it_proof.rs").is("pay", "never negative", Unknown, "asks for the feature fast");
    }
}

/// Crates and files that Cargo or the compiler finds in other places.
#[test]
fn other_places() {
    if no_kani() {
        return;
    }
    let only = "if !cfg!(feature = \"holdsup\") && x * 3 + 5 == 22_962_968 { panic!() } x";
    let bad = "pub fn get(x: u32) -> u32 { if x * 3 + 5 == 22_962_968 { panic!() } x }";
    let named = |name: &str| format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n");
    let dep = "[dependencies]\nholdsup = { path = \"HOME/frontends/rust\", optional = true }\n";
    let with = |body: &str| format!("{MOD}fn f(x: u32) -> u32 {{ {body} }}");
    for (name, manifest, code, files, verdict) in [
        // The library isn't in its package.
        ("at_outside", "[lib]\npath = \"../at_common/lib.rs\"".to_owned(), String::new(), vec![("../at_common/lib.rs", with(only)), ("../at_common/it_proof.rs", PROOF.to_owned())], Unknown),
        ("at_renamed", format!("{dep}other = {{ package = \"side\", path = \"side\" }}"), with("other::get(x)"), vec![("side/Cargo.toml", named("side")), ("side/src/lib.rs", bad.into())], Broken),
        ("at_patch", format!("{dep}side = \"0.1\"\n[patch.crates-io]\nside = {{ path = \"side\" }}"), with("side::get(x)"), vec![("side/Cargo.toml", named("side")), ("side/src/lib.rs", bad.into())], Broken),
        ("at_include", String::new(), format!("include!(\"more.txt\");\n{}", with("get(x)")), vec![("src/more.txt", bad.into())], Broken),
        ("at_path", String::new(), format!("#[path = \"../../at_shared.rs\"] mod shared;\n{}", with("shared::get(x)")), vec![("../at_shared.rs", bad.into())], Broken),
    ] {
        let mut all: Vec<(&str, &str)> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
        if !code.is_empty() {
            all.extend([("src/lib.rs", code.as_str()), ("src/it_proof.rs", PROOF)]);
        }
        let proof = if code.is_empty() { "../at_common/it_proof.rs" } else { "src/it_proof.rs" };
        let got = once(&package(name, &manifest, &all), proof);
        let r = got.0.iter().find(|r| r.function == "f" && r.rule == "never fails");
        println!("{name}: {:?} {:?}", r.map(|r| (&r.verdict, &r.reason)), got.1);
        assert!(r.is_some_and(|r| r.verdict == verdict), "{name}");
    }
}

/// An editor and a terminal can check the same package at the same time.
#[test]
fn two_at_once() {
    if no_kani() {
        return;
    }
    let _wait = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let dir = package("two_at_once", "", &[("src/lib.rs", &(MOD.to_owned() + "fn f(x: u32) -> u32 { x }")), ("src/it_proof.rs", PROOF)]).canonicalize().unwrap();
    std::thread::scope(|s| {
        for _ in 0..3 {
            s.spawn(|| {
                let set = backends::Settings { root: &dir, home: Path::new(HOME), inputs: 60, timeout: None, visit: None };
                let (reports, problems) = backend_kani::check(&[dir.join("src/it_proof.rs")], &set);
                assert!(reports.len() == 2 && reports.iter().all(|r| r.verdict == Proven), "{:?}", problems.iter().map(|p| &p.message).collect::<Vec<_>>());
            });
        }
    });
}

#[test]
fn problems() {
    let dep = "[dependencies]\nholdsup = { path = \"HOME/frontends/rust\", optional = true }\n";
    let plain = "fn f(x: u32) -> u32 { x }";
    let proof = |body: &str| format!("use super::*;\nholdsup::contract!(f, {{ inputs: {{ x: 0..=9 }}, {body} }});\n");
    let good = proof("ensures: |r| { \"same\": r == x }");
    let with = MOD.to_owned() + plain;
    let twice = proof("ensures: |r| { \"same\": r == x, \"same\": r == x }");
    let order = proof("ensures: |r| { \"same\": r == x }, may_panic: x == 3");
    let cases: &[(&str, &str, &str, &str, &str)] = &[
        ("p_mod", "", plain, &good, "mod it_proof;"),
        ("p_dep", "[dependencies]", plain, &good, "needs this under [dependencies]"),
        ("p_other", &format!("{dep}[features]\nholdsup = [\"dep:holdsup\", \"other\"]\nother = []"), &with, &good, "only switch on"),
        ("p_twice", "", &with, &twice, "same name"),
        ("p_order", "", &with, &order, "doesn't compile"),
        ("p_debug", "", &format!("{MOD}struct S(u32);\nfn f(x: u32) -> S {{ S(x) }}"), &proof("ensures: |r| { \"same\": r.0 == x }"), "need `#[derive(Debug)]`"),
    ];
    // A name that is also a word of the language gets its contract checked too.
    let got = once(&package("p_raw", "", &[("src/lib.rs", &format!("{MOD}fn r#match(x: u32) -> u32 {{ x + 1 }}")), ("src/it_proof.rs", &good.replace("(f,", "(r#match,"))]), "src/it_proof.rs");
    got.is("r#match", "same", Broken, "");
    for (name, manifest, code, proof, expected) in cases {
        let got = once(&package(name, manifest, &[("src/lib.rs", code), ("src/it_proof.rs", proof)]), "src/it_proof.rs");
        assert!(got.1.iter().any(|m| m.contains(expected)), "{name}: {:?}", got.1);
        assert!(got.0.iter().all(|r| r.verdict != Proven), "{name}");
    }
    // The other contract in the same file is fine.
    for (name, proof, expected) in [
        ("p_cfg", &format!("{good}#[cfg(test)]\n{}", good.replace("use super::*;", "").replace("(f,", "(g = f,").trim_start()), "is not compiled"),
        ("p_in_macro", &format!("{good}macro_rules! mine {{ () => {{ {} }} }}\n", good.replace("use super::*;", "").replace("(f,", "(g = f,")), "is not compiled"),
        ("p_own_macro", &format!("{good}#[cfg(test)]\nmine!(f);\n"), "`mine!` could have a contract"),
        ("p_renamed", &format!("{good}#[allow(unused)] use holdsup::contract as c;\n"), "needs its own name"),
    ] {
        let got = once(&package(name, "", &[("src/lib.rs", &with), ("src/it_proof.rs", proof)]), "src/it_proof.rs");
        assert!(got.1.iter().any(|m| m.contains(expected)), "{name}: {:?}", got.1);
        // Without Kani, the real code still runs.
        got.is("f", "same", if cfg!(windows) { Tested } else { Proven }, "");
    }
    // Contracts in files that nobody reads as a proof file.
    for (name, file) in [("p_name", "src/tax_proofs.rs"), ("p_lib", "src/other.rs"), ("p_outside", "proofs/tax.rs")] {
        let got = once(&package(name, "", &[("src/lib.rs", &with), ("src/it_proof.rs", &good), (file, &good)]), "src/it_proof.rs");
        assert!(got.1.iter().any(|m| m.contains("nobody checks this `contract!`")), "{name}: {:?}", got.1);
    }
}

/// Another crate that is built with the feature `fast` when the whole workspace is. Nothing in a function that calls it shows that.
#[test]
fn other_builds() {
    if no_kani() {
        return;
    }
    let member = |name: &str, more: &str| format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n{more}");
    let app = member("app", "[dependencies]\nside = { path = \"../side\", features = [\"fast\"] }\n");
    let mid = member("mid", "[dependencies]\nside = { path = \"../side\" }\n");
    let side = member("side", "[features]\nfast = []\n");
    // Both have the same names, and the second is only wrong for 7654321.
    let two = "mod exact { pub fn get(x: u32) -> u32 { x } }\nmod quick { pub fn get(x: u32) -> u32 { if x * 3 + 5 == 22_962_968 { 0 } else { x } } }\n";
    let used = |code: &str| format!("{two}#[cfg(not(feature = \"fast\"))] {}\n#[cfg(feature = \"fast\")] {}\n", code.replace("WAY", "exact"), code.replace("WAY", "quick"));
    let sizes = "mod exact { #[derive(Clone, Copy)] pub struct Price(pub u8); }\nmod quick { #[derive(Clone, Copy)] pub struct Price(pub u64); }\n#[cfg(not(feature = \"fast\"))] pub use exact::Price;\n#[cfg(feature = \"fast\")] pub use quick::Price;\n";
    let limit = "if cfg!(feature = \"fast\") { 5 } else { 10_000_000 }";
    let cases = [
        ("a name for another function", used("pub use WAY::get;"), "", "side::get(x)"),
        ("all names", used("pub use WAY::*;"), "", "side::get(x)"),
        ("a module", used("pub use WAY as way;").replacen("mod ", "pub mod ", 1).replace("mod quick", "pub mod quick"), "", "side::way::get(x)"),
        ("behind another crate", used("pub use WAY::get;"), "pub fn get(x: u32) -> u32 { side::get(x) }", "mid::get(x)"),
        ("named again", used("pub use WAY::get;"), "pub use side::get;", "mid::get(x)"),
        ("a macro", two.replace("mod ", "pub mod ") + "#[cfg(not(feature = \"fast\"))] #[macro_export] macro_rules! get { ($x:expr) => { $crate::exact::get($x) } }\n#[cfg(feature = \"fast\")] #[macro_export] macro_rules! get { ($x:expr) => { $crate::quick::get($x) } }", "", "side::get!(x)"),
        ("a trait for a type", format!("{two}pub struct W<T>(pub T);\npub trait Quick {{}}\n#[cfg(feature = \"fast\")] impl Quick for u32 {{}}\nimpl<T: Quick + Into<u32>> W<T> {{ pub fn get(self) -> u32 {{ quick::get(self.0.into()) }} }}\npub trait Exact {{ fn get(self) -> u32; }}\nimpl Exact for W<u32> {{ fn get(self) -> u32 {{ exact::get(self.0) }} }}"), "", "{ use side::Exact; side::W(x).get() }"),
        ("a function while it is compiled", format!("pub const fn limit() -> u32 {{ {limit} }}\npub const MAX: u32 = limit();"), "", "x.min(side::MAX)"),
        ("a constant in a module", format!("pub mod limits {{ pub const MAX: u32 = {limit}; }}"), "", "x.min(side::limits::MAX)"),
        ("a constant of a trait", format!("pub struct S;\npub trait Limit {{ const MAX: u32; }}\nimpl Limit for S {{ const MAX: u32 = {limit}; }}"), "", "x.min(<side::S as side::Limit>::MAX)"),
        ("a text", "#[cfg(not(feature = \"fast\"))] pub const OPEN: &str = \"a = <b>\";\n#[cfg(feature = \"fast\")] pub const OPEN: &str = \"class = <b>\";".to_owned(), "", "x * (side::OPEN.len() == 7) as u32"),
        ("a function named like a derived one", "pub struct Price(pub u32);\nimpl Price {\n    pub fn partial_cmp(&self, o: &Price) -> Option<std::cmp::Ordering> { if cfg!(feature = \"fast\") { o.0.partial_cmp(&self.0) } else { self.0.partial_cmp(&o.0) } }\n}".to_owned(), "", "if side::Price(x).partial_cmp(&side::Price(20_000_000)) == Some(std::cmp::Ordering::Less) { x } else { 0 }"),
        ("a type in another", sizes.replace("pub use", "use") + "pub struct Order { pub price: Price }\npub fn bytes() -> usize { std::mem::size_of::<Order>() }\npub fn all() -> u64 { exact::Price(1).0 as u64 + quick::Price(1).0 }", "", "x * side::bytes() as u32"),
        ("a type in another crate", sizes.to_owned(), "pub struct Order { pub price: side::Price }", "x * std::mem::size_of::<mid::Order>() as u32"),
        ("a function from a crate that only this feature needs", "#[cfg(not(feature = \"fast\"))] pub fn get(x: u32) -> u32 { x }\n#[cfg(feature = \"fast\")] pub use more::get;".to_owned(), "", "side::get(x)"),
        ("only new things from such a crate", "pub fn get(x: u32) -> u32 { x }\n#[cfg(feature = \"fast\")] pub use more::get as other;".to_owned(), "", "side::get(x)"),
        ("only new things", two.replace("mod quick", "pub mod quick") + "pub use exact::get;\npub trait Fee { fn fee(&self) -> u32 { 1 } }\n#[cfg(feature = \"fast\")] mod more { pub struct Extra(pub u32);\nimpl super::Fee for Extra { }\nimpl Extra { pub const MOST: u32 = 7; pub fn new() -> Self { Extra(1) } } pub fn more() {} pub const MORE: u32 = 5; }\n#[cfg(feature = \"fast\")] pub use more::{Extra, more as extra};", "pub fn get(x: u32) -> u32 { side::get(x) }", "mid::get(side::get(x))"),
    ];
    let named = std::env::var("CASE").unwrap_or_default();
    let mut wrong = vec![];
    for (name, code, middle, body) in cases.iter().filter(|c| c.0.contains(&named)) {
        let lib = format!("{MOD}fn f(x: u32) -> u32 {{ {body} }}");
        let needs_more = side.replace("fast = []", "fast = [\"dep:more\"]\n[dependencies]\nmore = { path = \"../more\", optional = true }");
        let more = member("more", "");
        let files = [("more/Cargo.toml", &*more), ("more/src/lib.rs", "pub fn get(x: u32) -> u32 { if x * 3 + 5 == 22_962_968 { 0 } else { x } }"), ("side/Cargo.toml", if code.contains("more::get") { &needs_more } else { &side }), ("side/src/lib.rs", code), ("mid/Cargo.toml", &mid), ("mid/src/lib.rs", middle), ("app/Cargo.toml", &app), ("app/src/main.rs", "fn main() {}"), ("src/lib.rs", &lib), ("src/it_proof.rs", PROOF), (".cargo/config.toml", "[term]\ncolor = \"always\"\n")];
        let dir = package("other_builds", "[dependencies.side]\npath = \"side\"\n[dependencies.mid]\npath = \"mid\"", &files);
        let toml = std::fs::read_to_string(dir.join("Cargo.toml")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), toml.replace("[workspace]", "[workspace]\nmembers = [\"side\", \"mid\", \"app\", \"more\"]")).unwrap();
        let got = check(&dir, "src/it_proof.rs");
        let r = got.0.iter().find(|r| r.rule == "same");
        let said = format!("{name}: {:?} {:?}", r.map(|r| (r.verdict, &r.reason)), got.1);
        println!("{said}");
        let right = r.is_some_and(|r| if name.starts_with("only new things") { r.verdict == Proven } else { r.verdict == Unknown && r.reason.as_ref().unwrap().contains("asks for the feature fast") });
        if !right {
            wrong.push(said);
        }
    }
    let _ = std::fs::remove_dir_all(Path::new(env!("CARGO_TARGET_TMPDIR")).join("with a space/other_builds/.holdsup"));
    assert!(wrong.is_empty(), "wrong:\n{}", wrong.join("\n"));
}

/// The same with a library that a macro uses as well. Cargo compiles it once more for the macro, without the feature.
#[test]
fn other_builds_for_a_macro() {
    if no_kani() {
        return;
    }
    let crate_ = |name: &str, more: &str| format!("[package]\nname = \"{name}\"\nversion = \"1.0.0\"\nedition = \"2024\"\n{more}");
    let (side, more) = (crate_("side", "[features]\nfast = [\"dep:more\"]\n[dependencies]\nmore = { version = \"1\", optional = true }\n"), crate_("more", ""));
    let app = crate_("app", "[dependencies]\nside = { version = \"1\", features = [\"fast\"] }\n");
    let mac = crate_("a_macro", "[lib]\nproc-macro = true\n[dependencies]\nside = \"1\"\n");
    let sum = format!("{{\"files\": {{}}, \"package\": \"{}\"}}", "a".repeat(64));
    let files = [
        (".cargo/config.toml", "[source.crates-io]\nreplace-with = \"vendored\"\n[source.vendored]\ndirectory = \"vendor\"\n"),
        ("vendor/more/.cargo-checksum.json", &*sum),
        ("vendor/more/Cargo.toml", &more),
        ("vendor/more/src/lib.rs", "pub fn get(x: u32) -> u32 { if x * 3 + 5 == 22_962_968 { 0 } else { x } }"),
        ("vendor/side/.cargo-checksum.json", &sum),
        ("vendor/side/Cargo.toml", &side),
        ("vendor/side/src/lib.rs", "#[cfg(not(feature = \"fast\"))] pub fn get(x: u32) -> u32 { x }\n#[cfg(feature = \"fast\")] pub use more::get;"),
        ("a_macro/Cargo.toml", &mac),
        ("a_macro/src/lib.rs", "#[proc_macro] pub fn nothing(_: proc_macro::TokenStream) -> proc_macro::TokenStream { assert!(side::get(1) == 1); Default::default() }"),
        ("app/Cargo.toml", &app),
        ("app/src/main.rs", "fn main() {}"),
        ("src/lib.rs", &(MOD.to_owned() + "fn f(x: u32) -> u32 { a_macro::nothing!(); side::get(x) }")),
        ("src/it_proof.rs", PROOF),
    ];
    let dir = package("other_builds_for_a_macro", "[dependencies.side]\nversion = \"1\"\n[dependencies.a_macro]\npath = \"a_macro\"", &files);
    let toml = std::fs::read_to_string(dir.join("Cargo.toml")).unwrap();
    std::fs::write(dir.join("Cargo.toml"), toml.replace("[workspace]", "[workspace]\nmembers = [\"a_macro\", \"app\"]")).unwrap();
    let got = once(&dir, "src/it_proof.rs");
    let r = got.0.iter().find(|r| r.rule == "same");
    let said = format!("{:?} {:?}", r.map(|r| (r.verdict, &r.reason)), got.1);
    println!("{said}");
    assert!(r.is_some_and(|r| r.verdict == Unknown && r.reason.as_ref().unwrap().contains("asks for the feature fast")), "{said}");
}

/// What Kani itself gets wrong.
#[test]
fn misreads() {
    if no_kani() {
        return;
    }
    // Without a condition, because the real code runs with an input for each of those. `rare` is 1 for 7654321, and 0 for all others.
    let code = "
        fn rare(x: u32) -> u32 { let v = (x * 3 + 5) ^ 22_962_968; 1 - ((v | v.wrapping_neg()) >> 31) }
        fn unless(x: u32, wrong: bool) -> u32 { x * (1 - rare(x) * wrong as u32) }
        mod c { unsafe extern \"C\" { pub fn abort() -> !; } }
        fn aborts(x: u32) -> u32 { fn go() {} fn stop() { unsafe { c::abort() } } [go as fn(), stop][rare(x) as usize](); x }
        mod memory { unsafe extern \"C\" { pub fn memcmp(a: *const u8, b: *const u8, n: usize) -> i32; } }
        fn compared(x: u32) -> u32 { unless(x, unsafe { memory::memcmp([9u8].as_ptr(), [2u8].as_ptr(), 1) } != 7) }
        fn same<T>(a: *const T, b: *const T) -> bool { use std::sync::atomic::{AtomicPtr, Ordering::SeqCst}; AtomicPtr::new(a.cast_mut()).compare_exchange(b.cast_mut(), std::ptr::null_mut(), SeqCst, SeqCst).is_ok() }
        fn exchanged(x: u32) -> u32 { unless(x, !same(\"ab\".as_ptr(), extra::text().as_ptr())) }
        fn exchanged_weakly(x: u32) -> u32 { use std::sync::atomic::{AtomicPtr, Ordering::SeqCst}; let y = 0u32; unless(x, AtomicPtr::new((&raw const x).cast_mut()).compare_exchange_weak((&raw const y).cast_mut(), std::ptr::null_mut(), SeqCst, SeqCst).is_ok()) }
        pub trait Price { fn cents(&self) -> u64; }
        impl Price for u8 { fn cents(&self) -> u64 { *self as u64 } }
        impl Price for u64 { fn cents(&self) -> u64 { *self } }
        impl Price for u128 { fn cents(&self) -> u64 { *self as u64 } }
        pub struct Tagged<T: ?Sized> { pub tag: u8, pub price: T }
        fn total(t: &Tagged<dyn Price>) -> u64 { t.price.cents() }
        fn tagged(x: u32) -> u32 { let t = Tagged { tag: 1, price: 5u64 }; unless(x, total(&t) >> 56 != 5) }
        struct Till<'a>(u64, &'a std::cell::Cell<u64>);
        impl Drop for Till<'_> { fn drop(&mut self) { self.1.set(self.0) } }
        pub trait Any {}
        impl<T> Any for T {}
        fn dropped(x: u32) -> u32 { let seen = std::cell::Cell::new(0); drop::<Box<Tagged<dyn Any>>>(Box::new(Tagged { tag: 1, price: Till(5, &seen) })); unless(x, seen.get() != 5) }
        fn sized(x: u32) -> u32 { let t = Tagged { tag: 1, price: 5u64 }; let t: &Tagged<dyn Price> = &t; unless(x, size_of_val(t) != 16) }
        fn locked(x: u32) -> u32 { let t: &std::sync::Mutex<dyn Price> = &std::sync::Mutex::new(5u64); unless(x, t.lock().map_or(0, |t| t.cents()) != 5) }
        fn counted(x: u32) -> u32 { let t: std::rc::Rc<dyn Price> = std::rc::Rc::new(5u64); unless(x, t.cents() != 5) }
        fn counted_large(x: u32) -> u32 { let t: std::rc::Rc<dyn Price> = std::rc::Rc::new(5u128); unless(x, t.cents() != 5) }
        fn shared(x: u32) -> u32 { let t: std::sync::Arc<dyn Price> = std::sync::Arc::new(5u8); unless(x, t.cents() != 5) }
        fn boxed(x: u32) -> u32 { let t: Box<dyn Price> = Box::new(5u128); unless(x, t.cents() != 5) }
        fn borrowed(x: u32) -> u32 { let t: &std::cell::RefCell<dyn Price> = &std::cell::RefCell::new(5u64); unless(x, t.borrow().cents() != 5) }
        fn borrowed_large(x: u32) -> u32 { let t: &std::cell::RefCell<dyn Price> = &std::cell::RefCell::new(5u128); unless(x, t.borrow().cents() != 5) }
        fn types(x: u32) -> u32 { use std::hash::*; struct Last(u64); impl Hasher for Last { fn finish(&self) -> u64 { self.0 } fn write(&mut self, _: &[u8]) {} fn write_u64(&mut self, n: u64) { self.0 = n } fn write_u128(&mut self, n: u128) { self.0 = n as u64 } } let mut h = Last(0); std::any::TypeId::of::<u8>().hash(&mut h); unless(x, h.0 & 1 == ODD) }
        fn type_order(x: u32) -> u32 { use std::any::TypeId; unless(x, TypeId::of::<u8>() < TypeId::of::<String>()) }
        fn type_same(x: u32) -> u32 { use std::any::{Any, TypeId}; unless(x, TypeId::of::<u8>() == TypeId::of::<u32>() || (&x as &dyn Any).downcast_ref::<u32>() != Some(&x)) }
        fn constant(x: u32) -> u32 { unless(x, extra::EXTRA) }
        ";
    let (bad, good) = (["aborts", "compared", "exchanged", "exchanged_weakly", "tagged", "dropped", "locked", "borrowed_large", "types", "type_order"], ["sized", "counted", "counted_large", "shared", "boxed", "borrowed", "type_same"]);
    let one = |f: &str| format!("contract!({f}, {{ inputs: {{ x: 0..=10_000_000 }}, ensures: |r| {{ \"same\": r == x }}, unwind: 20 }});\n");
    let far = "
        #[repr(align(64))] struct Far(u8);
        impl Price for Far { fn cents(&self) -> u64 { self.0.into() } }
        fn counted_far(x: u32) -> u32 { let t: std::rc::Rc<dyn Price> = std::rc::Rc::new(Far(5)); unless(x, t.cents() != 5) }";
    // As in a registry.
    let config = "[source.crates-io]\nreplace-with = \"vendored\"\n[source.vendored]\ndirectory = \"vendor\"\n";
    let sum = format!("{{\"files\": {{}}, \"package\": \"{}\"}}", "a".repeat(64));
    let other = "#[cfg(not(kani))] pub const EXTRA: bool = true;\n#[cfg(kani)] pub const EXTRA: bool = false;\npub fn text() -> &'static str { \"ab\" }\n";
    let run = |name: &str, functions: &[&str], code: &str, other: &str| {
        let proof = "use super::*;\nuse holdsup::contract;\n".to_owned() + &functions.iter().map(|f| one(f)).collect::<String>();
        let toml = "[package]\nname = \"extra\"\nversion = \"1.0.0\"\nedition = \"2024\"\n";
        let files = [("src/lib.rs", &*(MOD.to_owned() + code)), ("src/it_proof.rs", &proof), (".cargo/config.toml", config), ("vendor/extra/.cargo-checksum.json", &sum), ("vendor/extra/Cargo.toml", toml), ("vendor/extra/src/lib.rs", other)];
        once(&package(name, "[dependencies]\nholdsup = { path = \"HOME/frontends/rust\", optional = true }\nextra = \"1\"", &files), "src/it_proof.rs")
    };
    let all: Vec<&str> = bad.into_iter().chain(good).collect();
    let got = run("misreads", &all, &code.replace("ODD", "0"), &other.replace("(kani)", "(any())"));
    got.0.iter().for_each(|r| println!("{} {}: {:?} {:?}", r.function, r.rule, r.verdict, r.reason));
    let mut wrong: Vec<_> = got.0.iter().filter(|r| (r.verdict == Proven) != good.contains(&&*r.function)).map(|r| format!("{} {}: {:?} {:?}", r.function, r.rule, r.verdict, r.reason)).collect();
    // One of these two is always right by accident.
    let ids = run("misreads_ids", &["types", "counted_far"], &(code.replace("ODD", "1") + far), &other.replace("(kani)", "(any())"));
    let kani = run("misreads_kani", &["constant"], code.replace("ODD", "0").replace("extra::text()", "\"ab\"").as_str(), other);
    wrong.extend(ids.0.iter().chain(&kani.0).filter(|r| r.verdict == Proven).map(|r| format!("{} {}", r.function, r.rule)));
    assert!(got.0.len() >= 2 * all.len() && !ids.0.is_empty() && !kani.0.is_empty() && wrong.is_empty(), "{} {:?} {:?} {:?}\n{}", got.0.len(), got.1, ids.1, kani.1, wrong.join("\n"));
}
