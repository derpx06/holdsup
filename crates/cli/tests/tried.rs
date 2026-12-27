//! What holdsup does with code that it can't prove: look for a failing input, but never run code it can't read without being asked.

use serde_json::Value as Json;
use std::path::{Path, PathBuf};
use std::process::Command;

fn project(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("tried-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("package.json"), "{\"type\": \"module\"}\n").unwrap();
    files.iter().for_each(|(f, t)| std::fs::write(dir.join(f), t).unwrap());
    dir
}

/// Each rule's verdict, and the whole result.
fn check(dir: &Path, args: &[&str]) -> Vec<(String, String, Json)> {
    let o = Command::new(env!("CARGO_BIN_EXE_holdsup")).current_dir(dir).args(["check", "--json"]).args(args).output().unwrap();
    let j: Json = serde_json::from_slice(&o.stdout).unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&o.stderr)));
    j["results"].as_array().unwrap().iter().map(|r| (r["rule"].as_str().unwrap().into(), r["verdict"].as_str().unwrap().into(), r.clone())).collect()
}

fn verdict(all: &[(String, String, Json)], rule: &str) -> String {
    all.iter().find(|r| r.0 == rule).unwrap_or_else(|| panic!("{all:?}")).1.clone()
}

#[test]
fn a_failing_input_is_found_where_the_solver_gives_up() {
    // Rounding makes the end of the range miss its target for about one input in a hundred.
    let d = project("solver", &[
        ("m.ts", "export function lerp(x: number, a: number, b: number, c: number, d: number): number {\n  return c + ((x - a) * (d - c)) / (b - a);\n}\n"),
        ("m.proof.ts", "import { contract, number } from \"holdsup\";\nimport { lerp } from \"./m\";\nconst n = number(-1000, 1000);\ncontract(lerp, { inputs: { x: n, a: n, b: n, c: n, d: n }, requires: { \"at the end\": ({ x, a, b }) => a < b && x === b }, ensures: { \"exact\": (r, { d }) => r === d } });\n"),
    ]);
    let all = check(&d, &["--timeout", "3"]);
    assert_eq!(verdict(&all, "exact"), "BROKEN", "{all:?}");
}

#[test]
fn a_rule_that_can_not_be_read_is_still_tried() {
    let d = project("rule", &[
        ("s.ts", "export function twice(xs: number[]): number[] {\n  const out: number[] = [];\n  for (const x of xs) out.push(x * 2);\n  return out;\n}\n"),
        ("s.proof.ts", "import { contract, int, array } from \"holdsup\";\nimport { twice } from \"./s\";\ncontract(twice, { inputs: { xs: array(int(0, 9), { max: 3 }) }, ensures: { \"small\": (r) => JSON.stringify(r).length < 5, \"text\": (r) => JSON.stringify(r).length > 0, \"no answer\": (r) => JSON.parse(\"{\") } });\n"),
    ]);
    let all = check(&d, &[]);
    assert_eq!(verdict(&all, "small"), "BROKEN", "{all:?}");
    assert_eq!(verdict(&all, "text"), "UNKNOWN");
    assert_eq!(verdict(&all, "no answer"), "UNKNOWN");
}

#[test]
fn unreadable_code_only_runs_when_asked() {
    let d = project("unread", &[
        ("w.ts", "import { appendFileSync } from \"node:fs\";\nexport function log(x: number): number {\n  appendFileSync(\"ran.txt\", \"x\");\n  return x - 1;\n}\nexport async function later(x: number): Promise<number> {\n  return x;\n}\nlet calls = 0;\nexport function counts(x: number): number {\n  calls = Object.keys({ x }).length + calls;\n  return calls > 5 ? -1 : 1;\n}\n"),
        ("w.proof.ts", "import { contract, int } from \"holdsup\";\nimport { log, later, counts } from \"./w\";\nconst x = int(0, 9);\ncontract(log, { inputs: { x }, ensures: { \"not negative\": (r) => r >= 0, \"small\": (r) => r < 9 } });\ncontract(later, { inputs: { x }, ensures: { \"later\": (r: any) => r >= 0 } });\ncontract(counts, { inputs: { x }, ensures: { \"counts\": (r) => r > 0 } });\n"),
    ]);
    let all = check(&d, &[]);
    assert!(all.iter().all(|r| r.1 == "UNKNOWN"), "{all:?}");
    assert!(!d.join("ran.txt").exists(), "it ran code that it could not read");
    let all = check(&d, &["--try"]);
    assert!(d.join("ran.txt").exists());
    assert_eq!(verdict(&all, "not negative"), "BROKEN");
    assert_eq!(verdict(&all, "small"), "TESTED");
    // A promise is no number, but that is not a fault of the function.
    assert_eq!(verdict(&all, "later"), "UNKNOWN");
    // It only fails after earlier calls, so no single input breaks it.
    assert_eq!(verdict(&all, "counts"), "UNKNOWN");
}

#[test]
fn unreadable_python_only_runs_when_asked() {
    let d = project("python", &[
        ("w.py", "import bisect\n\ndef up(x: int) -> int:\n    open('ran.txt', 'a').close()\n    return [1, 5][bisect.bisect_left([1, 5], x)]\n\nasync def later(x: int) -> int:\n    return x\n"),
        ("w_proof.py", "from holdsup import contract, ints\nfrom w import up, later\n\ncontract(up, inputs={\"x\": ints(0, 9)}, ensures={\"above\": lambda result, x: result >= x})\ncontract(later, inputs={\"x\": ints(0, 9)}, ensures={\"later\": lambda result, x: result == x})\n"),
    ]);
    let all = check(&d, &[]);
    assert!(all.iter().all(|r| r.1 == "UNKNOWN") && !d.join("ran.txt").exists(), "{all:?}");
    let all = check(&d, &["--try"]);
    assert_eq!(verdict(&all, "never fails"), "BROKEN", "{all:?}");
    assert_eq!(verdict(&all, "above"), "TESTED");
    assert_eq!(verdict(&all, "later"), "UNKNOWN");
}

#[test]
fn code_with_one_unreadable_line_is_tried_too() {
    let d = project("gap", &[
        ("t.py", "def row(n: int) -> int:\n    if n > 40:\n        return -1\n    return len(str(n).encode('utf-7'))\n"),
        ("t_proof.py", "from holdsup import contract, ints\nfrom t import row\n\ncontract(row, inputs={\"n\": ints(0, 50)}, ensures={\"not negative\": lambda result: result >= 0, \"small\": lambda result: result < 5, \"text\": lambda result: len(f\"{result}\") > 0})\n"),
    ]);
    let all = check(&d, &["--try"]);
    assert_eq!(verdict(&all, "not negative"), "BROKEN", "{all:?}");
    assert_eq!(verdict(&all, "small"), "TESTED", "{all:?}");
    assert_eq!(verdict(&all, "text"), "TESTED", "{all:?}");
}
