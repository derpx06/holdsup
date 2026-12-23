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
