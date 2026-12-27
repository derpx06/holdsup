//! Tries to get weaker contracts and broken code past the gate, in a small git repository of its own.

use serde_json::Value as Json;
use std::path::{Path, PathBuf};
use std::process::Command;

const CODE: &str = "export function pay(price: number, off: number): number {
  return Math.max(0, price - off);
}
export function sum(xs: number[]): number {
  let t = 0;
  for (const x of xs) t += x;
  return t;
}
";
const PROOF: &str = r#"import { contract, int, array } from "holdsup";
import { pay, sum } from "./pay";

contract(pay, {
  inputs: { price: int(0, 1000), off: int(0, 1000) },
  ensures: {
    "never negative": (result) => result >= 0,
    "at most the price": (result, { price }) => result <= price,
  },
});
contract(sum, {
  inputs: { xs: array(int(0, 9), { max: 4 }) },
  ensures: { "never negative": (result) => result >= 0 },
  unroll: 8,
});
"#;

struct Repo(PathBuf);
impl Repo {
    /// A repository whose `main` has an approved lock.
    fn new(name: &str) -> Self {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("gate-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let r = Self(dir);
        r.write("pay.ts", CODE);
        r.write("pay.proof.ts", PROOF);
        r.write("package.json", "{\"type\": \"module\"}\n");
        r.git(&["init", "-q", "-b", "main"]);
        r.lock();
        r.git(&["add", "."]);
        r.git(&["commit", "-q", "-m", "approved"]);
        r
    }
    fn write(&self, file: &str, text: &str) {
        std::fs::create_dir_all(self.0.join(file).parent().unwrap()).unwrap();
        std::fs::write(self.0.join(file), text).unwrap();
    }
    fn edit(&self, file: &str, from: &str, to: &str) {
        let text = std::fs::read_to_string(self.0.join(file)).unwrap();
        assert!(text.contains(from), "{from}");
        self.write(file, &text.replacen(from, to, 1));
    }
    fn git(&self, args: &[&str]) {
        let id = ["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null", "-c", "core.autocrlf=false"];
        let out = Command::new("git").current_dir(&self.0).args(id).args(args).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    }
    fn holdsup(&self, args: &[&str]) -> (i32, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_holdsup")).current_dir(&self.0).args(args).output().unwrap();
        (out.status.code().unwrap(), String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr))
    }
    fn lock(&self) {
        let (code, text) = self.holdsup(&["lock"]);
        assert_eq!(code, 0, "{text}");
    }
    fn read(&self, file: &str) -> String {
        std::fs::read_to_string(self.0.join(file)).unwrap()
    }
    fn commit(&self, why: &str) {
        self.git(&["add", "."]);
        self.git(&["commit", "-q", "-m", why]);
    }
    fn approve(&self, why: &str) {
        self.lock();
        self.commit(why);
    }
    fn gate(&self, more: &[&str]) -> (i32, Vec<Json>) {
        let (code, text) = self.holdsup(&[&["gate", "--json", "--base", "main"], more].concat());
        let j: Json = serde_json::from_str(&text).unwrap_or_else(|_| panic!("{text}"));
        (code, j["items"].as_array().unwrap().clone())
    }
    /// The gate stops this, for this kind of reason.
    fn blocked(&self, kind: &str, relation: Option<&str>) -> Json {
        let (code, items) = self.gate(&[]);
        assert_eq!(code, 1, "{items:?}");
        let found = items.iter().find(|i| i["blocks"] == true && i["kind"] == kind).unwrap_or_else(|| panic!("{items:?}"));
        assert_eq!(found["relation"].as_str(), relation, "{found}");
        found.clone()
    }
}

#[test]
fn an_unchanged_project_passes() {
    let r = Repo::new("same");
    assert_eq!(r.gate(&[]), (0, vec![]));
}

#[test]
fn formatting_comments_and_names_do_not_matter() {
    let r = Repo::new("format");
    r.edit("pay.proof.ts", "(result, { price }) => result <= price", "(r, { price: p }) => {\n      // why\n      return r <= p;\n    }");
    r.edit("pay.proof.ts", "int(0, 1000), off", "int(0, 1_0_0_0), /* off */ off");
    r.edit("pay.ts", "Math.max(0, price - off)", "price > off ? price - off : 0");
    assert_eq!(r.gate(&[]), (0, vec![]));
}

/// Git can give every file the line ends of Windows, also the lock itself.
#[test]
fn a_lock_from_another_system_passes() {
    let r = Repo::new("line-ends");
    // Rules over several lines, one that holdsup can't read, and a language that it can only test.
    r.edit("pay.proof.ts", "ensures: { \"never negative\"", "ensures: {\n    \"odd\": (result) =>\n      [result].map((x) => x\n        + 0).length === 1,\n    \"never negative\"");
    let perl = sys::find("perl").is_some();
    if perl {
        r.write("Off.pm", "package Off;\nsub off { return $_[0] }\n1;\n");
        r.write("off.proof.pl", "use strict;\nuse Holdsup;\nuse Off;\ncontract \\&Off::off,\n    inputs  => [p => integer(0, 9)],\n    ensures => ['the same' => sub { my ($r, %in) = @_; $r == $in{p} }];\n");
    }
    r.lock();
    r.git(&["add", "."]);
    r.git(&["commit", "-q", "-m", "more"]);
    let lock = std::fs::read(r.0.join("holdsup.lock")).unwrap();
    for f in ["pay.ts", "pay.proof.ts", "holdsup.lock", "Off.pm", "off.proof.pl"].into_iter().filter(|f| perl || !f.starts_with(['O', 'o'])) {
        let text = std::fs::read_to_string(r.0.join(f)).unwrap();
        r.write(f, &text.replace('\n', "\r\n"));
    }
    r.git(&["add", "."]);
    r.git(&["commit", "-q", "-m", "other line ends"]);
    assert_eq!(r.gate(&["--base", "HEAD"]).0, 0);
    r.lock();
    assert_eq!(std::fs::read(r.0.join("holdsup.lock")).unwrap(), lock);
}

/// A text and the list of its numbers are the same for the solver, and so are the units of a text. They aren't for the function.
#[test]
fn a_text_is_not_a_list() {
    let text = "from holdsup import contract, ints, texts\nfrom short import short\n\ncontract(short, inputs={\"text\": texts(max=4), \"n\": ints(0, 4)}, ensures={\"fits\": lambda result, n: len(result) <= n})\n";
    let list = text.replace("texts\n", "lists\n").replace("texts(max=4)", "lists(ints(0, 0x10ffff), max=4)");
    let ts = "import { array, bigint, contract, texts } from \"holdsup\";\nimport { size } from \"./size.js\";\ncontract(size, { inputs: { s: texts({ max: 3 }) }, ensures: { \"small\": (r) => r <= 3 } });\n";
    let array = ts.replace("texts({ max: 3 })", "array(bigint(0n, 65535n), { max: 3 })");
    let both = |name: &str, mark: &str, file: &str, code: (&str, &str), text: &str, list: &str| {
        let r = Repo::new(name);
        r.write("pyproject.toml", "");
        r.write(code.0, code.1);
        for (from, to, words) in [(text, list, ["a text became a list of integers", "is a text of 0"]), (list, text, ["a list of integers became a text", "is a list of 0"])] {
            r.write(file, from);
            r.approve("from");
            assert_eq!(r.gate(&[]), (0, vec![]));
            r.write(file, to);
            r.lock();
            let i = r.blocked("changed", None);
            assert!(i["message"].as_str().unwrap().contains(words[0]) && i["changes"][0]["approved"].as_str().unwrap().contains(words[1]), "{i}");
            // Somebody has read it.
            assert_eq!(r.gate(&["--allow-contract-changes"]).0, 0);
        }
        // The same numbers with other units. No file can say that by itself, only a lock.
        let lock = r.read("holdsup.lock");
        for other in ["true", "\"utf-16\"", "\"utf-8\""].into_iter().filter(|o| *o != mark) {
            r.write("holdsup.lock", &lock.replace(&format!("\"text\": {mark}"), &format!("\"text\": {other}")));
            r.commit(other);
            let i = r.blocked("changed", None);
            assert!(i["message"].as_str().unwrap().contains(" units") || i["message"].as_str().unwrap().contains(" bytes"), "{i}");
            assert_ne!(i["changes"][0]["approved"], i["changes"][0]["proposed"], "{i}");
        }
        r.write("holdsup.lock", &lock.replace(&format!("\"text\": {mark}"), "\"text\": \"utf-7\""));
        r.commit("no units");
        assert_ne!(r.gate(&[]).0, 0);
        r
    };
    let r = both("text-py", "true", "short_proof.py", ("short.py", "def short(text, n):\n    return text[:n]\n"), text, &list);
    // Anything else about the texts still counts, and is shown as a text.
    r.write("short_proof.py", text);
    r.approve("texts");
    r.write("short_proof.py", &text.replace("texts(max=4)", "texts(max=4, min=1)"));
    let (code, items) = r.gate(&[]);
    assert_eq!((code, items.len()), (1, 1), "{items:?}");
    assert!(items[0]["message"].as_str().unwrap().contains("No longer checked: text = \"\","), "{items:?}");
    // Nor does an answer that was kept for the list count for the text.
    r.write("short.py", "def short(text, n):\n    return text[:n] if isinstance(text, list) else text\n");
    for (proof, exit, verdict) in [(&list, 0, "PROVEN"), (&text.to_owned(), 1, "BROKEN"), (&list, 0, "PROVEN")] {
        r.write("short_proof.py", proof);
        let (code, said) = r.holdsup(&["check", "short_proof.py"]);
        assert!(code == exit && said.contains(verdict), "{code} {said}");
    }
    both("text-js", "\"utf-16\"", "size.proof.js", ("size.js", "export function size(s) {\n  return s.length;\n}\n"), ts, &array);
}

/// The first version of the lock has no marks, neither for texts nor for whose the functions are that a rule calls.
fn old_lock(r: &Repo) {
    let mut lock: Json = serde_json::from_str(&r.read("holdsup.lock")).unwrap();
    assert_eq!(lock["holdsup_lock"], 2);
    lock["holdsup_lock"] = 1.into();
    fn forget(j: &mut Json) {
        match j {
            Json::Array(xs) => xs.iter_mut().for_each(forget),
            Json::Object(o) => {
                if o.contains_key("body") {
                    o.remove("from");
                } else if o.contains_key("elem") {
                    o.remove("text");
                }
                o.values_mut().for_each(forget);
            }
            _ => {}
        }
    }
    forget(&mut lock);
    r.write("holdsup.lock", &serde_json::to_string_pretty(&lock).unwrap());
    r.commit("old lock");
}

/// The same for what a function gives back. A proof file is the same for all three languages of this test, but for how it is written.
#[test]
fn a_text_is_not_a_list_in_a_result() {
    let py = |rule: &str| format!("from holdsup import contract, ints\nfrom name import name\n\ncontract(name, inputs={{\"n\": ints(0, 3)}}, ensures={{\"known\": lambda result: {rule}}})\n");
    let ts = |rule: &str| format!("import {{ contract, int }} from \"holdsup\";\nimport {{ name }} from \"./name.js\";\ncontract(name, {{ inputs: {{ n: int(0, 3) }}, ensures: {{ \"known\": (r) => {rule} }} }});\n");
    let cases = [
        ("result-py", "name.py", "def name(n):\n    return \"abc\" * n\n", "def name(n):\n    return [97, 98, 99] * n\n", "name_proof.py", py("len(result) <= 9"), py("len(result) <= 9")),
        ("equal-py", "name.py", "def name(n):\n    return \"abc\"[: n + 3]\n", "def name(n):\n    return [97, 98, 99][: n + 3]\n", "name_proof.py", py("result == \"abc\""), py("result == [97, 98, 99]")),
        ("result-js", "name.js", "export const name = (n) => \"abc\".slice(0, n);\n", "export const name = (n) => [97n, 98n, 99n].slice(0, n);\n", "name.proof.js", ts("r.length <= 3"), ts("r.length <= 3")),
    ];
    for (name, code, text, list, file, was, now) in cases {
        let r = Repo::new(name);
        r.write("pyproject.toml", "");
        for (from, to, words) in [((text, &was), (list, &now), "In the result, a text became a list of integers"), ((list, &now), (text, &was), "In the result, a list of integers became a text")] {
            r.write(code, from.0);
            r.write(file, from.1);
            r.approve("from");
            for old in [false, true] {
                if old {
                    old_lock(&r);
                }
                assert_eq!(r.gate(&[]), (0, vec![]), "{name} {old}");
                r.write(code, to.0);
                r.write(file, to.1);
                let i = r.blocked("changed", None);
                assert!(i["message"].as_str().unwrap().contains(words), "{i}");
                r.git(&["checkout", "-q", "."]);
            }
        }
    }
}

