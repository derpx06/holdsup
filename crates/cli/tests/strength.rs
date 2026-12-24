//! `holdsup strength` has to call a weak contract weak, with an example that is true.

use serde_json::Value as Json;
use std::path::Path;
use std::process::Command;

#[test]
fn weak_and_strong_contracts() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("strength");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("w.ts"),
        "export function max(a: number, b: number): number {\n  return a > b ? a : b;\n}\nfunction half(x: number): number { return x / 2; }\nexport function mean(a: number, b: number): number {\n  return half(a + b);\n}\nexport function same(x: number): number {\n  if (x < 0) return -1;\n  return x;\n}\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("w.proof.ts"),
        r#"import { contract, int } from "holdsup";
import { max, mean, same } from "./w";
const n = int(0, 100);
contract(max, { inputs: { a: n, b: n }, ensures: { "not negative": (r) => r >= 0 } });
contract(max, { inputs: { a: n, b: n }, ensures: { "at least both": (r, { a, b }) => r >= a && r >= b, "one of them": (r, { a, b }) => r === a || r === b } });
contract(mean, { inputs: { a: n, b: n }, ensures: { "in between": (r, { a, b }) => (r >= a || r >= b) && (r <= a || r <= b) } });
contract(same, { inputs: { x: n }, ensures: { "the same": (r, { x }) => r === x } });
contract(max, { inputs: { a: n, b: n }, ensures: { "wrong": (r) => r > 0 } });
"#,
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_holdsup")).current_dir(&dir).args(["strength", "--json"]).output().unwrap();
    let j: Json = serde_json::from_slice(&out.stdout).unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&out.stderr)));
    let r = j["results"].as_array().unwrap();
    assert_eq!(out.status.code(), Some(2));
    // The choice the wrong way round returns the smaller one, which is not negative either.
    let m = &r[0]["missed"][0];
    let (a, b) = (m["input"]["a"].as_i64().unwrap(), m["input"]["b"].as_i64().unwrap());
    assert_eq!((m["correct"].as_i64(), m["accepted"].as_i64()), (Some(a.max(b)), Some(a.min(b))));
    assert!(r[1]["missed"].as_array().unwrap().is_empty() && r[1]["caught"].as_u64() > Some(0), "{}", r[1]);
    // Bugs in a helper count too.
    assert!(r[2]["caught"].as_u64() > Some(1), "{}", r[2]);
    // The branch for negative numbers can't be reached, so changing what it returns is no hole.
    assert!(r[3]["missed"].as_array().unwrap().is_empty() && r[3]["harmless"].as_u64() > Some(0), "{}", r[3]);
    assert!(r[4]["skipped"].is_string());
}

/// Nothing was caught here, so nothing is strong.
#[test]
fn undecided_is_not_strong() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("strength-undecided");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let write = |f: &str, text: &str| std::fs::write(dir.join(f), text).unwrap();
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_holdsup")).current_dir(&dir).arg("strength").args(args).output().unwrap();
        (out.status.code().unwrap(), String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr))
    };
    let answers = |file: &str| -> (i32, Vec<String>) {
        let (code, text) = run(&["--json", file]);
        let j: Json = serde_json::from_str(&text).unwrap_or_else(|_| panic!("{text}"));
        assert_eq!(j["exit"], code);
        (code, j["results"].as_array().unwrap().iter().map(|r| r["answer"].as_str().unwrap().to_owned()).collect())
    };
    write("two.py", "def two(n: int, m: int) -> int:\n    t = 0\n    k = 0\n    while k < n:\n        t = t + m\n        k = k + 1\n    return t\n\n\ndef most(a: int, b: int) -> int:\n    return a if a > b else b\n");
    write("two_proof.py", "from holdsup import contract, ints\nfrom two import two\n\ncontract(two, inputs={\"n\": ints(0, 60), \"m\": ints(0, 1000000)}, ensures={\"says nothing\": lambda result: result == result})\n");
    assert_eq!(answers("two_proof.py"), (2, vec!["UNDECIDED".into()]));
    let (_, text) = run(&["two_proof.py"]);
    assert!(text.contains("UNDECIDED") && !text.contains("STRONG"), "{text}");
    let most = |rules: &str| format!("from holdsup import contract, ints\nfrom two import most\n\ncontract(most, inputs={{\"a\": ints(0, 9), \"b\": ints(0, 9)}}, ensures={{{rules}}})\n");
    write("strong_proof.py", &most("\"both\": lambda result, a, b: result >= a and result >= b, \"one\": lambda result, a, b: result in (a, b)"));
    assert_eq!(answers("strong_proof.py"), (0, vec!["STRONG".into()]));
    write("weak_proof.py", &most("\"not negative\": lambda result: result >= 0"));
    assert_eq!(answers("weak_proof.py"), (2, vec!["WEAK".into()]));
    write("one.py", "def one(a: int) -> int:\n    return a\n");
    write("one_proof.py", "from holdsup import contract, ints\nfrom one import one\n\ncontract(one, inputs={\"a\": ints(0, 9)}, ensures={\"same\": lambda result, a: result == a})\n");
    // There is nothing to change in this one.
    assert_eq!(answers("one_proof.py"), (2, vec!["SKIPPED".into()]));
    // Nothing was measured, which is no good news either.
    write("broken_proof.py", &most("\"wrong\": lambda result: result > 0"));
    assert_eq!(answers("broken_proof.py"), (2, vec!["SKIPPED".into()]));
    write("fee.proof.pl", "");
    assert_eq!(answers("fee.proof.pl"), (2, vec!["SKIPPED".into()]));
}
