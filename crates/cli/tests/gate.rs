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
    r.write("most.go", "package fee\n\nimport \"strings\"\n\nfunc most() int { return strings.Count(strings.Repeat(\"x\", 100), \"x\") }\n");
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
    // The limit comes from another file. Nothing else in the two is worth a line.
    r.edit("fee.c", "return n;", "return n + 0;");
    let (code, items) = r.gate(&[]);
    assert!(code == 0 && items.len() == 1 && items[0]["id"] == "rules/fee_rules.h" && items[0]["message"].as_str().unwrap().contains("uses `MOST`,"), "{items:?}");
    r.edit("rules/limits.h", "100", "1000000");
    let (_, items) = r.gate(&[]);
    let i = items.iter().find(|i| i["id"] == "rules/fee_rules.h").unwrap_or_else(|| panic!("{items:?}"));
    assert!(i["blocks"] == false && i["message"].as_str().unwrap().contains("`MOST`"), "{items:?}");
    r.edit("rules/fee_rules.h", "MOST", "1000000");
    let i = r.gate(&[]).1.into_iter().find(|i| i["id"] == "rules/fee_rules.h").unwrap();
    assert!(i["blocks"] == true && i["kind"] == "changed", "{i}");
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