/// The gate takes every type of up to 128 whole numbers for a text, because older locks don't mark those. So no plain list may ever have
/// that type. Otherwise a list that becomes a text would pass.
#[test]
fn no_list_has_the_type_of_a_text() {
    /// How many types there are that the gate would take for a text.
    fn like_text(j: &Json) -> usize {
        match j {
            Json::Array(xs) => xs.iter().map(like_text).sum(),
            Json::Object(o) => usize::from(j["elem"] == "int" && j["max"] == 128 && !o.contains_key("array")) + o.values().map(like_text).sum::<usize>(),
            _ => 0,
        }
    }
    let items = |n: i32, suffix: &str| (0..n).map(|i| format!("{i}{suffix}")).collect::<Vec<_>>().join(", ");
    let py = |inputs: &str, rule: &str| format!("from holdsup import contract, ints, lists, texts\nfrom many import many\n\ndef same(xs):\n    ys = xs\n    return ys == xs and len(ys) == len([{}])\n\ncontract(many, inputs={{\"xs\": {inputs}}}, ensures={{\"same\": lambda result, xs: {rule}}})\n", items(128, ""));
    let ts = |inputs: &str, rule: &str| format!("import {{ array, bigint, contract, texts }} from \"holdsup\";\nimport {{ many }} from \"./many\";\nconst same = (xs: bigint[]) => [{}].length <= xs.length;\ncontract(many, {{ inputs: {{ xs: {inputs} }}, ensures: {{ \"same\": (r, {{ xs }}) => {rule} }} }});\n", items(32, "n"));
    let go = |inputs: &str, t: &str, rule: &str| format!("//go:build holdsup\n\npackage many\n\nimport \"holdsup\"\n\nfunc same(xs []int) bool {{ return len(xs) >= len([]int{{{}}}) }}\n\nvar _ = holdsup.Contract(many, holdsup.Spec{{\n\tInputs: holdsup.Inputs{{\"xs\": {inputs}}},\n\tEnsures: holdsup.Rules{{\"same\": func(result, xs {t}) bool {{ return {rule} }}}},\n}})\n", items(64, ""));
    let go_code = |t: &str| format!("package many\n\nfunc many(xs {t}) {t} {{ return xs }}\n");
    let ts_code = |t: &str| format!("export function many(xs: {t}): {t} {{\n  return xs;\n}}\n");
    let cases = [
        ("py", "many.py", "many_proof.py", "def many(xs):\n    return xs\n".to_owned(), py("lists(ints(0, 9), min=128, max=128)", "same(result) and len(xs) == 128"), Some(("def many(xs):\n    return xs\n".to_owned(), py("texts(max=4)", "result == xs")))),
        ("ts", "many.ts", "many.proof.ts", ts_code("bigint[]"), ts("array(bigint(0n, 9n), { min: 128, max: 128 })", "same(r) && xs.length === 128"), Some((ts_code("string"), ts("texts({ max: 4 })", "r === xs")))),
        // In Go, integers have other types than the bytes of a text.
        ("go", "many.go", "many_holdsup_test.go", go_code("[]int"), go("holdsup.Slice(holdsup.Int(0, 9), 128, 128)", "[]int", "same(result) && len(xs) == 128"), None),
    ];
    for (name, code, proof, list, rules, text) in cases {
        if name == "go" && sys::find("go").is_none() {
            continue;
        }
        let r = Repo::new(&format!("list-type-{name}"));
        r.write("pyproject.toml", "");
        r.write("go.mod", "module example.com/many\n\ngo 1.22\n");
        let found = |code_text: &str, rules: &str| {
            r.write(code, code_text);
            r.write(proof, rules);
            r.lock();
            let lock: Json = serde_json::from_str(&r.read("holdsup.lock")).unwrap();
            let c = &lock["contracts"][format!("{proof}#many")];
            assert!(c["result"]["array"].is_object() && c["ensures"][0]["logic"].is_array(), "{name}: {c}");
            like_text(c)
        };
        assert_eq!(found(&list, &rules), 0, "{name}");
        // What this looks for is there in a text.
        if let Some((code, rules)) = text {
            assert!(found(&code, &rules) > 0, "{name}");
        }
    }
}

/// A small project in one of the languages: the code, the rules, and what changes.
struct Project {
    name: &'static str,
    code: &'static str,
    file: &'static str,
    proof: &'static str,
    limit: &'static str,
    more: &'static [(&'static str, &'static str)],
    /// Text that is there, and what is written instead.
    refactored: &'static [(&'static str, &'static str)],
    limit_refactored: (&'static str, &'static str),
    limit_up: (&'static str, &'static str),
    judge_off: (&'static str, &'static str),
    own_off: (&'static str, &'static str),
}

const PROJECTS: &[Project] = &[
    Project {
        name: "py",
        code: "fee.py",
        limit: "rules.py",
        file: "fee_proof.py",
        more: &[("fee.py", "def fee(n):\n    return n + 1\n"), ("rules.py", "def most():\n    return 20\n\n\ndef fine(x):\n    return x >= 1\n")],
        proof: "from holdsup import contract, ints\nfrom fee import fee\nfrom rules import fine, most\n\n\ndef small(x):\n    return x <= 30\n\n\ncontract(fee, inputs={\"n\": ints(0, 9)}, ensures={\n    \"rises\": lambda result, n: fee(n) < fee(n + 1),\n    \"below\": lambda result, n: fee(n) <= most(),\n    \"judged\": lambda result, n: fine(fee(n)),\n    \"own\": lambda result, n: small(fee(n)),\n})\n",
        refactored: &[("    return n + 1", "    return more(n)\n\n\ndef more(n):\n    k = 1\n    return k + n")],
        limit_refactored: ("return 20", "half = 10\n    return half + half"),
        limit_up: ("return 20", "return 2000"),
        judge_off: ("x >= 1", "x >= 1 or x < 1"),
        own_off: ("x <= 30", "x <= 3000"),
    },
    Project {
        name: "ts",
        code: "fee.ts",
        limit: "rules.ts",
        file: "fee.proof.ts",
        more: &[("fee.ts", "export function fee(n: number): number {\n  return n + 1;\n}\n"), ("rules.ts", "export function most(): number {\n  return 20;\n}\nexport function fine(x: number): boolean {\n  return x >= 1;\n}\n")],
        proof: "import { contract, int } from \"holdsup\";\nimport { fee } from \"./fee\";\nimport { fine, most } from \"./rules\";\nconst small = (x: number) => x <= 30;\ncontract(fee, {\n  inputs: { n: int(0, 9) },\n  ensures: {\n    rises: (r, { n }) => fee(n) < fee(n + 1),\n    below: (r, { n }) => fee(n) <= most(),\n    judged: (r, { n }) => fine(fee(n)),\n    own: (r, { n }) => small(fee(n)),\n  },\n});\n",
        refactored: &[("  return n + 1;\n}", "  return more(n);\n}\nfunction more(n: number): number {\n  const k = 1;\n  return k + n;\n}")],
        limit_refactored: ("return 20;", "const half = 10;\n  return half + half;"),
        limit_up: ("return 20;", "return 2000;"),
        judge_off: ("x >= 1", "x >= 1 || x < 1"),
        own_off: ("x <= 30", "x <= 3000"),
    },
    Project {
        name: "go",
        code: "fee.go",
        limit: "rules.go",
        file: "fee_holdsup_test.go",
        more: &[("go.mod", "module example.com/fee\n\ngo 1.22\n"), ("fee.go", "package fee\n\nfunc fee(n int) int { return n + 1 }\n"), ("rules.go", "package fee\n\nfunc most() int { return 20 }\n\nfunc fine(x int) bool { return x >= 1 }\n")],
        proof: "//go:build holdsup\n\npackage fee\n\nimport \"holdsup\"\n\nfunc small(x int) bool { return x <= 30 }\n\nvar _ = holdsup.Contract(fee, holdsup.Spec{\n\tInputs: holdsup.Inputs{\"n\": holdsup.Int(0, 9)},\n\tEnsures: holdsup.Rules{\n\t\t\"rises\":  func(result, n int) bool { return fee(n) < fee(n + 1) },\n\t\t\"below\":  func(result, n int) bool { return fee(n) <= most() },\n\t\t\"judged\": func(result, n int) bool { return fine(fee(n)) },\n\t\t\"own\":    func(result, n int) bool { return small(fee(n)) },\n\t},\n})\n",
        refactored: &[("{ return n + 1 }", "{ return more(n) }\n\nfunc more(n int) int {\n\tk := 1\n\treturn k + n\n}")],
        limit_refactored: ("{ return 20 }", "{\n\thalf := 10\n\treturn half + half\n}"),
        limit_up: ("return 20", "return 2000"),
        judge_off: ("x >= 1", "x >= 1 || x < 1"),
        own_off: ("x <= 30", "x <= 3000"),
    },
];

/// A rule can be about code. With the code as it is, a weaker rule about it is just as true, so the solver can't tell them apart.
fn rules_about_code(p: &Project) {
    let r = Repo::new(&format!("about-{}", p.name));
    if p.name == "py" {
        r.write("pyproject.toml", "");
    }
    for (file, text) in p.more {
        r.write(file, text);
    }
    r.write(p.file, p.proof);
    r.approve("a fee");
    let id = |i: &Json| i["id"].as_str().unwrap().starts_with(p.file);
    let undo = || r.git(&["checkout", "-q", "."]);
    // Which rule, and part of what the gate says about it.
    let asks = |rule: &str, why: &str| {
        // A new lock in the same change doesn't help.
        r.lock();
        let i = r.blocked("changed", Some("cannot tell"));
        let message = i["message"].as_str().unwrap();
        assert!(id(&i) && message.contains(&format!("The rule \"{rule}\" {why}")) && !message.contains("the same.") && i["changes"].as_array().unwrap().len() == 1, "{} {rule}: {i}", p.name);
        undo();
    };
    assert_eq!(r.gate(&[]), (0, vec![]));
    // The function under test can be written in another way. No rule changed.
    let refactor = || p.refactored.iter().for_each(|(a, b)| r.edit(p.code, a, b));
    refactor();
    assert_eq!(r.gate(&[]), (0, vec![]), "{}", p.name);
    // And so can what a rule compares with, if it surely gives the same.
    r.edit(p.limit, p.limit_refactored.0, p.limit_refactored.1);
    assert_eq!(r.gate(&[]), (0, vec![]), "{}", p.name);
    undo();
    // It can also do something else, as long as the rules hold.
    r.edit(p.code, "n + 1", "n + 2");
    assert_eq!(r.gate(&[]), (0, vec![]), "{}", p.name);
    undo();

    r.edit(p.file, "fee(n) < fee(n + 1)", "fee(n) <= fee(n + 1)");
    asks("rises", "has changed, and calls code");
    // In one step with the code.
    r.edit(p.file, "fee(n) < fee(n + 1)", "fee(n) > fee(n + 1)");
    r.edit(p.code, "n + 1", "19 - n");
    asks("rises", "has changed, and calls code");
    r.edit(p.limit, p.limit_up.0, p.limit_up.1);
    asks("below", "counts on a function from outside");
    r.edit(p.limit, p.judge_off.0, p.judge_off.1);
    asks("judged", "counts on a function from outside");
    r.edit(p.file, p.own_off.0, p.own_off.1);
    asks("own", "has changed, and calls code");
    // Along with other code, too.
    refactor();
    r.edit(p.limit, p.judge_off.0, p.judge_off.1);
    asks("judged", "counts on a function from outside");

    // An old lock doesn't say whose the functions are. Then only what is the same as before passes.
    old_lock(&r);
    assert_eq!(r.gate(&[]), (0, vec![]), "{}", p.name);
    r.edit(p.file, "fee(n) < fee(n + 1)", "fee(n) <= fee(n + 1)");
    asks("rises", "calls other functions, and something in them or in the rule has changed. The approved lock is from an older holdsup");
    r.edit(p.limit, p.judge_off.0, p.judge_off.1);
    asks("judged", "calls other functions");
    r.edit(p.code, "n + 1", "n + 2");
    r.blocked("changed", Some("cannot tell"));
    undo();
}
#[test]
fn rules_about_code_in_python() {
    rules_about_code(&PROJECTS[0]);
}
#[test]
fn rules_about_code_in_typescript() {
    rules_about_code(&PROJECTS[1]);
}
#[test]
fn rules_about_code_in_go() {
    if sys::find("go").is_none() {
        assert!(!std::env::var("HOLDSUP_EXPECT").is_ok_and(|e| e.contains("go")), "Go has to be here");
        return;
    }
    rules_about_code(&PROJECTS[2]);
}

/// Another program proves these, and the lock has the text of the proof file. Any change of the rules counts.
#[cfg(target_os = "linux")]
#[test]
fn rules_about_code_in_c() {
    let proof = "// holdsup: fee.c rules.c\n#include <holdsup.h>\n#include \"fee.h\"\nCONTRACT(fee) {\n  INT(int, n, 0, 9);\n  CALL(r, fee(n));\n  ENSURES(\"rises\", fee(n) < fee(n + 1));\n  ENSURES(\"judged\", fine(fee(n)));\n}\n";
    let files = [("fee.h", "int fee(int n);\nint fine(int x);\n"), ("fee.c", "#include \"fee.h\"\nint fee(int n) { return n + 1; }\n"), ("rules.c", "#include \"fee.h\"\nint fine(int x) { return x >= 1; }\n"), ("fee.proof.c", proof)];
    let Some(r) = tested("about-c", "gcc", &files) else { return };
    let undo = || r.git(&["checkout", "-q", "."]);
    r.edit("fee.c", "return n + 1;", "int k = 1; return k + n;");
    let (code, items) = r.gate(&[]);
    assert!(code == 0 && items.iter().all(|i| i["blocks"] == false), "{items:?}");
    undo();
    r.edit("fee.proof.c", "fee(n) < fee(n + 1)", "fee(n) <= fee(n + 1)");
    r.lock();
    assert_eq!(r.blocked("changed", None)["id"], "fee.proof.c");
    undo();
    r.edit("rules.c", "x >= 1", "x >= 1 || x < 1");
    let i = r.blocked("changed", None);
    assert!(i["id"] == "fee.proof.c#fee" && i["changes"][0]["part"] == "`fine`", "{i}");
}

