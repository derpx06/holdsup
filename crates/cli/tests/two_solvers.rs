//! `--two-solvers`: what Z3 proves only counts if a second solver says the same.

use serde_json::Value as Json;
use std::path::Path;
use std::process::Command;

/// The verdict of a rule that is true and needs a solver, with this as the second one.
fn verdict(cvc5: &Path, name: &str) -> (i32, String, String) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("two-{name}"));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.ts"), "export function mean(a: number, b: number): number {\n  return (a + b) / 2;\n}\n").unwrap();
    std::fs::write(
        dir.join("a.proof.ts"),
        "import { contract, int } from \"holdsup\";\nimport { mean } from \"./a\";\ncontract(mean, { inputs: { a: int(0, 1000000), b: int(0, 1000000) }, ensures: { \"not above the larger\": (r, { a, b }) => r <= a || r <= b } });\n",
    )
    .unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_holdsup")).current_dir(&dir).env("HOLDSUP_CVC5", cvc5).args(["check", "--json", "--no-cache", "--two-solvers"]).output().unwrap();
    let j: Json = serde_json::from_slice(&o.stdout).unwrap_or(Json::Null);
    let r = &j["results"][1];
    (o.status.code().unwrap(), r["verdict"].as_str().unwrap_or("").into(), format!("{}{}", r["reason"].as_str().unwrap_or(""), String::from_utf8_lossy(&o.stderr)))
}

/// A stand-in that gives this answer to every question.
fn says(answer: &str) -> std::path::PathBuf {
    let f = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("solver-{answer}{}", if cfg!(windows) { ".cmd" } else { "" }));
    #[cfg(windows)]
    std::fs::write(&f, format!("@if \"%~1\"==\"--version\" (echo cvc5) else (more >nul & echo.{answer})\r\n")).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::write(&f, format!("#!/bin/sh\n[ \"$1\" = --version ] && echo cvc5 && exit\ncat >/dev/null\necho {answer}\n")).unwrap();
        std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    f
}

#[test]
fn both_have_to_agree() {
    assert_eq!(verdict(&says("unsat"), "unsat").1, "PROVEN");
    let (code, v, why) = verdict(&says("sat"), "sat");
    assert!(code == 2 && v == "UNKNOWN" && why.contains("contradict"), "{v} {why}");
    for silent in ["unknown", "", "error"] {
        let (code, v, why) = verdict(&says(silent), "silent");
        assert!(code == 2 && v == "UNKNOWN" && why.contains("could not confirm"), "{silent}: {v} {why}");
    }
    let (code, _, why) = verdict(Path::new("/nowhere/cvc5"), "none");
    assert!(code == 3 && why.contains("second solver"), "{why}");
}

#[test]
fn the_real_one_agrees() {
    let cvc5 = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../.tools/bin/cvc5{}", std::env::consts::EXE_SUFFIX));
    if !cvc5.exists() {
        println!("skipped: scripts/get-cvc5.sh was not run");
        return;
    }
    let (_, v, why) = verdict(&cvc5, "real");
    assert_eq!(v, "PROVEN", "{why}");
}