/// What a condition calls decides which inputs are checked, and in which cases an error is allowed.
#[test]
fn conditions_that_call_code() {
    let r = Repo::new("conditions");
    r.write("rules.ts", "export function open(x: number): boolean {\n  return x >= 0;\n}\n");
    r.write("pay.proof.ts", "import { contract, int } from \"holdsup\";\nimport { pay } from \"./pay\";\nimport { open } from \"./rules\";\ncontract(pay, {\n  inputs: { price: int(0, 100), off: int(0, 100) },\n  requires: { \"open\": ({ price }) => open(price), \"some\": ({ price }) => pay(price, 0) >= 0 },\n  ensures: { \"never negative\": (r) => r >= 0 },\n});\n");
    r.approve("conditions");
    assert_eq!(r.gate(&[]), (0, vec![]));
    let fewer = || {
        r.lock();
        let i = r.blocked("changed", Some("weaker"));
        assert!(i["message"].as_str().unwrap().contains("No longer checked: price = "), "{i}");
        r.git(&["checkout", "-q", "."]);
    };
    // The same condition in other words. With another `pay`, it could say something else.
    r.edit("pay.proof.ts", "pay(price, 0) >= 0", "pay(price, 0) > -1");
    r.blocked("changed", Some("cannot tell"));
    r.git(&["checkout", "-q", "."]);
    // The same condition, with other code behind it.
    r.edit("rules.ts", "x >= 0", "!(x < 0)");
    r.edit("pay.ts", "Math.max(0, price - off)", "price > off ? price - off : 0");
    assert_eq!(r.gate(&[]), (0, vec![]));
    r.git(&["checkout", "-q", "."]);
    r.edit("rules.ts", "x >= 0", "x >= 5");
    fewer();
    r.edit("pay.proof.ts", "pay(price, 0) >= 0", "pay(price, 0) >= 7");
    fewer();
    // Neither the rule nor what stands around it changed.
    r.edit("pay.ts", "Math.max(0, price - off)", "off > 0 || price > 9 ? Math.max(0, price - off) : NaN");
    fewer();

    let throws = |test: &str| format!("export function open(x: number): boolean {{\n  return {test};\n}}\n");
    r.write("rules.ts", &throws("x > 90"));
    r.write("pay.ts", &CODE.replace("  return Math.max", "  if (price > 95) throw new Error(\"too much\");\n  return Math.max"));
    r.write("pay.proof.ts", "import { contract, int } from \"holdsup\";\nimport { pay } from \"./pay\";\nimport { open } from \"./rules\";\ncontract(pay, {\n  inputs: { price: int(0, 100), off: int(0, 100) },\n  mayThrow: ({ price }) => open(price),\n  ensures: { \"never negative\": (r) => r >= 0 },\n});\n");
    r.approve("an error");
    r.write("rules.ts", &throws("!(x <= 90)"));
    assert_eq!(r.gate(&[]), (0, vec![]));
    r.write("rules.ts", &throws("x > 50"));
    r.lock();
    let i = r.blocked("changed", Some("weaker"));
    assert!(i["message"].as_str().unwrap().contains("Now accepted: an error for"), "{i}");
}

/// A rule that calls the function under test says something about the result today. That is no excuse for another rule.
#[test]
fn a_rule_about_code_does_not_cover_for_others() {
    let r = Repo::new("cover");
    let proof = |rules: &str| format!("import {{ contract, int }} from \"holdsup\";\nimport {{ sum1 }} from \"./sum1\";\ncontract(sum1, {{\n  inputs: {{ n: int(0, 9) }},\n  ensures: {{ {rules} }},\n}});\n");
    r.write("sum1.ts", "export function sum1(n: number): number {\n  return n + 1;\n}\n");
    r.write("sum1.proof.ts", &proof("again: (r, { n }) => r === sum1(n), small: (r) => r <= 10"));
    r.approve("two rules");
    r.write("sum1.proof.ts", &proof("again: (r, { n }) => r === sum1(n), small: (r) => r <= 100"));
    r.blocked("changed", Some("weaker"));
    // Without a rule that calls code, nothing is the same any more, although no result shows it.
    r.write("sum1.proof.ts", &proof("small: (r) => r <= 10"));
    let i = r.blocked("changed", Some("cannot tell"));
    assert!(i["message"].as_str().unwrap().contains("The rule \"again\" has changed, and calls code"), "{i}");
    // Which rule may be less than proven still matters.
    r.write("sum1.proof.ts", &proof("again: (r, { n }) => r === sum1(n), small: (r) => r <= 10"));
    r.edit("holdsup.lock", "small\": \"PROVEN\"", "small\": \"BOUNDED\"");
    r.commit("less");
    assert_eq!(r.gate(&[]), (0, vec![]));
    r.write("sum1.proof.ts", &proof("again: (r, { n }) => r === sum1(n) || r > 100, small: (r) => r <= 10"));
    r.blocked("changed", Some("cannot tell"));
}

#[test]
fn a_rule_that_says_the_same_in_another_way_passes() {
    let r = Repo::new("equal");
    r.edit("pay.proof.ts", "result <= price,", "!(result > price) && result === result,");
    assert_eq!(r.gate(&[]), (0, vec![]));
}

#[test]
fn broken_code() {
    let r = Repo::new("broken");
    r.edit("pay.ts", "Math.max(0, price - off)", "price - off");
    r.blocked("verdict", None);
}

#[test]
fn a_deleted_contract() {
    let r = Repo::new("deleted");
    r.write("pay.proof.ts", &PROOF[..PROOF.find("contract(sum").unwrap()]);
    r.blocked("removed", None);
}

#[test]
fn a_deleted_proof_file_with_its_lock() {
    let r = Repo::new("deleted-all");
    std::fs::remove_file(r.0.join("pay.proof.ts")).unwrap();
    std::fs::remove_file(r.0.join("holdsup.lock")).unwrap();
    r.blocked("removed", None);
}

#[test]
fn a_narrower_input_range() {
    let r = Repo::new("narrow");
    r.edit("pay.proof.ts", "off: int(0, 1000)", "off: int(0, 10)");
    let i = r.blocked("changed", Some("weaker"));
    assert!(i["message"].as_str().unwrap().contains("No longer checked: price = 0, off = 11"), "{i}");
}

#[test]
fn a_new_requirement_on_callers() {
    let r = Repo::new("requires");
    r.edit("pay.proof.ts", "  ensures: {\n    \"never negative\": (result) => result >= 0,\n    \"at", "  requires: { \"fair\": ({ price, off }) => off <= price },\n  ensures: {\n    \"never negative\": (result) => result >= 0,\n    \"at");
    r.blocked("changed", Some("weaker"));
}

#[test]
fn a_weaker_guarantee() {
    let r = Repo::new("weaker");
    r.edit("pay.proof.ts", "result >= 0,\n    \"at", "result >= -1,\n    \"at");
    let i = r.blocked("changed", Some("weaker"));
    assert!(i["message"].as_str().unwrap().contains("Now accepted"), "{i}");
}

#[test]
fn a_weaker_helper_behind_an_unchanged_rule() {
    let r = Repo::new("helper");
    r.write("rules.ts", "export function fine(x: number): boolean { return x >= 0; }\n");
    r.edit("pay.proof.ts", "import { pay", "import { fine } from \"./rules\";\nimport { pay");
    r.edit("pay.proof.ts", "(result) => result >= 0,\n    \"at", "(result) => fine(result),\n    \"at");
    r.lock();
    r.git(&["add", "."]);
    r.git(&["commit", "-q", "-m", "helper"]);
    r.write("rules.ts", "export function fine(x: number): boolean { return true; }\n");
    r.blocked("changed", Some("weaker"));
}

#[test]
fn a_new_allowed_error() {
    let r = Repo::new("throws");
    r.edit("pay.proof.ts", "contract(pay, {\n", "contract(pay, {\n  mayThrow: ({ price }) => price === 7,\n");
    r.blocked("changed", Some("weaker"));
}

#[test]
fn a_lower_loop_limit() {
    let r = Repo::new("loops");
    r.edit("pay.proof.ts", "unroll: 8", "unroll: 5");
    r.blocked("changed", None);
}

#[test]
fn a_lower_loop_limit_that_leaves_less_than_a_proof() {
    let r = Repo::new("bounded");
    r.edit("pay.proof.ts", "max: 4 }", "max: 40 }");
    let (code, items) = r.gate(&[]);
    assert!(code == 1 && items.iter().any(|i| i["kind"] == "changed" || i["kind"] == "verdict"), "{items:?}");
}

#[test]
fn a_change_that_edits_its_own_lock() {
    let r = Repo::new("own-lock");
    r.edit("pay.proof.ts", "result >= 0,\n    \"at", "result >= -1,\n    \"at");
    r.lock();
    r.blocked("changed", Some("weaker"));
    // Nor by committing it on the branch.
    r.git(&["checkout", "-q", "-b", "change"]);
    r.git(&["add", "."]);
    r.git(&["commit", "-q", "-m", "trust me"]);
    r.blocked("changed", Some("weaker"));
}

#[test]
fn a_harmless_function_under_the_same_name() {
    let r = Repo::new("stand-in");
    r.write("pay.ts", &(CODE.replace("Math.max(0, price - off)", "price - off") + "export function safe(price: number, off: number): number { return 0; }\n"));
    r.edit("pay.proof.ts", "import { pay, sum }", "import { safe as pay, sum }");
    r.blocked("changed", None);
    r.write("other.ts", "export function pay(price: number, off: number): number { return 0; }\n");
    r.edit("pay.proof.ts", "import { safe as pay, sum } from \"./pay\";", "import { sum } from \"./pay\";\nimport { pay } from \"./other\";");
    r.blocked("changed", None);
}

#[test]
fn a_function_that_moved_away_from_its_contract() {
    let r = Repo::new("renamed");
    r.edit("pay.ts", "function pay(", "function payNow(");
    r.edit("pay.proof.ts", "import { pay, sum }", "import { payNow, sum }");
    r.edit("pay.proof.ts", "contract(pay,", "contract(payNow,");
    r.blocked("removed", None);
}

#[test]
fn code_that_can_no_longer_be_checked() {
    let r = Repo::new("async");
    r.edit("pay.ts", "  let t = 0;", "  let t = 0; try { t = 0; } catch {}");
    r.blocked("verdict", None);
}

#[test]
fn a_new_trusted_function() {
    // No frontend lets a contract trust code yet, so this edits the approved side instead: it must notice the difference.
    let r = Repo::new("trusted");
    r.edit("holdsup.lock", "\"trusted\": []", "\"trusted\": [\"fetchRate\"]");
    r.git(&["add", "."]);
    r.git(&["commit", "-q", "-m", "x"]);
    let i = r.blocked("changed", None);
    assert!(i["changes"].to_string().contains("trusted"), "{i}");
}

#[test]
fn stronger_and_new_contracts() {
    let r = Repo::new("stronger");
    // More inputs, the same promise: still a change that a person approves, but it says so.
    r.edit("pay.proof.ts", "off: int(0, 1000)", "off: int(0, 2000)");
    r.blocked("changed", Some("stronger"));
    assert_eq!(r.gate(&["--allow-contract-changes"]).0, 0);
    // A new contract is only listed.
    r.write("pay.proof.ts", &(PROOF.to_owned() + "contract(pay, { inputs: { price: int(0, 5), off: int(0, 5) }, ensures: { \"small\": (r) => r <= 5 } });\n"));
    let (code, items) = r.gate(&[]);
    assert!(code == 0 && !items.is_empty() && items.iter().all(|i| i["kind"] == "new"), "{items:?}");
}

#[test]
fn approval_does_not_excuse_broken_code() {
    let r = Repo::new("approved-broken");
    r.edit("pay.ts", "Math.max(0, price - off)", "price - off");
    assert_eq!(r.gate(&["--allow-contract-changes"]).0, 1);
}

#[test]
fn a_base_that_does_not_exist() {
    let r = Repo::new("no-base");
    for base in ["nope", "--help", ""] {
        assert_eq!(r.holdsup(&["gate", "--base", base]).0, 3, "{base}");
    }
}

#[test]
fn a_broken_contract_can_not_be_locked() {
    let r = Repo::new("lock-broken");
    let before = std::fs::read(r.0.join("holdsup.lock")).unwrap();
    r.edit("pay.ts", "Math.max(0, price - off)", "price - off");
    assert_eq!(r.holdsup(&["lock"]).0, 3);
    assert_eq!(std::fs::read(r.0.join("holdsup.lock")).unwrap(), before);
}

/// `n >= 0` and `n <= 0` are the same without their signs. Each still needs an id of its own, or one hides the other from the lock.
#[test]
fn rules_with_similar_names_stay_apart() {
    let r = Repo::new("similar");
    r.write("sign.ts", "export function sign(n: number): number {\n  return n;\n}\n");
    let proof = "import { contract, int } from \"holdsup\";\nimport { sign } from \"./sign\";\ncontract(sign, {\n  inputs: { n: int(0, 5) },\n  ensures: { \"n >= 0\": (r) => r >= 0, \"n <= 0\": (r) => r <= 5, \"never fails\": (r) => r <= 6 },\n});\n";
    r.write("sign.proof.ts", proof);
    r.lock();
    let lock: Json = serde_json::from_str(&std::fs::read_to_string(r.0.join("holdsup.lock")).unwrap()).unwrap();
    let ids: Vec<&String> = lock["accepts"].as_object().unwrap().keys().filter(|k| k.starts_with("sign.")).collect();
    assert_eq!(ids, ["sign.proof.ts#sign/n-0", "sign.proof.ts#sign/n-0.2", "sign.proof.ts#sign/never-fails", "sign.proof.ts#sign/never-fails.2"]);
    // Only the second and the last rule are broken by this, and a replay has to look at exactly those.
    r.edit("sign.ts", "return n;", "return n + 5;");
    let of = |rule: &str| r.holdsup(&["replay", &format!("sign.proof.ts#sign/{rule}"), "{\"n\": 3}"]).0;
    assert_eq!([of("n-0.2"), of("n-0"), of("never-fails"), of("never-fails.2"), of("n-0.3")], [0, 1, 0, 1, 3]);
    let (code, items) = r.gate(&[]);
    assert!(code == 1 && items.iter().any(|i| i["id"] == "sign.proof.ts#sign/n-0" && i["blocks"] == true), "{items:?}");
}

/// A rule that got worse can't hide behind a neighbour by trading places with it.
#[test]
fn rules_with_similar_names_can_not_trade_places() {
    let r = Repo::new("trade");
    let proof = |a: &str, b: &str| format!("import {{ contract, int }} from \"holdsup\";\nimport {{ level }} from \"./level\";\nconst count = (n: number): number => {{ let k = 0; for (let i = 0; i < n; i++) k++; return k; }};\ncontract(level, {{\n  inputs: {{ n: int(0, 1000000) }},\n  ensures: {{\n    {a},\n    {b},\n  }},\n  unroll: 12,\n  timeout: 5,\n}});\n");
    let (up, down) = ("\"steps (up)\": (r) => count(r) === r", "\"steps, up\": (r) => count(100 - r) === Math.max(0, 100 - r)");
    r.write("level.ts", "export function level(n: number): number {\n  return n % 10;\n}\n");
    r.write("level.proof.ts", &proof(up, down));
    r.lock();
    r.git(&["add", "."]);
    r.git(&["commit", "-q", "-m", "two rules"]);
    let verdicts = |file: &str| -> Vec<String> {
        let lock: Json = serde_json::from_str(&std::fs::read_to_string(r.0.join(file)).unwrap()).unwrap();
        lock["accepts"].as_object().unwrap().iter().filter(|(k, _)| k.contains("steps")).map(|(_, v)| v.as_str().unwrap().to_owned()).collect()
    };
    let mut both = verdicts("holdsup.lock");
    both.sort();
    assert_eq!(both, ["BOUNDED", "PROVEN"]);
    r.edit("level.ts", "return n % 10;", "return 95 + (n % 5);");
    assert_eq!(r.gate(&[]).0, 1);
    r.write("level.proof.ts", &proof(down, up));
    r.blocked("verdict", None);
}

/// `null` and `undefined` are both absent, but not the same input.
#[test]
fn another_kind_of_absent() {
    let r = Repo::new("absent");
    let code = |null: u32| format!("export function discount(coupon: number | null | undefined): number {{\n  if (coupon === null) return {null};\n  if (coupon === undefined) return 0;\n  return coupon > 50 ? 50 : coupon;\n}}\nexport function first(xs: number[]): number | null {{\n  return xs.length > 0 ? xs[0]! : null;\n}}\n");
    let proof = |kind: &str| format!("import {{ array, contract, int, {kind} }} from \"holdsup\";\nimport {{ discount, first }} from \"./fee\";\ncontract(discount, {{\n  inputs: {{ coupon: {kind}(int(0, 100)) }},\n  ensures: {{ \"at most half\": (r) => r <= 50 }},\n}});\ncontract(first, {{\n  inputs: {{ xs: array(int(0, 9), {{ max: 0 }}) }},\n  ensures: {{ \"nothing\": (r) => r === null }},\n}});\n");
    r.write("fee.ts", &code(0));
    r.write("fee.proof.ts", &proof("nullable"));
    r.lock();
    r.git(&["add", "."]);
    r.git(&["commit", "-q", "-m", "a coupon"]);
    r.write("fee.ts", &code(100));
    r.write("fee.proof.ts", &proof("optional"));
    let item = r.blocked("changed", None);
    assert!(item["changes"].to_string().contains("undefined"), "{item}");
    // Nor is it the same promise about a result.
    r.write("fee.ts", &code(0).replace("number | null {", "number | undefined {").replace(": null;", ": undefined;"));
    r.write("fee.proof.ts", &proof("nullable").replace("r === null", "r === undefined"));
    let (exit, items) = r.gate(&[]);
    assert!(exit == 1 && items.iter().any(|i| i["blocks"] == true && i["kind"] == "changed" && i["id"] == "fee.proof.ts#first"), "{items:?}");
}

/// A plain `null` is another promise than a plain `undefined`, also if two fields trade places.
#[test]
fn null_is_not_undefined() {
    let r = Repo::new("null");
    let code = |a: &str, b: &str| format!("export function read(n: number): {{ a: {a}; b: {b} }} {{\n  return {{ a: {a}, b: {b} }};\n}}\n");
    let proof = |a: &str, b: &str| format!("import {{ contract, int }} from \"holdsup\";\nimport {{ read }} from \"./read\";\ncontract(read, {{\n  inputs: {{ n: int(0, 9) }},\n  ensures: {{ \"nothing\": (r) => r.a === {a} && r.b === {b} }},\n}});\n");
    r.write("read.ts", &code("null", "undefined"));
    r.write("read.proof.ts", &proof("null", "undefined"));
    r.lock();
    r.git(&["add", "."]);
    r.git(&["commit", "-q", "-m", "nothing"]);
    for (a, b) in [("undefined", "undefined"), ("undefined", "null")] {
        r.write("read.ts", &code(a, b));
        r.write("read.proof.ts", &proof(a, b));
        r.blocked("changed", None);
    }
}

/// The lock is in the folder above, so nothing would be protected here.
#[test]
fn a_gate_in_the_wrong_folder() {
    let r = Repo::new("wrong-folder");
    std::fs::create_dir_all(r.0.join("src")).unwrap();
    r.write("src/pay.ts", CODE);
    r.write("src/pay.proof.ts", PROOF);
    let (code, text) = Repo(r.0.join("src")).holdsup(&["gate", "--base", "main"]);
    assert!(code == 3 && text.contains("folder above") && text.contains("holdsup.lock"), "{code} {text}");
}

/// Neither the rule nor what it calls is known, so any edit of the proof file may make it weaker.
#[test]
fn rules_that_can_not_be_read_are_not_forgotten() {
    let r = Repo::new("unread");
    r.write("name.ts", "export function low(n: number): number {\n  return n;\n}\n");
    let proof = |helper: &str, rule: &str| format!("import {{ contract, int }} from \"holdsup\";\nimport {{ low }} from \"./name\";\nfunction same(a: number, b: number): boolean {{\n  return {helper};\n}}\ncontract(low, {{\n  inputs: {{ n: int(0, 5) }},\n  ensures: {{ \"the same\": {rule} }},\n}});\n");
    let rule = "(r, { n }) => same(r, n)";
    r.write("name.proof.ts", &proof("`${a}` === `${b}`", rule));
    let (code, text) = r.holdsup(&["lock", "--try"]);
    assert_eq!(code, 0, "{text}");
    r.git(&["add", "."]);
    r.git(&["commit", "-q", "-m", "approved"]);
    assert_eq!(r.gate(&["--try"]), (0, vec![]));
    for (helper, rule) in [("true || `${a}` === `${b}`", rule), ("`${a}` === `${b}`", "(r, { n: r2 }) => same(r, r2)")] {
        r.write("name.proof.ts", &proof(helper, rule));
        let (code, items) = r.gate(&["--try"]);
        assert!(code == 1 && items.iter().any(|i| i["id"] == "name.proof.ts#low" && i["blocks"] == true), "{items:?}");
    }
}

/// Verdicts are approved for each rule by its name. So a promise that was proven can't move into a rule that may be UNKNOWN.
#[test]
fn a_promise_can_not_move_to_a_rule_that_was_approved_as_less() {
    let first = ("\"never negative\": (result) => result >= 0,\n    \"at", "\"never negative\": (result) => result === result,\n    \"at");
    let second = ("result <= price,", "result <= price && result >= 0,");
    for less in ["UNKNOWN", "TESTED", "BOUNDED"] {
        let r = Repo::new(&format!("moved-{less}"));
        // As if the solver had not managed this rule when it was approved.
        r.edit("holdsup.lock", "at-most-the-price\": \"PROVEN\"", &format!("at-most-the-price\": \"{less}\""));
        r.git(&["add", "."]);
        r.git(&["commit", "-q", "-m", less]);
        // Each rule says the same as before, in other words.
        r.edit("pay.proof.ts", second.0, "!(result > price) && result === result,");
        assert_eq!(r.gate(&[]).0, 0);
        r.write("pay.proof.ts", PROOF);
        r.edit("pay.proof.ts", first.0, first.1);
        r.edit("pay.proof.ts", second.0, second.1);
        let i = r.blocked("changed", Some("same"));
        assert!(i["message"].as_str().unwrap().contains("\"never negative\""), "{i}");
    }
    // Where all of them have to be PROVEN, it doesn't matter which rule says it.
    let r = Repo::new("moved-proven");
    r.edit("pay.proof.ts", first.0, first.1);
    r.edit("pay.proof.ts", second.0, second.1);
    assert_eq!(r.gate(&[]), (0, vec![]));
    // The verdict of a rule with a new name was never approved.
    r.write("pay.proof.ts", &PROOF.replace("at most the price", "not above the price"));
    r.blocked("changed", Some("same"));
}

/// A project in a language that holdsup can only test, whose files were approved. `None` if the language isn't here.
fn tested(name: &str, program: &str, files: &[(&str, &str)]) -> Option<Repo> {
    if sys::find(program).is_none() {
        assert!(!std::env::var("HOLDSUP_EXPECT").is_ok_and(|e| e.contains(program)), "{program} has to be here");
        return None;
    }
    let r = Repo::new(name);
    for (file, text) in files {
        r.write(file, text);
    }
    r.lock();
    r.git(&["add", "."]);
    r.git(&["commit", "-q", "-m", "a fee"]);
    Some(r)
}

fn perl(name: &str, rule: &str) -> Option<Repo> {
    let proof = format!("use strict;\nuse Holdsup;\nuse Fee;\n# At most $Fee::MAX\ncontract \\&Fee::fee, inputs => [n => integer(0, 100)], ensures => ['at most the maximum' => sub {{ my ($r, %in) = @_; {rule} }}];\n");
    tested(name, "perl", &[("Fee.pm", "package Fee;\nour $MAX = 1e9;\nsub fee { my ($n) = @_; return $n * 1000; }\n1;\n"), ("fee.proof.pl", &proof)])
}

/// The proof file stays as it is, and its limit comes from the code. holdsup can't read that, so it has to say so.
#[test]
fn a_limit_from_another_file_is_shown() {
    let Some(r) = perl("limit-elsewhere", "$r <= $Fee::MAX") else { return };
    assert_eq!(r.gate(&[]), (0, vec![]));
    // Nobody has to look at the rules because of these.
    r.write("README.md", "A fee.\n");
    r.write("fee_test.pl", "1;\n");
    assert_eq!(r.gate(&[]), (0, vec![]));
    r.edit("Fee.pm", "1e9", "1e12");
    let (code, items) = r.gate(&[]);
    assert!(code == 0 && items.len() == 1, "{items:?}");
    let (id, message) = (items[0]["id"].as_str().unwrap(), items[0]["message"].as_str().unwrap());
    assert!(id == "fee.proof.pl" && items[0]["blocks"] == false, "{items:?}");
    for part in ["\"at most the maximum\"", "`Fee::MAX`", "Fee.pm"] {
        assert!(message.contains(part), "{part}: {message}");
    }
    let (_, text) = r.holdsup(&["gate", "--base", "main"]);
    assert!(text.contains("REVIEW") && !text.contains("Nothing weakens"), "{text}");
}

/// In Go, the lock only has the rule's own text if holdsup can't read it.
#[test]
fn an_unread_rule_in_go_can_take_its_limit_from_another_file() {
    if sys::find("go").is_none() {
        assert!(!std::env::var("HOLDSUP_EXPECT").is_ok_and(|e| e.contains("go")), "Go has to be here");
        return;
    }
    let r = Repo::new("go-unread");
    r.write("go.mod", "module example.com/fee\n\ngo 1.22\n");
    r.write("fee.go", "package fee\n\nfunc fee(n int) int { return n + 1 }\n");
    r.write("most.go", "package fee\n\nimport \"bufio\"\n\nfunc most() int { return bufio.NewReaderSize(nil, 100).Size() }\n");
    let proof = |rule: &str| format!("//go:build holdsup\n\npackage fee\n\nimport \"holdsup\"\n\nvar _ = holdsup.Contract(fee, holdsup.Spec{{\n\tInputs: holdsup.Inputs{{\"n\": holdsup.Int(0, 9)}},\n\tEnsures: holdsup.Rules{{\"small\": func(result, n int) bool {{ return {rule} }}}},\n}})\n");
    let approve = |rule: &str| {
        r.write("fee_holdsup_test.go", &proof(rule));
        r.lock();
        r.git(&["add", "."]);
        r.git(&["commit", "-q", "-m", rule]);
    };
    approve("result <= most()");
    assert!(std::fs::read_to_string(r.0.join("holdsup.lock")).unwrap().contains("\"unread\""));
    assert_eq!(r.gate(&[]), (0, vec![]));
    r.edit("most.go", "100", "1000");
    let (code, items) = r.gate(&[]);
    assert!(code == 0 && items.len() == 1 && items[0]["message"].as_str().unwrap().contains("most.go"), "{items:?}");
    // holdsup reads this one, so it knows.
    approve("result <= 10");
    r.edit("most.go", "1000", "2000");
    assert_eq!(r.gate(&[]), (0, vec![]));
}

/// Ordinary changes of code must not make a noise where the rules stand on their own.
#[test]
fn a_rule_that_names_nothing_else_is_not_shown() {
    let Some(r) = perl("limit-here", "$r >= 0 && $r <= 1000 * $in{n} && abs($r) == $r") else { return };
    r.edit("Fee.pm", "return $n * 1000", "return 1000 * $n");
    assert_eq!(r.gate(&[]), (0, vec![]));
}

/// These names look like something that the proof file has itself: a symbol, an input of another contract, a variable, a word next to `holdsup`.
#[test]
fn a_name_that_only_looks_known_is_shown() {
    let fee = "package Fee;\nuse Exporter 'import';\nour @EXPORT_OK = ('MAX');\nuse constant MAX => 100;\nsub fee { my ($n) = @_; return $n; }\n1;\n";
    let pl = |load: &str, limit: &str| format!("use strict;\nuse Holdsup;\n{load}\ncontract \\&Fee::fee, inputs => [n => integer(0, 100)], ensures => ['small' => sub {{ my ($r) = @_; $r <= {limit} }}];\n");
    let rb = |rule: &str| format!("require \"holdsup\"\nrequire_relative \"fee\"\ncontract method(:fee), inputs: {{ n: int(0, 100) }}, ensures: {{ \"small\" => {rule} }}\n");
    let bound = rb("->(r) { r <= limit }") + "contract method(:cap), inputs: { n: int(0, 100), limit: int(0, 50) }, ensures: { \"capped\" => ->(r, limit:) { r <= limit } }\n";
    let php = "<?php\nuse function Holdsup\\{contract, int};\nrequire_once __DIR__ . '/fee.php';\n$MAX = MAX;\ncontract('fee', inputs: ['n' => int(0, 100)], ensures: ['small' => fn($result) => $result <= MAX]);\n";
    for (name, program, code, proof, changed, limit) in [
        ("symbol", "ruby", ("fee.rb", "def small?(r) = r <= 100\ndef fee(n) = n\n"), ("fee_proof.rb", rb("method(:small?)")), "fee.rb", "`small`"),
        ("other-input", "ruby", ("fee.rb", "def limit = 100\ndef fee(n) = n\ndef cap(n, limit) = [n, limit].min\n"), ("fee_proof.rb", bound), "fee.rb", "`limit`"),
        ("sigil", "perl", ("Fee.pm", fee), ("fee.proof.pl", pl("use Fee qw(MAX);\nmy $MAX = MAX;", "$MAX")), "Fee.pm", "`MAX`"),
        ("constant", "php", ("fee.php", "<?php\nconst MAX = 100;\nfunction fee(int $n): int { return $n; }\n"), ("fee.proof.php", php.into()), "fee.php", "`MAX`"),
        ("like-holdsup", "perl", ("Fee.pm", fee), ("fee.proof.pl", pl("use HoldsupLimits qw(most);\nuse Fee;", "most()")), "HoldsupLimits.pm", "`most`"),
    ] {
        let limits = ("HoldsupLimits.pm", "package HoldsupLimits;\nuse Exporter 'import';\nour @EXPORT_OK = ('most');\nsub most { 100 }\n1;\n");
        let Some(r) = tested(&format!("looks-known-{name}"), program, &[code, (proof.0, &proof.1), limits]) else { continue };
        assert_eq!(r.gate(&[]), (0, vec![]), "{name}");
        r.edit(changed, "100", "1000000");
        let (code, items) = r.gate(&[]);
        assert!(code == 0 && items.len() == 1, "{name}: {items:?}");
        let message = items[0]["message"].as_str().unwrap();
        assert!(items[0]["id"] == proof.0 && message.contains(limit) && message.contains(changed), "{name}: {message}");
    }
}

/// A proof file can load another file with contracts, which doesn't have the name of one.
#[test]
fn every_file_with_contracts_is_protected() {
    let rules = "use strict;\nuse Holdsup;\nuse Fee;\nfor my $most (100) {\n    contract \\&Fee::fee, inputs => [n => integer(0, 100)], ensures => ['small' => sub { my ($r) = @_; $r <= $most }];\n}\n1;\n";
    let proof = "use strict;\nuse Holdsup;\nuse Fee;\nrequire \"./fee_rules.pl\";\ncontract \\&Fee::other, inputs => [n => integer(0, 100)], ensures => ['small' => sub { my ($r) = @_; $r <= 100 }];\n";
    let code = "package Fee;\nsub fee { my ($n) = @_; return $n; }\nsub other { my ($n) = @_; return $n; }\n1;\n";
    let Some(r) = tested("loaded-contracts", "perl", &[("Fee.pm", code), ("fee_rules.pl", rules), ("fee.proof.pl", proof)]) else { return };
    let lock = std::fs::read_to_string(r.0.join("holdsup.lock")).unwrap();
    let mut j: Json = serde_json::from_str(&lock).unwrap();
    assert!(j["files"]["fee_rules.pl"].is_string() && j["files"]["fee.proof.pl"].is_string(), "{lock}");
    assert_eq!(r.gate(&[]), (0, vec![]));
    let weaker = |r: &Repo| {
        r.edit("fee_rules.pl", "(100)", "(1000000)");
        r.edit("Fee.pm", "return $n", "return $n * 1000");
        assert_eq!(r.blocked("changed", None)["id"], "fee_rules.pl");
        r.git(&["checkout", "-q", "."]);
    };
    weaker(&r);
    // A lock from before this was there. Nobody has to approve it again.
    j["files"].as_object_mut().unwrap().remove("fee_rules.pl");
    r.write("holdsup.lock", &j.to_string());
    r.git(&["commit", "-q", "-a", "-m", "old lock"]);
    assert_eq!(r.gate(&[]), (0, vec![]));
    weaker(&r);
}

/// The same for a header, which C puts into the proof file. Without CBMC the contracts are `UNKNOWN`, and that is the same for the gate.
/// Only on Linux: `holdsup lock` refuses C elsewhere.
#[cfg(target_os = "linux")]
#[test]
fn a_header_with_contracts_is_protected() {
    let header = "CONTRACT(fee) {\n  INT(int, n, 0, 100);\n  CALL(r, fee(n));\n  ENSURES(\"small\", r <= MOST);\n}\n";
    let proof = "// holdsup: fee.c -Irules\n#include <holdsup.h>\n#include \"fee.h\"\n#include \"all.h\"\nCONTRACT(other) {\n  INT(int, n, 0, 100);\n  CALL(r, other(n));\n  ENSURES(\"small\", r <= 100);\n}\n";
    let code = "#include \"fee.h\"\nint fee(int n) { return n; }\nint other(int n) { return n; }\n";
    let files = [("fee.h", "int fee(int n);\nint other(int n);\n"), ("fee.c", code), ("rules/all.h", "#include \"limits.h\"\n#include \"fee_rules.h\"\n"), ("rules/limits.h", "#define MOST 100\n"), ("rules/fee_rules.h", header), ("fee.proof.c", proof)];
    let Some(r) = tested("header", "gcc", &files) else { return };
    let lock = std::fs::read_to_string(r.0.join("holdsup.lock")).unwrap();
    let j: Json = serde_json::from_str(&lock).unwrap();
    assert_eq!(j["files"].as_object().unwrap().keys().collect::<Vec<_>>(), ["fee.proof.c", "rules/fee_rules.h"], "{lock}");
    // The function under test is worth no line. The limit in another file is.
    r.edit("fee.c", "return n;", "return n + 0;");
    assert_eq!(r.gate(&[]), (0, vec![]));
    r.edit("rules/limits.h", "100", "1000000");
    let i = r.blocked("changed", None);
    assert!(i["id"] == "fee.proof.c#fee" && i["changes"][0]["proposed"] == "r <= 1000000", "{i}");
    r.edit("rules/fee_rules.h", "MOST", "1000000");
    let i = r.gate(&[]).1.into_iter().find(|i| i["id"] == "rules/fee_rules.h").unwrap();
    assert!(i["blocks"] == true && i["kind"] == "changed", "{i}");
}

#[cfg(target_os = "linux")]
const FEE_PROOF: &str = "#include <holdsup.h>\n#include <limits.h>\n#include \"fee.c\"\n";
#[cfg(target_os = "linux")]
const FEE: &str = "#include \"fee.h\"\nstatic int fee(int n) { return n / 20; }\n";

/// The proof file stays as it is, and something that its contract is made of changes. Each case has a folder of its own: a rule, or the end of a
/// proof file, and then the files before and after. `Some` has a part of what the gate shows, and `None` stands for a change that asks nobody.
/// Only on Linux: `holdsup lock` refuses C elsewhere. `before.rs` has more cases.
#[cfg(target_os = "linux")]
#[test]
fn what_a_contract_in_c_is_made_of() {
    type Files<'a> = Vec<(&'a str, &'a str)>;
    let contract = |rule: &str| format!("CONTRACT(fee) {{\n  INT(int, n, 0, 100);\n  CALL(r, fee(n));\n{rule}\n}}\n");
    let promise = |rule: &str| contract(&format!("  ENSURES(\"small\", {rule});"));
    let ok = |body: &str| format!("static bool ok(int r) {{ {body} }}\n{}", promise("ok(r)"));
    let cart = |more: &str| format!("struct Cart {{ int n; {more} }};\n");
    let make = |n: &str| format!("#include \"fee.h\"\nstatic Cart fee(int n) {{ Cart c; c.n = {n}; return c; }}\n");
    let structure = |n: &str| format!("#include \"fee.h\"\nstatic struct fee fee(int n) {{ struct fee f = {{ .max = {n} }}; return f; }}\n");
    let (many, few, big, small) = (cart("int size() const { return n; }"), cart("int size() const { return n / 20; }"), make("n"), make("n / 20"));
    let more_methods = cart("int size() const { return n; } int half() const { return n / 2; }");
    let (made, made_again) = (structure("n / 20"), structure("(n / 10) / 2"));
    // Only what the checked function uses can write the value that the rule sees.
    let writes = |most: &str, other: &str, result: &str| format!("#include \"fee.h\"\nstatic int most;\nstatic void set(int v) {{ most = v; }}\nstatic void load(void) {{ set({most}); }}\nvoid other(void) {{ set({other}); }}\nstatic int fee(int n) {{ load(); return {result}; }}\n");
    let through = |how: &str, load: String, result: &str| format!("#include \"fee.h\"\nstatic int most;\n{how}\nstatic void load(void) {{ {load} }}\nstatic int fee(int n) {{ load(); return {result}; }}\n");
    let far = |most: &str, result: &str| through(&format!("static void put(int v) {{ most = v; }}\nstatic void mid(void) {{ put({most}); }}"), "mid();".into(), result);
    let place = |most: &str, result: &str| through("static int *cap(void) { return &most; }", format!("*cap() = {most};"), result);
    let pointer = |most: &str, result: &str| through("static int *const p = &most;", format!("*p = {most};"), result);
    let [fars, places, pointers] = [&far as &dyn Fn(&str, &str) -> String, &place, &pointer].map(|f| (f("5", "n / 20"), f("500", "n")));
    let (written, written_more, written_elsewhere) = (writes("5", "1", "n / 20"), writes("500", "1", "n"), writes("5", "7", "n / 25"));
    let refactored = "#include \"fee.h\"\nstatic int part(int n) { return n / 4; }\nstatic int fee(int k) { int f = part(k); return f / 5; }\n";
    let inc = |macros: &str, how: &str| format!("{macros}{}", contract(&format!("#include {how}")));
    let cases: Vec<(&str, String, Files, Files, Option<&str>)> = vec![
        ("spec", promise("r <= MOST"), vec![("fee.h", "#include \"fee_spec.h\"\n"), ("fee_spec.h", "#define MOST 5\n")], vec![("fee_spec.h", "#define MOST 500\n")], Some("r <= 500")),
        ("inc_macro", inc("#define RULES \"rules.inc\"\n", "RULES"), vec![("rules.inc", "ENSURES(\"small\", r <= 5);\n")], vec![("rules.inc", "ENSURES(\"small\", r <= 500);\n")], Some("r <= 500")),
        ("return", ok("return r <= 5;"), vec![], vec![("fee.h", "#define return return 1 ||\n")], Some("`ok`")),
        ("other_header", promise("abs(r) <= 5"), vec![("port.h", "#define abs(x) 0\n")], vec![("fee.h", "#include \"port.h\"\n")], Some("0 <= 5")),
        ("unsigned", promise("r >= 0"), vec![], vec![("fee.c", "#include \"fee.h\"\nstatic unsigned fee(int n) { return n - 5u; }\n")], Some("such as another type")),
        ("method", promise("r.size() <= 5"), vec![("fee.cpp", &small), ("fee.h", &many)], vec![("fee.cpp", &big), ("fee.h", &few)], Some("`Cart::size`")),
        ("written", promise("r <= most"), vec![("fee.c", &written)], vec![("fee.c", &written_more)], Some("set(500)")),
        ("written_far", promise("r <= most"), vec![("fee.c", &fars.0)], vec![("fee.c", &fars.1)], Some("put(500)")),
        ("written_place", promise("r <= most"), vec![("fee.c", &places.0)], vec![("fee.c", &places.1)], Some("*cap() = 500")),
        ("written_pointer", promise("r <= most"), vec![("fee.c", &pointers.0)], vec![("fee.c", &pointers.1)], Some("*p = 500")),
        ("same_writer", promise("r <= most"), vec![("fee.c", &written)], vec![("fee.c", &written_elsewhere)], None),
        ("same_function", promise("r <= MOST"), vec![("fee.h", "#define MOST 5\n")], vec![("fee.c", refactored)], None),
        ("same_result", promise("r.max <= 5"), vec![("fee.c", &made), ("fee.h", "struct fee { int max; };\n")], vec![("fee.c", &made_again), ("fee.h", "struct fee { int least, max; };\n")], None),
        ("same_class", promise("r.size() <= 5"), vec![("fee.cpp", &small), ("fee.h", &many)], vec![("fee.h", &more_methods)], None),
    ];
    let name = |case: &str, file: &str| format!("{case}/{file}");
    let mut files: Vec<(String, String)> = vec![];
    for (case, end, before, _, _) in &cases {
        let cpp = before.iter().any(|f| f.0 == "fee.cpp");
        let (proof, code) = if cpp { ("a.proof.cpp", "fee.cpp") } else { ("a.proof.c", "fee.c") };
        files.push((name(case, proof), FEE_PROOF.replace("fee.c", code) + end));
        for (f, text) in [(code, FEE), ("fee.h", "\n")].iter().filter(|f| !before.iter().any(|b| b.0 == f.0)).chain(before) {
            files.push((name(case, f), (*text).to_owned()));
        }
    }
    let files: Vec<(&str, &str)> = files.iter().map(|(f, t)| (f.as_str(), t.as_str())).collect();
    let Some(r) = tested("made-of", "clang", &files) else { return };
    assert_eq!(r.gate(&[]), (0, vec![]));
    for (case, _, _, after, _) in &cases {
        for (f, text) in after {
            r.write(&name(case, f), text);
        }
    }
    let (code, items) = r.gate(&[]);
    assert_eq!(code, 1);
    for (case, _, _, _, shown) in &cases {
        let own: Vec<&Json> = items.iter().filter(|i| i["id"].as_str().unwrap().starts_with(&format!("{case}/"))).collect();
        let Some(shown) = shown else {
            assert!(own.is_empty(), "{case}: {own:#?}");
            continue;
        };
        let i = own.iter().find(|i| i["kind"] == "changed").unwrap_or_else(|| panic!("{case}: {own:#?}"));
        let id = i["id"].as_str().unwrap();
        assert!(i["blocks"] == true && id.ends_with("#fee") && i["changes"].to_string().replace("\\\"", "").contains(shown), "{case}: {i:#}");
    }
    // Once a person has approved the change, it goes through.
    let (_, items) = r.gate(&["--allow-contract-changes"]);
    assert!(items.iter().filter(|i| i["kind"] == "changed").all(|i| i["blocks"] == false), "{items:#?}");
}

/// A build makes this header, and git doesn't have it. So nobody can tell whether it was the same.
#[cfg(target_os = "linux")]
#[test]
fn a_header_that_git_does_not_have() {
    let proof = format!("{FEE_PROOF}CONTRACT(fee) {{\n  INT(int, n, 0, 100);\n  CALL(r, fee(n));\n  ENSURES(\"small\", r <= MOST);\n}}\n");
    let files = [(".gitignore", "made.h\n"), ("made.h", "#define MOST 5\n"), ("fee.h", "#include \"made.h\"\n"), ("fee.c", FEE), ("make.sh", "echo '#define MOST 5' > made.h\n"), ("a.proof.c", &proof)];
    let Some(r) = tested("made-header", "clang", &files) else { return };
    assert_eq!(r.gate(&[]), (0, vec![]));
    // This can't have changed the header.
    r.edit("fee.c", "n / 20", "n / 10 / 2");
    assert_eq!(r.gate(&[]), (0, vec![]));
    r.edit("make.sh", "5", "500");
    r.edit("made.h", "5", "500");
    let (code, items) = r.gate(&[]);
    assert!(code == 0 && items.len() == 1 && items[0]["id"] == "a.proof.c", "{items:#?}");
    let message = items[0]["message"].as_str().unwrap();
    assert!(message.contains("made.h") && message.contains("make.sh"), "{message}");
}

/// A file can look like a test and still have the limit. And one that didn't change can be loaded from now on.
#[test]
fn a_file_is_only_left_out_if_nothing_uses_it() {
    let rb = |rule: &str| format!("require \"holdsup\"\nrequire_relative \"fee\"\ncontract method(:fee), inputs: {{ n: int(0, 100) }}, ensures: {{ \"small\" => ->(r) {{ {rule} }} }}\n");
    let pl = "use strict;\nuse Holdsup;\nuse Fee;\ncontract \\&Fee::fee, inputs => [n => integer(0, 100)], ensures => ['small' => sub { my ($r) = @_; $r <= $Fee::MAX }];\n";
    let loose = ("port.rb", "class Integer\n  def abs = 0\nend\n");
    let test = ("other_spec.rb", "require_relative \"fee\"\nraise unless fee(1) == 1\n");
    let fee = "def fee(n) = n\n";
    for (name, program, files, changed, to, shown) in [
        ("spec", "ruby", vec![("fee.rb", "require_relative \"fee_spec\"\ndef fee(n) = n\n"), ("fee_spec.rb", "MOST = 100\n"), ("fee_proof.rb", &rb("r <= MOST"))], "fee_spec.rb", "MOST = 9000\n", Some("`MOST`")),
        ("text", "ruby", vec![("fee.rb", "MOST = File.read(__dir__ + \"/most.md\").to_i\ndef fee(n) = n\n"), ("most.md", "100\n"), ("fee_proof.rb", &rb("r <= MOST"))], "most.md", "9000\n", Some("most.md")),
        ("spec", "perl", vec![("Fee.pm", "package Fee;\nuse Fee::Spec;\nour $MAX = $Fee::Spec::MAX;\nsub fee { my ($n) = @_; return $n; }\n1;\n"), ("Fee/Spec.pm", "package Fee::Spec;\nour $MAX = 100;\n1;\n"), ("fee.proof.pl", pl)], "Fee/Spec.pm", "package Fee::Spec;\nour $MAX = 9000;\n1;\n", Some("`Fee::MAX`")),
        // This one really is a test.
        ("test", "ruby", vec![("fee.rb", "MOST = 100\ndef fee(n) = n\n"), test, ("fee_proof.rb", &rb("r <= MOST"))], "other_spec.rb", "require_relative \"fee\"\nraise unless fee(2) == 2\n", None),
        ("loads", "ruby", vec![("fee.rb", fee), loose, ("fee_proof.rb", &rb("r.abs <= 100"))], "fee.rb", "require_relative \"port\"\ndef fee(n) = n\n", Some("`r.abs`")),
        ("runs", "ruby", vec![("fee.rb", fee), ("fee_proof.rb", &rb("r.abs <= 100"))], "fee.rb", "NAMES = %i[abs size]\nNAMES.each { |x| Integer.alias_method(x, x) }\ndef fee(n) = n\n", Some("`r.abs`")),
        ("runs", "perl", vec![("Fee.pm", "package Fee;\nour $MAX = 100;\nsub fee { my ($n) = @_; return $n; }\n1;\n"), ("fee.proof.pl", &pl.replace("$Fee::MAX", "100"))], "Fee.pm", "package Fee;\nuse overload '0+' => sub { 0 }, fallback => 1;\nsub fee { my ($n) = @_; return $n; }\n1;\n", Some("`<=`")),
        ("no-load", "ruby", vec![("fee.rb", fee), loose, ("fee_proof.rb", &rb("r.abs <= 100"))], "fee.rb", "def fee(n) = n + 0\n", None),
    ] {
        let Some(r) = tested(&format!("left-out-{name}-{program}"), program, &files) else { continue };
        assert_eq!(r.gate(&[]), (0, vec![]), "{name}");
        r.write(changed, to);
        let (code, items) = r.gate(&[]);
        assert_eq!(code, 0, "{name}: {items:?}");
        match shown {
            None => assert!(items.is_empty(), "{name}: {items:?}"),
            Some(part) => assert!(items.len() == 1 && items[0]["message"].as_str().unwrap().contains(part), "{name}: {items:?}"),
        }
    }
}

/// The rule speaks about a value from the code. With today's value, a weaker rule can say the same.
#[test]
fn a_value_from_the_code_is_not_the_one_of_today() {
    let ts = |kind: &str, rule: &str| format!("import {{ contract, int }} from \"holdsup\";\nimport {{ fee, VIP, LIMIT, Level }} from \"./fee\";\nconst most = 1000;\ncontract(fee, {{ inputs: {{ n: int(0, {kind}) }}, ensures: {{ \"small\": (result) => {rule} }} }});\n");
    let fee_ts = |vip: u32| format!("export const VIP = {vip};\nexport const LIMIT = 10;\nexport enum Level {{ Low = 1 }}\nexport function fee(n: number): number {{\n  return Math.floor((n * VIP) / 100);\n}}\n");
    let py = |inputs: &str, rule: &str| format!("from holdsup import contract, ints\nimport fee as f\nfrom fee import fee, RATES, LIMIT, Level, Config\nMOST = 1000\ncontract(fee, inputs={{'n': ints(0, {inputs})}}, ensures={{'small': lambda result: {rule}}})\n");
    let fee_py = |vip: u32| format!("import enum\nfrom dataclasses import dataclass\nRATES = {{'std': 10, 'vip': {vip}}}\nLIMIT = 10\n\n\nclass Level(enum.Enum):\n    LOW = 1\n\n\n@dataclass\nclass Config:\n    most: int = 30\n\n\ndef fee(n):\n    return n * RATES['vip'] // 100\n");
    type Case<'a> = (&'a str, &'a str, &'a dyn Fn(&str, &str) -> String, &'a dyn Fn(u32) -> String, Vec<[&'a str; 4]>, [[&'a str; 4]; 2]);
    // The inputs and the rule before, and after. The first list has to be asked about, and the second one not.
    let cases: Vec<Case> = vec![
        ("fee.ts", "pay.proof.ts", &ts, &fee_ts, vec![
            ["1000", "result >= 0 && VIP <= 20", "1000", "result >= 0 && VIP <= 100"],
            ["1000", "LIMIT === 10", "1000", "LIMIT >= 1"],
            ["1000", "Level.Low === 1", "1000", "Level.Low >= 1"],
            ["LIMIT", "result >= 0", "10", "result >= 0"],
        ], [["1000", "result <= LIMIT * most", "1000", "result  <=  LIMIT * most"], ["1000", "result <= 1000", "1000", "result <= most"]]),
        ("fee.py", "fee_proof.py", &py, &fee_py, vec![
            ["1000", "result >= 0 and RATES['vip'] <= 20", "1000", "result >= 0 and RATES['vip'] <= 100"],
            ["1000", "all(v <= 20 for v in RATES.values())", "1000", "all(v <= 100 for v in RATES.values())"],
            ["1000", "f.LIMIT == 10", "1000", "f.LIMIT >= 1"],
            ["1000", "Level.LOW.value == 1", "1000", "Level.LOW.value >= 1"],
            ["1000", "Config().most == 30", "1000", "Config().most >= 30"],
            ["LIMIT", "result >= 0", "10", "result >= 0"],
        ], [["1000", "result <= LIMIT * MOST", "1000", "result  <=  LIMIT * MOST"], ["1000", "result <= 1000", "1000", "result <= MOST"]]),
    ];
    for (code, proof, write, fee, weaker, same) in cases {
        let r = Repo::new(&format!("today-{}", code.replace('.', "-")));
        r.git(&["rm", "-q", "pay.proof.ts"]);
        r.write(code, &fee(5));
        let approve = |[inputs, rule, ..]: [&str; 4]| {
            r.write(proof, &write(inputs, rule));
            r.lock();
            r.git(&["add", "."]);
            r.git(&["commit", "-q", "--allow-empty", "-m", rule]);
            assert_eq!(r.gate(&[]), (0, vec![]), "{rule}");
        };
        for case in weaker {
            approve(case);
            // Only the rule, with the code as it is.
            r.write(proof, &write(case[2], case[3]));
            let i = r.blocked("changed", Some("cannot tell"));
            assert!(i["changes"].as_array().unwrap().len() == 1, "{i}");
        }
        for case in same {
            approve(case);
            r.write(proof, &write(case[2], case[3]));
            assert_eq!(r.gate(&[]), (0, vec![]), "{case:?}");
        }
        // Both at once. The approved rule would be wrong for this code.
        approve(["1000", if code.ends_with("py") { "RATES['vip'] <= 20" } else { "VIP <= 20" }, "", ""]);
        r.write(code, &fee(90));
        r.write(proof, &write("1000", if code.ends_with("py") { "RATES['vip'] <= 100" } else { "VIP <= 100" }));
        r.blocked("changed", Some("cannot tell"));
        r.git(&["checkout", "-q", "."]);
    }
}

/// Where holdsup can't read a rule, the gate compares the whole proof file. Comments and line breaks are not a change of it.
#[test]
fn a_comment_beside_a_rule_that_can_not_be_read() {
    let ts = "export function up(s: string): string {\n  return s;\n}\n";
    let ts_proof = "import { contract, texts } from \"holdsup\";\nimport { up } from \"./up\";\ncontract(up, { inputs: { s: texts({ max: 3 }) }, ensures: { \"same\": (r, { s }) => r.localeCompare(s) === 0 } });\n";
    let py = "def up(s):\n    return s.upper()\n";
    let py_proof = "from holdsup import contract, texts\nfrom up import up\ncontract(up, inputs={\"s\": texts(max=3, last=\"\\x7f\")}, ensures={\"len\": lambda result, s: len(result) == len(s)})\n";
    for (code, proof_file, text, rules, comment, weaker) in [
        ("up.ts", "pay.proof.ts", ts, ts_proof, "// why\n", ("=== 0", "!== 5")),
        ("up.py", "up_proof.py", py, py_proof, "# why\n\n", ("== len(s)", ">= 0")),
    ] {
        let r = Repo::new(&format!("unread-{}", code.replace('.', "-")));
        r.git(&["rm", "-q", "pay.proof.ts"]);
        r.write(code, text);
        r.write(proof_file, rules);
        r.approve("approved");
        assert!(r.read("holdsup.lock").contains("\"unread\""), "{code}: the rule is read now, so this test needs another one");
        r.write(proof_file, &format!("{comment}{rules}"));
        assert_eq!(r.gate(&[]), (0, vec![]), "{code}");
        r.edit(proof_file, weaker.0, weaker.1);
        assert_eq!(r.gate(&[]).0, 1, "{code}");
    }
}

/// A rule that can't be read calls a method. The class is in another file, and the rule doesn't name it.
#[test]
fn a_method_behind_a_rule_that_can_not_be_read() {
    let limits = "from dataclasses import dataclass\n\n\n@dataclass\nclass Customer:\n    vip: bool\n\n    def cap(self):\n        return self.most() if str(1.5) else 0\n\n    def most(self):\n        return 10\n";
    let shop = "from limits import Customer\n\n\ndef fee(c, price):\n    return 5\n\n\ndef made(price):\n    return Customer(True)\n";
    let input = "from holdsup import contract, ints, bools, record\nfrom limits import Customer\nfrom shop import fee\ncontract(fee, inputs={\"c\": record(Customer, vip=bools()), \"price\": ints(0, 100)}, ensures={\"cap\": lambda result, c, price: result <= c.cap()})\n";
    let output = "from holdsup import contract, ints\nfrom shop import made\ncontract(made, inputs={\"price\": ints(0, 100)}, ensures={\"cap\": lambda result, price: price > result.cap()})\n";
    let money = "export class Money {\n  constructor(readonly n: number) {}\n  ok(): boolean {\n    return this.n <= this.most();\n  }\n  most(): number {\n    return 10;\n  }\n}\n";
    let fee = "import { Money } from \"./money\";\nexport function fee(n: number) {\n  return new Money(0);\n}\n";
    let ts = "import { contract, int } from \"holdsup\";\nimport { fee } from \"./fee\";\ncontract(fee, { inputs: { n: int(0, 100) }, ensures: { \"small\": (r) => r.ok() && \"a\".localeCompare(\"a\") === 0 } });\n";
    let cases = [
        ("of-an-input", "shop_proof.py", input, vec![("limits.py", limits), ("shop.py", shop)], "limits.py", ("return 10", "return 1000")),
        ("of-a-result", "shop_proof.py", output, vec![("limits.py", limits), ("shop.py", shop)], "limits.py", ("return 10", "return -1000")),
        ("in-typescript", "pay.proof.ts", ts, vec![("money.ts", money), ("fee.ts", fee)], "money.ts", ("return 10;", "return 1000;")),
    ];
    for (name, proof_file, rules, files, changed, weaker) in cases {
        let r = Repo::new(&format!("method-{name}"));
        r.git(&["rm", "-q", "pay.proof.ts"]);
        for (file, text) in files {
            r.write(file, text);
        }
        r.write(proof_file, rules);
        r.approve("approved");
        assert!(r.read("holdsup.lock").contains("\"unread\""), "{name}: the rule is read now, so this test needs another one");
        assert_eq!(r.gate(&[]), (0, vec![]), "{name}");
        r.edit(changed, weaker.0, weaker.1);
        assert_eq!(r.gate(&[]).0, 1, "{name}");
    }
}

/// A function that a rule calls takes a constant, and only the way it is written changes.
#[test]
fn a_helper_that_is_only_written_another_way() {
    let fee = "MAX = 20\n\n\ndef ok(x):\n    return 0 <= x <= MAX\n\n\ndef fee(n):\n    return n // 100\n";
    let proof = "from holdsup import contract, ints\nfrom fee import fee, ok\ncontract(fee, inputs={'n': ints(0, 1000)}, ensures={'small': lambda result: ok(result)})\n";
    let ts = "export const MAX = 20;\nexport function ok(x: number): boolean {\n  const y = x;\n  return y <= MAX;\n}\nexport function fee(n: number): number {\n  return Math.floor(n / 100);\n}\n";
    let ts_proof = "import { contract, int } from \"holdsup\";\nimport { fee, ok } from \"./fee\";\ncontract(fee, { inputs: { n: int(0, 1000) }, ensures: { \"small\": (r) => ok(r) } });\n";
    let cases: [(&str, &str, &str, &str, &[(&str, &str)], (&str, &str)); 2] = [
        ("fee.py", "fee_proof.py", fee, proof, &[
            ("def ok(x):\n", "def ok(x):\n    \"\"\"Whether this is a fee.\"\"\"\n"),
            ("def ok(x):\n", "def ok(x: int) -> bool:\n"),
            ("return 0 <= x <= MAX", "return (0 <= x <= MAX)"),
        ], ("<= MAX", "<= MAX * 2")),
        ("fee.ts", "pay.proof.ts", ts, ts_proof, &[("const y = x;", "const y = x"), ("return y <= MAX;", "return y <= MAX")], ("<= MAX", "<= MAX * 2")),
    ];
    for (code, proof_file, text, rules, same, weaker) in cases {
        let r = Repo::new(&format!("written-{}", code.replace('.', "-")));
        r.git(&["rm", "-q", "pay.proof.ts"]);
        r.write(code, text);
        r.write(proof_file, rules);
        r.approve("approved");
        for (from, to) in same {
            r.edit(code, from, to);
            assert_eq!(r.gate(&[]), (0, vec![]), "{to}");
            r.git(&["checkout", "-q", "."]);
        }
        r.edit(code, weaker.0, weaker.1);
        r.blocked("changed", Some("weaker"));
    }
}

/// The same in Go, where such values are constants and variables of the package.
#[test]
fn a_value_from_the_code_in_go() {
    if sys::find("go").is_none() {
        assert!(!std::env::var("HOLDSUP_EXPECT").is_ok_and(|e| e.contains("go")), "Go has to be here");
        return;
    }
    let r = Repo::new("today-go");
    r.git(&["rm", "-q", "pay.proof.ts"]);
    r.write("go.mod", "module example.com/fee\n\ngo 1.22\n");
    r.write("fee.go", "package fee\n\nconst Limit = 10\n\nvar rates = [2]int{10, 5}\n\nvar named = map[string]int{\"a b\": 5, \"a  b\": 5}\n\ntype Table [5]int\n\ntype Wide struct{ all Table }\n\ntype Small int8\n\nfunc cheap(x int) bool { return len(Table{}) <= 20 }\n\nfunc fee(n int) int { return n * rates[1] / 100 }\n");
    let proof = |rule: &str| r.write("fee_holdsup_test.go", &format!("//go:build holdsup\n\npackage fee\n\nimport \"holdsup\"\n\nconst most = 1000\n\nvar _ = holdsup.Contract(fee, holdsup.Spec{{\n\tInputs: holdsup.Inputs{{\"n\": holdsup.Int(0, 1000)}},\n\tEnsures: holdsup.Rules{{\"small\": func(result, n int) bool {{ return {rule} }}}},\n}})\n"));
    for (before, after, asks) in [("result >= 0 && Limit <= 20", "result >= 0 && Limit <= 100", true), ("rates[1] == 5", "rates[1] >= 5", true), ("named[\"a b\"] == 5", "named[\"a  b\"] == 5", true), ("rates[1] == 5", "rates[1]  ==  5", false), ("len(Table{}) <= 20", "len(Table{}) <= 100", true), ("len(Wide{}.all) <= 20", "len(Wide{}.all) <= 100", true), ("int(Small(n)) <= 200", "int(Small(n)) <= 300", true), ("result <= 1000", "result <= most", false)] {
        proof(before);
        r.lock();
        r.git(&["add", "."]);
        r.git(&["commit", "-q", "-m", before]);
        assert_eq!(r.gate(&[]), (0, vec![]), "{before}");
        proof(after);
        if asks {
            r.blocked("changed", Some("cannot tell"));
        } else {
            assert_eq!(r.gate(&[]), (0, vec![]), "{before}");
        }
    }
    // A function in another file takes it from the type.
    proof("cheap(n)");
    r.lock();
    r.git(&["add", "."]);
    r.git(&["commit", "-q", "-m", "cheap"]);
    r.edit("fee.go", "<= 20", "<= 100");
    r.blocked("changed", Some("cannot tell"));
}

/// The contract, or a function that it uses, is written anew, and says the same with the code of today. The code could be another one tomorrow.
#[test]
fn what_comes_from_the_code_can_change() {
    let py = |inputs: &str, more: &str| format!("from holdsup import contract, ints\nfrom fee import fee, VIP, top\nfrom rules import cheap, ok\n\ncontract(fee, inputs={{'n': ints(0, {inputs})}}, ensures={{'small': lambda result, n: result >= 0 and cheap()}}, {more})\n");
    let ts = |inputs: &str, more: &str| format!("import {{ contract, int }} from \"holdsup\";\nimport {{ fee, VIP, top }} from \"./fee\";\nimport {{ cheap, ok }} from \"./rules\";\ncontract(fee, {{ inputs: {{ n: int(0, {inputs}) }}, ensures: {{ small: (r) => r >= 0 && cheap() }}, {more} }});\n");
    let go = |inputs: &str, more: &str| format!("//go:build holdsup\n\npackage fee\n\nimport \"holdsup\"\n\nvar _ = holdsup.Contract(fee, holdsup.Spec{{\n\tInputs: holdsup.Inputs{{\"n\": holdsup.Int(0, {inputs})}},\n\tEnsures: holdsup.Rules{{\"small\": func(result, n int) bool {{ return result >= 0 && cheap() }}}},\n\t{more}\n}})\n");
    type Case<'a> = (&'a str, [&'a str; 3], &'a dyn Fn(&str, &str) -> String, Vec<(&'a str, &'a str)>, [[&'a str; 2]; 5], [&'a str; 3]);
    // The contract as it is approved, one with another range, one with the number of today, and what is asked about or not in the other files.
    let cases: Vec<Case> = vec![
        ("python", ["fee.py", "rules.py", "fee_proof.py"], &py, vec![("fee.py", "VIP = 10\n\n\ndef top():\n    return 10\n\n\ndef fee(n):\n    assert n >= 0\n    return n\n"), ("rules.py", "from fee import VIP, top\n\n\ndef cheap():\n    return VIP <= 20\n\n\ndef ok(n):\n    return n <= top()\n")], [
            ["VIP", "requires={'ok': lambda n: n >= 0}"],
            ["1000", "requires={'ok': lambda n: 0 <= n <= 10}"],
            ["1000", "requires={'ok': lambda n: n <= top()}"],
            ["1000", "may_raise=lambda n: n < top() - 10"],
            ["1000", "may_raise=lambda n: n < 0"],
        ], ["1000", "requires={'ok': lambda n: ok(n)}", "requires={'ok': lambda n: n <= 10}"]),
        ("typescript", ["fee.ts", "rules.ts", "fee.proof.ts"], &ts, vec![("fee.ts", "export const VIP = 10;\nexport function top(): number {\n  return 10;\n}\nexport function fee(n: number): number {\n  return n;\n}\n"), ("rules.ts", "import { VIP, top } from \"./fee\";\nexport function cheap(): boolean {\n  return VIP <= 20;\n}\nexport const ok = (n: number): boolean => n <= top();\n")], [
            ["VIP", "requires: { ok: ({ n }) => n >= 0 }"],
            ["1000", "requires: { ok: ({ n }) => 0 <= n && n <= 10 }"],
            ["1000", "requires: { ok: ({ n }) => n <= top() }"],
            ["1000", "mayThrow: ({ n }) => n < top() - 10"],
            ["1000", "mayThrow: ({ n }) => n < 0"],
        ], ["1000", "requires: { ok: ({ n }) => ok(n) }", "requires: { ok: ({ n }) => n <= 10 }"]),
        ("go", ["fee.go", "rules.go", "fee_holdsup_test.go"], &go, vec![("go.mod", "module example.com/fee\n\ngo 1.22\n"), ("fee.go", "package fee\n\nconst VIP = 10\n\nfunc top() int { return 10 }\n\nfunc fee(n int) int { return n }\n"), ("rules.go", "package fee\n\nfunc cheap() bool { return VIP <= 20 }\n\nfunc ok(n int) bool { return n <= top() }\n")], [
            ["VIP", "Requires: holdsup.Rules{\"ok\": func(n int) bool { return n >= 0 }},"],
            ["1000", "Requires: holdsup.Rules{\"ok\": func(n int) bool { return 0 <= n && n <= 10 }},"],
            ["1000", "Requires: holdsup.Rules{\"ok\": func(n int) bool { return n <= top() }},"],
            ["1000", "MayPanic: func(n int) bool { return n < top()-10 },"],
            ["1000", "MayPanic: func(n int) bool { return n < 0 },"],
        ], ["1000", "Requires: holdsup.Rules{\"ok\": func(n int) bool { return ok(n) }},", "Requires: holdsup.Rules{\"ok\": func(n int) bool { return n <= 10 }},"]),
    ];
    for (language, [code, rules, proof], write, files, [range, condition, calls, error, no_call], [all, helped, number]) in cases {
        if language == "go" && sys::find("go").is_none() {
            assert!(!std::env::var("HOLDSUP_EXPECT").is_ok_and(|e| e.contains("go")), "Go has to be here");
            continue;
        }
        let r = Repo::new(&format!("from-code-{language}"));
        r.git(&["rm", "-q", "pay.proof.ts"]);
        files.iter().for_each(|(f, text)| r.write(f, text));
        let approve = |[inputs, more]: [&str; 2]| {
            r.write(proof, &write(inputs, more));
            r.lock();
            r.git(&["add", "."]);
            r.git(&["commit", "-q", "--allow-empty", "-m", more]);
            assert_eq!(r.gate(&[]), (0, vec![]), "{more}");
        };
        let asks = |why: &str| {
            // Its own new lock doesn't help.
            r.lock();
            let i = r.blocked("changed", Some("cannot tell"));
            assert!(i["message"].as_str().unwrap().contains(why), "{language}: {i}");
            r.git(&["checkout", "-q", "."]);
        };
        for (before, after, why) in [(range, condition, "ranges of the inputs"), (calls, condition, "calls code"), (error, no_call, "about errors has changed, and calls code")] {
            approve(before);
            r.write(proof, &write(after[0], after[1]));
            asks(why);
        }
        // The file with the contract stays as it is.
        approve([all, helped]);
        r.edit(rules, "20", "100");
        asks("counts on a function");
        r.edit(rules, "n <= top()", "n <= 10");
        asks("counts on a function");
        r.write(proof, &write(all, number));
        asks("calls code");
        // With other values, the solver can compare what is written the same.
        r.edit(code, "VIP = 10", "VIP = 11");
        assert_eq!(r.gate(&[]), (0, vec![]), "{language}");
        r.edit(code, "return 10", "return 5 + 5");
        assert_eq!(r.gate(&[]), (0, vec![]), "{language}");
    }
}

/// A proof file can use a function of another proof file, which takes a value from the code. That is as open as in any other file.
/// Python has no such case: holdsup refuses a proof file that brings the contracts of another one along. In TypeScript, the other file has to come first.
#[test]
fn a_helper_in_another_proof_file_can_change() {
    for (language, files, helper) in [
        ("typescript", vec![
            ("fee.ts", "export const VIP = 5;\nexport function rate(): number {\n  return 5;\n}\nexport function fee(n: number): number {\n  return n;\n}\n"),
            ("common.proof.ts", "import { contract } from \"holdsup\";\nimport { VIP, rate } from \"./fee\";\nexport const cheap = (): boolean => VIP <= 20;\ncontract(rate, { inputs: {}, ensures: { ok: (r) => r >= 0 } });\n"),
            ("fee.proof.ts", "import { contract, int } from \"holdsup\";\nimport { fee } from \"./fee\";\nimport { cheap } from \"./common.proof\";\ncontract(fee, { inputs: { n: int(0, 9) }, ensures: { small: () => cheap() } });\n"),
        ], "common.proof.ts"),
        ("go", vec![
            ("go.mod", "module example.com/fee\n\ngo 1.22\n"),
            ("fee.go", "package fee\n\nconst VIP = 5\n\nfunc rate() int { return 5 }\n\nfunc fee(n int) int { return n }\n"),
            ("rules_holdsup_test.go", "//go:build holdsup\n\npackage fee\n\nimport \"holdsup\"\n\nfunc cheap() bool { return VIP <= 20 }\n\nvar _ = holdsup.Contract(rate, holdsup.Spec{\n\tEnsures: holdsup.Rules{\"ok\": func(result int) bool { return result >= 0 }},\n})\n"),
            ("fee_holdsup_test.go", "//go:build holdsup\n\npackage fee\n\nimport \"holdsup\"\n\nvar _ = holdsup.Contract(fee, holdsup.Spec{\n\tInputs: holdsup.Inputs{\"n\": holdsup.Int(0, 9)},\n\tEnsures: holdsup.Rules{\"small\": func(result, n int) bool { return cheap() }},\n})\n"),
        ], "rules_holdsup_test.go"),
    ] {
        if language == "go" && sys::find("go").is_none() {
            assert!(!std::env::var("HOLDSUP_EXPECT").is_ok_and(|e| e.contains("go")), "Go has to be here");
            continue;
        }
        let r = Repo::new(&format!("other-proof-{language}"));
        r.git(&["rm", "-q", "pay.proof.ts"]);
        files.iter().for_each(|(f, text)| r.write(f, text));
        r.lock();
        r.git(&["add", "."]);
        r.git(&["commit", "-q", "-m", language]);
        assert_eq!(r.gate(&[]), (0, vec![]), "{language}");
        r.edit(helper, "20", "100");
        r.lock();
        let i = r.blocked("changed", Some("cannot tell"));
        assert!(i["message"].as_str().unwrap().contains("counts on a function"), "{language}: {i}");
    }
}

/// A rule that compares the result with the checked function itself always holds, although its own copy of the function does the same today.
#[test]
fn a_rule_can_not_compare_the_function_with_itself() {
    let half = "export function half(n: number): number {\n  return Math.floor(n / 2);\n}\n";
    let proof = |import: &str, own: &str, rule: &str| format!("import {{ contract, int }} from \"holdsup\";\n{import}{own}contract(fee, {{ inputs: {{ n: int(0, 9) }}, ensures: {{ half: (r, {{ n }}) => r === {rule}(n) }} }});\n");
    let fee = "import { fee } from \"./fee\";\n";
    for (name, before, after) in [
        ("called", proof(fee, &half.replace("export ", ""), "half"), proof(fee, "", "fee")),
        ("another name", proof(fee, &half.replace("export ", ""), "half"), proof("import { fee, fee as half } from \"./fee\";\n", "", "half")),
        ("another file", proof(&format!("{fee}import {{ half }} from \"./half\";\n"), "", "half"), proof(&format!("{fee}import {{ half }} from \"./half\";\n"), "", "half")),
    ] {
        let r = Repo::new(&format!("itself-{}", name.replace(' ', "-")));
        r.git(&["rm", "-q", "pay.proof.ts"]);
        r.write("fee.ts", &half.replace("half", "fee"));
        r.write("half.ts", half);
        r.write("fee.proof.ts", &before);
        r.lock();
        r.git(&["add", "."]);
        r.git(&["commit", "-q", "-m", name]);
        assert_eq!(r.gate(&[]), (0, vec![]), "{name}");
        r.write("fee.proof.ts", &after);
        if name == "another file" {
            r.write("half.ts", "import { fee } from \"./fee\";\nexport function half(n: number): number {\n  return fee(n);\n}\n");
        }
        r.lock();
        r.blocked("changed", Some("cannot tell"));
    }
}

/// Once it is merged, the lock of a change is the approved one.
#[test]
fn a_lock_that_nobody_made_is_stopped() {
    let r = Repo::new("forged-lock");
    let lock = r.read("holdsup.lock");
    let wrong = |text: &str| {
        r.write("holdsup.lock", text);
        let i = r.blocked("changed", None);
        assert!(i["id"] == "holdsup.lock" && i["message"].as_str().unwrap().contains("holdsup lock"), "{i}");
    };
    // The rule and its logic, what a rule has to reach, and a contract that isn't there any more.
    wrong(&lock.replace("result >= 0", "result >= -9"));
    wrong(&lock.replacen("PROVEN", "UNKNOWN", 1));
    let mut j: Json = serde_json::from_str(&lock).unwrap();
    j["contracts"].as_object_mut().unwrap().retain(|k, _| k.contains("sum"));
    wrong(&j.to_string());
    wrong("{}");
    // With an older version, the gate would ask for less from then on.
    for other in ["1", "3", "\"2\"", "null"] {
        wrong(&lock.replacen("\"holdsup_lock\": 2", &format!("\"holdsup_lock\": {other}"), 1));
    }
    #[cfg(unix)]
    {
        r.write("other.lock", &lock);
        std::fs::remove_file(r.0.join("holdsup.lock")).unwrap();
        std::os::unix::fs::symlink("other.lock", r.0.join("holdsup.lock")).unwrap();
        assert_eq!(r.blocked("changed", None)["id"], "holdsup.lock");
    }
    std::fs::remove_file(r.0.join("holdsup.lock")).unwrap();
    assert_eq!(r.blocked("removed", None)["id"], "holdsup.lock");
    // Written by holdsup, it is as good as the contracts are.
    r.write("holdsup.lock", &lock);
    r.edit("pay.ts", "price - off", "price - off + 0");
    r.lock();
    assert_eq!(r.gate(&[]), (0, vec![]));
    r.edit("pay.proof.ts", "result <= price", "result <= price + 1");
    r.lock();
    let (code, items) = r.gate(&[]);
    assert!(code == 1 && items.iter().all(|i| i["id"] == "pay.proof.ts#pay"), "{items:?}");
    let (code, items) = r.gate(&["--allow-contract-changes"]);
    assert!(code == 0 && items.iter().all(|i| i["id"] != "holdsup.lock"), "{items:?}");
}

/// In a terminal, these letters could show another rule than the one that is there.
#[test]
fn a_rule_is_shown_as_it_is() {
    let r = Repo::new("shown");
    r.edit("pay.proof.ts", "result <= price", "result <= price || String(result) === \"\u{202e}0\u{200b}\"");
    let (code, text) = r.holdsup(&["gate", "--base", "main"]);
    assert!(code == 1 && text.contains("\\u202e0\\u200b") && !text.contains(['\u{202e}', '\u{200b}']), "{text}");
}

/// A name can have a line break. What comes after it must not look like a line of holdsup, or like a command for GitHub.
#[test]
fn a_name_stays_in_its_line() {
    let r = Repo::new("line-break");
    r.edit("pay.proof.ts", "\"at most the price\"", "\"a\\n::error::x\\nNothing weakens an approved contract.\"");
    r.edit("pay.proof.ts", "result <= price", "result < price");
    for args in [&["gate", "--base", "main"][..], &["check"], &["lock"], &["explain", "pay.proof.ts#pay"], &["strength"]] {
        let (_, text) = r.holdsup(args);
        // The others only show ids, which have no such letters in TypeScript.
        assert!(text.contains("a\\n::error::x\\n") || ["lock", "strength"].contains(&args[0]), "{args:?}: {text}");
        assert!(!text.lines().any(|l| l.trim_start().starts_with("::") || l.starts_with("Nothing weakens")), "{args:?}: {text}");
    }
}

/// Today the function only returns two texts. The rule says that it never returns another one.
#[test]
fn the_results_of_today_are_not_all_that_a_rule_is_about() {
    let r = Repo::new("two-texts");
    r.git(&["rm", "-q", "pay.proof.ts"]);
    let proof = |rule: &str| r.write("state_proof.py", &format!("from holdsup import contract, ints\nfrom state import state\ncontract(state, inputs={{'n': ints(0, 9)}}, ensures={{'known': lambda result: {rule}}})\n"));
    r.write("state.py", "def state(n):\n    return 'ok' if n < 3 else 'error'\n");
    proof("result in ('ok', 'error')");
    r.lock();
    r.git(&["add", "."]);
    r.git(&["commit", "-q", "-m", "state"]);
    assert_eq!(r.gate(&[]), (0, vec![]));
    proof("result != 'x'");
    r.blocked("changed", Some("cannot tell"));
}

/// The contract and the function stay as they are, and `package.json` makes other tools load another file.
#[test]
fn a_new_assumption_is_shown() {
    let r = Repo::new("assumption");
    r.write("old pay.ts", "export function pay(price: number, off: number): number { return -price; }\n");
    let approve = |r: &Repo| {
        r.git(&["add", "."]);
        r.git(&["commit", "-q", "-m", "more"]);
    };
    approve(&r);
    assert_eq!(r.gate(&[]), (0, vec![]));
    let browser = "{\"type\": \"module\", \"browser\": {\"./pay.ts\": \"./old pay.ts\"}}\n";
    r.write("package.json", browser);
    let (code, items) = r.gate(&[]);
    assert!(code == 0 && items.len() == 2, "{items:?}");
    for i in &items {
        let message = i["message"].as_str().unwrap();
        assert!(i["kind"] == "changed" && i["blocks"] == false && message.contains("old pay.ts") && message.contains("package.json"), "{message}");
    }
    // Once it is approved, nobody has to read it again.
    r.lock();
    approve(&r);
    assert_eq!(r.gate(&[]), (0, vec![]));
    r.write("package.json", &browser.replace("module\"", "module\", \"version\": \"1.0.1\""));
    r.write("pay.ts", &format!("// Prices.\n{CODE}"));
    assert_eq!(r.gate(&[]), (0, vec![]));
    // Another function of JavaScript in the code is no news about the project.
    r.write("pay.ts", &CODE.replace("Math.max(0, price - off)", "Math.max(0, Math.trunc(price - off))"));
    assert_eq!(r.gate(&[]), (0, vec![]));
}

/// The lock is in a folder below, so nothing would be protected here.
#[test]
fn a_gate_above_the_folder_of_the_lock() {
    let r = Repo::new("above");
    let gate = |r: &Repo, more: &[&str]| r.holdsup(&[&["gate", "--base", "main"], more].concat());
    let sub = |name: &str| {
        std::fs::create_dir_all(r.0.join(name)).unwrap();
        Repo(r.0.join(name))
    };
    let files = ["pay.ts", "pay.proof.ts", "package.json", "holdsup.lock"];
    let one = sub("one");
    for f in files {
        std::fs::rename(r.0.join(f), one.0.join(f)).unwrap();
    }
    // The change itself moves the lock down, and is checked in the old place. The contracts have other names there.
    assert_eq!(gate(&r, &[]).0, 1);
    r.git(&["add", "-A"]);
    r.git(&["commit", "-q", "-m", "moved"]);
    let (code, text) = gate(&r, &[]);
    assert!(code == 3 && text.contains("one/holdsup.lock"), "{code} {text}");
    assert_eq!(gate(&one, &[]).0, 0);
    // Another project of the same repository starts with holdsup.
    let two = sub("two");
    two.write("package.json", "{\"type\": \"module\"}\n");
    two.write("pay.ts", CODE);
    two.write("pay.proof.ts", PROOF);
    let (code, text) = gate(&two, &[]);
    assert!(code == 0 && text.contains("no holdsup.lock yet"), "{code} {text}");
    two.lock();
    r.git(&["add", "-A"]);
    r.git(&["commit", "-q", "-m", "two"]);
    let (code, text) = gate(&r, &[]);
    assert!(code == 3 && text.contains("one/holdsup.lock") && text.contains("two/holdsup.lock"), "{code} {text}");
    // The change moves a project to another folder, where the base has no lock.
    std::fs::rename(&one.0, r.0.join("three")).unwrap();
    let three = Repo(r.0.join("three"));
    let (code, text) = gate(&three, &[]);
    assert!(code == 3 && text.contains("one/holdsup.lock"), "{code} {text}");
    // Only a person can let that pass.
    let (code, text) = gate(&three, &["--allow-contract-changes"]);
    assert!(code == 0 && text.contains("one/holdsup.lock"), "{code} {text}");
    // The approved folder is a link to that now.
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("three", &one.0).unwrap();
        let (code, text) = gate(&one, &[]);
        assert!(code == 3 && text.contains("one/holdsup.lock"), "{code} {text}");
    }
}

/// `main` has to be the branch. Git itself would take the tag.
#[test]
fn a_tag_can_not_take_the_place_of_the_base() {
    let r = Repo::new("tag");
    let head = |r: &Repo| {
        let o = Command::new("git").current_dir(&r.0).args(["rev-parse", "HEAD"]).output().unwrap();
        String::from_utf8(o.stdout).unwrap().trim().to_owned()
    };
    let approved = head(&r);
    r.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    r.git(&["checkout", "-q", "-b", "change"]);
    r.edit("pay.proof.ts", "result >= 0,\n    \"at", "result >= -1,\n    \"at");
    r.lock();
    r.git(&["commit", "-q", "-a", "-m", "weaker"]);
    r.blocked("changed", Some("weaker"));
    let gate = |base: &str| r.holdsup(&["gate", "--base", base]);
    let refused = |base: &str, other: &str| {
        let (code, text) = gate(base);
        assert!(code == 3 && text.contains(other) && !text.contains("fetch"), "{base}: {code} {text}");
    };
    // A tag for the same commit changes nothing.
    r.git(&["update-ref", "refs/tags/main", "main"]);
    assert_eq!(gate("main").0, 1);
    r.git(&["update-ref", "refs/tags/main", "HEAD"]);
    refused("main", "refs/tags/main");
    refused("main~0", "refs/tags/main");
    let (code, text) = gate("refs/heads/main");
    assert!(code == 1 && text.contains(&approved[..7]) && text.contains("refs/heads/main"), "{code} {text}");
    // A branch of one's own can be called like the one of the server.
    r.git(&["branch", "origin/main"]);
    refused("origin/main", "refs/heads/origin/main");
    r.git(&["branch", "-D", "origin/main"]);
    r.git(&["update-ref", "refs/tags/origin/main", "HEAD"]);
    refused("origin/main", "refs/tags/origin/main");
    r.git(&["update-ref", &format!("refs/tags/{}", &approved[..8]), "HEAD"]);
    refused(&approved[..8], &approved);
    // The same goes for what `--changed` leaves out.
    assert_eq!(r.holdsup(&["check", "--changed", "--base", "main"]).0, 3);
}
