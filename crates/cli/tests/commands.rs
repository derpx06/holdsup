//! The commands around `check`: replay and the tests it leaves behind, explain, init, doctor and the MCP server.

use serde_json::{Value as Json, json};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn project(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("commands-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("price.ts"), "export function off(price: number, cut: number): number {\n  return price - cut;\n}\n").unwrap();
    std::fs::write(
        dir.join("price.proof.ts"),
        "import { contract, int } from \"holdsup\";\nimport { off } from \"./price\";\ncontract(off, { inputs: { price: int(0, 9), cut: int(0, 9) }, ensures: { \"it's \\\"never\\\" negative\": (r) => r >= 0, \"a number\": (r) => r === r } });\n",
    )
    .unwrap();
    std::fs::write(dir.join("price.py"), "def off(price: int, cut: int) -> int:\n    return price - cut\n").unwrap();
    std::fs::write(
        dir.join("price_proof.py"),
        "from holdsup import contract, ints\nfrom price import off\n\ncontract(off, inputs={\"price\": ints(0, 9), \"cut\": ints(0, 9)}, ensures={\"never negative\": lambda result: result >= 0})\n",
    )
    .unwrap();
    dir
}

fn holdsup(dir: &Path, args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_holdsup")).current_dir(dir).args(args).output().unwrap();
    (o.status.code().unwrap(), String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned())
}

/// Runs a generated test as a user would, with `holdsup` on the path.
fn passes(dir: &Path, program: &str, args: &[&str]) -> bool {
    // With a drive letter, which Node needs and a Windows program that was built on Linux doesn't have here.
    let bin = std::path::absolute(env!("CARGO_BIN_EXE_holdsup")).unwrap();
    let bin = bin.parent().unwrap();
    let path = std::env::join_paths([bin.to_path_buf()].into_iter().chain(std::env::split_paths(&std::env::var_os("PATH").unwrap()))).unwrap();
    let out = Command::new(program).current_dir(dir).env("PATH", path).args(args).output().unwrap();
    println!("{program}: {}\n{}{}", out.status, String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    out.status.success()
}

#[test]
fn a_failing_input_becomes_a_test_that_passes_once_the_code_is_fixed() {
    let d = project("tests");
    let (code, text, _) = holdsup(&d, &["check"]);
    assert_eq!(code, 1);
    assert!(text.contains(".holdsup/repro/off-1.repro.mjs") && text.contains(".holdsup/repro/off_2_test.py"), "{text}");
    let js = ["--test", ".holdsup/repro/off-1.repro.mjs"];
    let py = "import runpy\nfor k, f in runpy.run_path('.holdsup/repro/off_2_test.py').items():\n    if k.startswith('test_'): f()";
    let python = if cfg!(windows) { "python" } else { "python3" };
    assert!(!passes(&d, "node", &js) && !passes(&d, python, &["-c", py]));
    std::fs::write(d.join("price.ts"), "export function off(price: number, cut: number): number {\n  return Math.max(0, price - cut);\n}\n").unwrap();
    std::fs::write(d.join("price.py"), "def off(price: int, cut: int) -> int:\n    return max(0, price - cut)\n").unwrap();
    assert!(passes(&d, "node", &js) && passes(&d, python, &["-c", py]));
}

#[test]
fn a_saved_input_is_not_picked_up_by_a_test_runner_on_its_own() {
    let d = project("unpicked");
    holdsup(&d, &["check"]);
    for f in std::fs::read_dir(d.join(".holdsup/repro")).unwrap() {
        let name = f.unwrap().file_name().into_string().unwrap();
        // What Vitest, Jest and `node --test` take for a test by its name. pytest leaves hidden folders alone.
        let js = [".test.", ".spec.", "-test.", "_test."].iter().any(|m| name.contains(m));
        assert!(name.ends_with(".py") || !js, "{name}");
    }
}

#[test]
fn doctor_lists_the_tools_even_if_a_proof_file_is_misnamed() {
    let d = project("doctor-misnamed");
    std::fs::write(d.join("strength.rs"), "use holdsup::contract;\ncontract!(f, { inputs: {}, ensures: |r| {} });\n").unwrap();
    let (code, out, err) = holdsup(&d, &["doctor", "--all"]);
    assert!(code == 3 && out.contains("solver") && out.contains("strength.rs"), "{code} {out} {err}");
}

#[test]
fn init_writes_the_test_file_only_once_the_library_is_there() {
    let d = std::env::temp_dir().join(format!("holdsup-init-hook-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("src")).unwrap();
    // Without the library, a test file would break the project's tests.
    std::fs::write(d.join("package.json"), r#"{"type": "module", "devDependencies": {"vitest": "5"}}"#).unwrap();
    let (code, out, _) = holdsup(&d, &["init"]);
    assert!(code == 0 && out.contains("npm install --save-dev holdsup") && !d.join("contracts.test.ts").exists(), "{out}");
    std::fs::write(d.join("package.json"), r#"{"type": "module", "devDependencies": {"vitest": "5", "holdsup": "0.1.0"}}"#).unwrap();
    let (code, out, _) = holdsup(&d, &["init"]);
    assert!(code == 0 && out.contains("Wrote contracts.test.ts") && out.contains("price.proof.ts"), "{out}");
    let hook = std::fs::read_to_string(d.join("contracts.test.ts")).unwrap();
    assert_eq!(hook, "import { checkContracts } from \"holdsup/vitest\";\n\ncheckContracts(\".\");\n");
    std::fs::write(d.join("contracts.test.ts"), "mine").unwrap();
    holdsup(&d, &["init"]);
    assert_eq!(std::fs::read_to_string(d.join("contracts.test.ts")).unwrap(), "mine");

    std::fs::remove_file(d.join("package.json")).unwrap();
    std::fs::write(d.join("go.mod"), "module example.com/shop\n\ngo 1.24\n").unwrap();
    std::fs::write(d.join("shop.go"), "// Package shop sells.\npackage shop\n").unwrap();
    // Neither a file that Go leaves out nor a line in a comment names the package.
    std::fs::write(d.join("gen.go"), "//go:build ignore\n\npackage main\n").unwrap();
    std::fs::write(d.join("doc.go"), "/*\npackage prices computes.\n*/\npackage shop\n").unwrap();
    let (_, out, _) = holdsup(&d, &["init"]);
    assert!(out.contains("go get github.com/derpx06/holdsup/frontends/go") && !d.join("contracts_test.go").exists(), "{out}");
    // The npm command says that it came from the npm package. That doesn't make a Go project a TypeScript one.
    let npm = Command::new(env!("CARGO_BIN_EXE_holdsup")).current_dir(&d).env("HOLDSUP_LIBRARY", format!("typescript={}", d.display())).arg("init").output().unwrap();
    let npm = String::from_utf8_lossy(&npm.stdout);
    assert!(npm.contains("go get ") && !npm.contains("TypeScript"), "{npm}");
    std::fs::write(d.join("go.mod"), "module example.com/shop\n\ngo 1.24\n\nrequire github.com/derpx06/holdsup/frontends/go v0.1.0\n").unwrap();
    holdsup(&d, &["init"]);
    let hook = std::fs::read_to_string(d.join("contracts_test.go")).unwrap();
    assert!(hook.contains("package shop_test\n") && hook.contains("\"github.com/derpx06/holdsup/frontends/go/holdsuptest\""), "{hook}");
    // Jest before version 30 doesn't look at .cjs files, so a package of modules gets one that it runs.
    for (version, file, first) in [("29.7.0", "contracts.test.js", "import { checkContracts } from \"holdsup/jest\";"), ("30.0.0", "contracts.test.cjs", "const { checkContracts } = require(\"holdsup/jest\");")] {
        let j = d.join(format!("jest-{version}"));
        std::fs::create_dir_all(&j).unwrap();
        std::fs::write(j.join("package.json"), format!(r#"{{"type": "module", "devDependencies": {{"jest": "^{version}", "holdsup": "0.1.0"}}}}"#)).unwrap();
        let (_, out, _) = holdsup(&j, &["init"]);
        let hook = std::fs::read_to_string(j.join(file)).unwrap_or_default();
        assert!(hook.starts_with(first) && out.contains("If your test settings name which files run"), "{out} {hook}");
        // Jest runs a module only with this flag.
        assert_eq!(out.contains("NODE_OPTIONS=--experimental-vm-modules npx jest"), version == "29.7.0", "{out}");
    }
    // With vendored modules, the new import has to be vendored before the tests can run.
    std::fs::remove_file(d.join("contracts_test.go")).unwrap();
    std::fs::create_dir_all(d.join("vendor")).unwrap();
    let (_, out, _) = holdsup(&d, &["init"]);
    assert!(out.contains("go mod vendor"), "{out}");
    // A go.work alone says that this is Go.
    let w = d.join("work");
    std::fs::create_dir_all(&w).unwrap();
    std::fs::write(w.join("go.work"), "go 1.24\n").unwrap();
    let (_, out, _) = holdsup(&w, &["init"]);
    assert!(out.contains("Go: put contracts in files") && out.contains("run `holdsup init` in each module") && !out.contains("go get "), "{out}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn replay_refuses_what_it_can_not_judge() {
    let d = project("replay");
    let id = "price.proof.ts#off/it-s-never-negative";
    assert_eq!(holdsup(&d, &["replay", id, r#"{"price": 1, "cut": 2}"#]).0, 1);
    assert_eq!(holdsup(&d, &["replay", id, r#"{"price": 2, "cut": 1}"#]).0, 0);
    assert_eq!(holdsup(&d, &["replay", "price.proof.ts#off/never-fails", r#"{"price": 1, "cut": 2}"#]).0, 0);
    // From standard input, too.
    let piped = |text: &str| {
        let mut p = Command::new(env!("CARGO_BIN_EXE_holdsup")).current_dir(&d).args(["replay", "-"]).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        p.stdin.take().unwrap().write_all(text.as_bytes()).unwrap();
        p.wait().unwrap().code().unwrap()
    };
    assert_eq!(piped(&json!([id, {"price": 1, "cut": 2}]).to_string()), 1);
    assert_eq!(piped(&json!([id, {"price": 2, "cut": 1}]).to_string()), 0);
    for bad in ["", "[]", "{", &json!([id]).to_string(), &json!([id, {}]).to_string()] {
        assert_eq!(piped(bad), 3, "{bad}");
    }
    for (id, input) in [(id, "{"), (id, "{}"), (id, r#"{"price": "x", "cut": 1}"#), (id, r#"{"price": 1}"#), (id, r#"{"price": 1, "cut": 1, "more": 1}"#), (id, r#"{"price": 1, "cut": 10}"#), (id, "[1, 2]"), ("price.proof.ts#off/gone", r#"{"price": 1, "cut": 1}"#), ("price.proof.ts#gone/x", r#"{"price": 1, "cut": 1}"#), ("off", "{}")] {
        let (code, out, err) = holdsup(&d, &["replay", id, input]);
        assert!(code == 3 && out.is_empty() && !err.is_empty(), "{id} {input}: {code} {out} {err}");
    }
}

/// Languages whose proofs another verifier does. It isn't needed for this.
fn replays(language: &str, contract: &str) {
    let d = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples").join(language);
    let run = |id: &str, input: &str| holdsup(&d, &["replay", &format!("{contract}{id}"), input]);
    let (code, out, err) = run("/never-negative", r#"{"price": 0, "off": 1}"#);
    assert!(code == 1 && out.contains("returned -1"), "{code} {out} {err}");
    assert_eq!(run("/never-negative", r#"{"price": 5, "off": 1}"#).0, 0);
    assert_eq!(run("/never-fails", r#"{"price": 0, "off": 1}"#).0, 0);
    for (id, input) in [("/gone", r#"{"price": 5, "off": 1}"#), ("x/never-negative", r#"{"price": 5, "off": 1}"#), ("/never-negative", r#"{"price": -1, "off": 1}"#), ("/never-negative", r#"{"price": 5}"#)] {
        let (code, out, err) = run(id, input);
        assert!(code == 3 && out.is_empty() && !err.is_empty(), "{id} {input}: {code} {out} {err}");
    }
}

#[test]
fn replays_rust() {
    replays("rust", "src/discount_proof.rs#apply_discount");
}

#[test]
fn replays_java() {
    replays("java", "src/test/java/shop/DiscountProof.java#apply");
}

#[test]
#[cfg(target_os = "linux")]
fn replays_c() {
    replays("c", "discount.proof.c#apply_discount");
    let d = project("replay_c");
    let proof = "#include <holdsup.h>\nstatic int at(const int *xs, int i) { return xs[i]; }\n\
        CONTRACT(read) { INT(int, i, 0, 9); int xs[4] = {1, 2, 3, 4}; CALL(r, at(xs, i)); ENSURES(\"positive\", r > 0); }\n\
        CONTRACT(half) { INT(int, x, -3, 3); CALL(r, 12 / x); ENSURES(\"any\", r == r); }\n";
    std::fs::write(d.join("read.proof.c"), proof).unwrap();
    // No prover is needed.
    let run = |id: &str, input: &str| {
        let o = Command::new(env!("CARGO_BIN_EXE_holdsup")).current_dir(&d).env("HOLDSUP_CBMC", "/nowhere/cbmc").args(["replay", id, input]).output().unwrap();
        (o.status.code().unwrap(), String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned())
    };
    for (id, input, code, says) in [
        ("read.proof.c#read/never-fails", r#"{"i": 3}"#, 0, "returned 4"),
        ("read.proof.c#read/never-fails", r#"{"i": 4}"#, 1, "failed with"),
        ("read.proof.c#read/positive", r#"{"i": 3}"#, 0, "returned 4"),
        ("read.proof.c#half/never-fails", r#"{"x": 0}"#, 1, "division by zero"),
        ("read.proof.c#half/never-fails", r#"{"x": 5}"#, 3, ""),
    ] {
        let (c, out, err) = run(id, input);
        assert!(c == code && out.contains(says), "{id} {input}: {c} {out} {err}");
    }
    // The runner alone can't be trusted with code that is refused.
    std::fs::write(d.join("read.proof.c"), proof.replace("return xs[i];", "__asm__(\"\"); return xs[i];")).unwrap();
    let (code, out, err) = run("read.proof.c#read/never-fails", r#"{"i": 3}"#);
    assert!(code == 3 && out.is_empty() && err.contains("assembly"), "{code} {out} {err}");
}

#[test]
fn explain_says_what_happened_and_lists_ids_when_there_is_no_such_result() {
    let d = project("explain");
    let (code, text, _) = holdsup(&d, &["explain", "price.proof.ts#off/it-s-never-negative"]);
    assert!(code == 0 && text.contains("off(price: 0, cut: 1) returned -1") && text.contains("fix the function"), "{text}");
    let (code, text, _) = holdsup(&d, &["explain", "price.proof.ts#off"]);
    assert!(code == 0 && text.contains("PROVEN") && text.contains("BROKEN"), "{text}");
    let (code, _, err) = holdsup(&d, &["explain", "price.proof.ts#nothing"]);
    assert!(code == 3 && err.contains("price.proof.ts#off/never-fails"), "{err}");
}

#[test]
fn init_never_overwrites() {
    let d = project("init");
    std::fs::write(d.join("package.json"), "{}").unwrap();
    std::fs::write(d.join(".gitignore"), "node_modules").unwrap();
    std::fs::write(d.join("AGENTS.md"), "mine").unwrap();
    for _ in 0..2 {
        let (code, text, err) = holdsup(&d, &["init", "--ci", "--agents"]);
        assert!(code == 0 && text.contains(".proof.ts") && text.contains("Fix the function, not the contract"), "{text}{err}");
    }
    assert_eq!(std::fs::read_to_string(d.join(".gitignore")).unwrap(), "node_modules\n.holdsup/\n");
    assert_eq!(std::fs::read_to_string(d.join("AGENTS.md")).unwrap(), "mine");
    let workflow = std::fs::read_to_string(d.join(".github/workflows/holdsup.yml")).unwrap();
    // GitHub makes an environment that isn't there, with nobody who has to approve. So the approval only runs once somebody says it is set up.
    assert!(workflow.contains("needs.gate.result == 'failure' && vars.HOLDSUP_APPROVAL == 'on' }}"), "{workflow}");
    // The checked code can't change the program or the solver without asking to be root.
    assert!(workflow.contains("sudo chown -R root:root \"$RUNNER_TEMP/holdsup\""), "{workflow}");
    // Every page of the skill is there, so that none is forgotten when a language is added.
    let skill = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../integrations/skills/holdsup");
    for page in std::fs::read_dir(skill.join("references")).unwrap().map(|e| Path::new("references").join(e.unwrap().file_name())).chain(["SKILL.md".into()]) {
        assert_eq!(std::fs::read(d.join(".claude/skills/holdsup").join(&page)).ok(), std::fs::read(skill.join(&page)).ok(), "{}", page.display());
    }
}

#[test]
fn doctor_notices_a_missing_solver() {
    let d = project("doctor");
    let (code, text, _) = holdsup(&d, &["doctor", "--json"]);
    assert_eq!(code, 0, "{text}");
    let o = Command::new(env!("CARGO_BIN_EXE_holdsup")).current_dir(&d).env("HOLDSUP_Z3", "/nowhere/z3").arg("doctor").output().unwrap();
    assert_eq!(o.status.code(), Some(3));
}

/// Languages that are only tested never ask the solver.
#[test]
fn a_solver_is_only_needed_for_proofs() {
    if sys::find("perl").is_none() {
        assert!(!std::env::var("HOLDSUP_EXPECT").is_ok_and(|e| e.contains("perl")), "Perl has to be here");
        return;
    }
    let d = project("solverless");
    std::fs::write(d.join("Off.pm"), "package Off;\nsub off { return $_[0] }\n1;\n").unwrap();
    std::fs::write(d.join("off.proof.pl"), "use strict;\nuse Holdsup;\nuse Off;\ncontract \\&Off::off,\n    inputs  => [p => integer(0, 9)],\n    ensures => ['the same' => sub { my ($r, %in) = @_; $r == $in{p} }];\n").unwrap();
    let check = |file: &str| Command::new(env!("CARGO_BIN_EXE_holdsup")).current_dir(&d).env("HOLDSUP_Z3", "/nowhere/z3").args(["check", file]).output().unwrap();
    assert_eq!(check("off.proof.pl").status.code(), Some(2));
    assert_eq!(check(".").status.code(), Some(3));
}

#[test]
fn the_mcp_server_offers_four_tools_and_no_approval() {
    let d = project("mcp");
    let mut p = Command::new(env!("CARGO_BIN_EXE_holdsup")).current_dir(&d).arg("mcp").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let call = |id: u32, name: &str, args: Json| json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": name, "arguments": args}}).to_string();
    let lines = [
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-03-26"}}).to_string(),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string(),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}).to_string(),
        call(3, "check", json!({"path": "price.proof.ts"})),
        call(4, "lock", json!({})),
        call(5, "gate", json!({"base": "main"})),
        call(6, "check", json!({"path": "../"})),
        call(7, "check", json!({"path": "--no-cache"})),
        call(8, "check", json!({"allow-contract-changes": true})),
        call(9, "explain", json!({"id": "price.proof.ts#off/a-number"})),
        "not json".into(),
        json!({"jsonrpc": "2.0", "id": 10, "method": "nope"}).to_string(),
    ];
    p.stdin.take().unwrap().write_all((lines.join("\n") + "\n").as_bytes()).unwrap();
    let out = p.wait_with_output().unwrap();
    let all: Vec<Json> = String::from_utf8(out.stdout).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let get = |id: u32| all.iter().find(|m| m["id"] == id).unwrap();
    assert_eq!(all.len(), 11);
    assert_eq!(get(1)["result"]["protocolVersion"], "2025-03-26");
    let names: Vec<&str> = get(2)["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["check", "explain", "review", "strength"]);
    let check: Json = serde_json::from_str(get(3)["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(get(3)["result"]["isError"] == false && check["exit"] == 1, "{check}");
    for id in 4..=8 {
        assert_eq!(get(id)["result"]["isError"], true, "{}", get(id));
    }
    assert!(get(9)["result"]["content"][0]["text"].as_str().unwrap().contains("PROVEN"));
    assert_eq!(get(10)["error"]["code"], -32601);
    assert!(!d.join("holdsup.lock").exists());
}

/// What every library builds its tests on.
#[test]
fn accept_and_language_for_the_libraries() {
    let d = project("accept");
    let check = |more: &[&str]| {
        let (code, out, err) = holdsup(&d, &[&["check", "--json"], more].concat());
        (code, serde_json::from_str::<Json>(&out).unwrap_or(Json::Null), err)
    };
    // Broken code never passes, whatever is accepted.
    let (code, j, _) = check(&["--accept", "UNKNOWN", "--accept", "TESTED", "--accept", "BOUNDED", "--language", "python"]);
    assert_eq!(code, 1);
    let rs = j["results"].as_array().unwrap();
    assert!(rs.iter().all(|r| r["id"].as_str().unwrap().starts_with("price_proof.py")), "{j}");
    assert_eq!(rs.iter().map(|r| r["ok"].as_bool().unwrap()).collect::<Vec<_>>(), [true, false]);
    assert!(rs[1]["message"].as_str().unwrap().starts_with("BROKEN: off(price: 0, cut: 1) returned -1\n  expected result >= 0\n  price.py:1"), "{j}");
    // What holdsup can't read passes only when that is asked for.
    std::fs::write(d.join("price.py"), "def off(price: int, cut: int) -> int:\n    return len(open(__file__).read())\n").unwrap();
    assert_eq!(check(&["price_proof.py"]).0, 2);
    let (code, j, _) = check(&["price_proof.py", "--accept", "UNKNOWN"]);
    assert_eq!((code, j["results"][1]["ok"].as_bool()), (0, Some(true)), "{j}");
    assert!(j["results"][1]["message"].as_str().unwrap().starts_with("UNKNOWN: "), "{j}");
    // Nothing to check is an error, and so is an option that would be ignored.
    assert_eq!(check(&["--language", "ruby"]).0, 3);
    for bad in [&["check", "--accept", "BROKEN"][..], &["check", "--accept", "PROVEN"], &["check", "--accept"], &["check", "--language", "x"], &["gate", "--base", "HEAD", "--accept", "UNKNOWN"], &["lock", "--accept", "UNKNOWN"]] {
        let (code, _, err) = holdsup(&d, bad);
        assert!(code == 3 && err.contains("--accept") || err.contains("--language"), "{bad:?}: {code} {err}");
    }
}

/// As in `holdsup check | head`.
#[test]
fn a_reader_that_leaves_early_is_no_crash() {
    let d = project("pipe");
    let mut c = Command::new(env!("CARGO_BIN_EXE_holdsup")).current_dir(&d).args(["check", "--no-cache"]).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    drop(c.stdout.take());
    let o = c.wait_with_output().unwrap();
    // Never a success: nobody saw the answer.
    assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stderr).contains("panicked")), (Some(3), false));
}

/// Two checks must not compile in the same folder, and one that was killed must not be in the way for ever.
#[test]
fn a_killed_check_makes_room_for_the_next() {
    use std::io::{BufRead, BufReader};
    use std::time::{Duration, Instant};
    let d = std::path::absolute(env!("CARGO_TARGET_TMPDIR")).unwrap().join("commands-lock");
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("bin")).unwrap();
    std::fs::write(d.join("a_proof.exs"), "").unwrap();
    // Stands in for Elixir: the first one never answers, the second one ends at once.
    if cfg!(windows) {
        std::fs::write(d.join("bin/elixir.cmd"), "@if exist started exit /b 1\r\n@echo x>started\r\n@ping -n 60 127.0.0.1 >nul\r\n").unwrap();
    } else {
        std::fs::write(d.join("bin/elixir"), "#!/bin/sh\n[ -e started ] && exit 1\necho x > started\nexec sleep 60\n").unwrap();
    }
    #[cfg(unix)]
    std::fs::set_permissions(d.join("bin/elixir"), std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let path = std::env::join_paths([d.join("bin")].into_iter().chain(std::env::split_paths(&std::env::var_os("PATH").unwrap()))).unwrap();
    let check = || Command::new(env!("CARGO_BIN_EXE_holdsup")).current_dir(&d).env("PATH", &path).args(["check", "a_proof.exs"]).stdout(Stdio::null()).stderr(Stdio::piped()).spawn().unwrap();
    let mut first = check();
    let begin = Instant::now();
    while !d.join("started").exists() {
        assert!(begin.elapsed() < Duration::from_secs(30), "it did not start");
        std::thread::sleep(Duration::from_millis(20));
    }
    let mut second = check();
    let mut said = String::new();
    BufReader::new(second.stderr.take().unwrap()).read_line(&mut said).unwrap();
    assert!(said.starts_with("waiting for another check"), "{said}");
    assert!(second.try_wait().unwrap().is_none());
    first.kill().unwrap();
    first.wait().unwrap();
    let begin = Instant::now();
    assert_eq!(second.wait().unwrap().code(), Some(3));
    assert!(begin.elapsed() < Duration::from_secs(20));
}

/// A wrapper around the Python reader spoils its translation of one function.
#[test]
fn a_function_that_is_translated_wrongly_spares_the_others() {
    let d = project("spoiled");
    std::fs::write(d.join("price.py"), "def off(price: int, cut: int) -> int:\n    return price - cut\n\n\ndef add(price: int, cut: int) -> int:\n    return price + cut\n").unwrap();
    let line = |f: &str| format!("contract({f}, inputs={{\"price\": ints(0, 9), \"cut\": ints(0, 9)}}, ensures={{\"never negative\": lambda result: result >= 0}})\n");
    std::fs::write(d.join("price_proof.py"), format!("from holdsup import contract, ints\nfrom price import add, off\n\n{}{}", line("add"), line("off"))).unwrap();

    let real = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../frontends/python/holdsup");
    let library = d.join("library");
    std::fs::create_dir_all(library.join("holdsup")).unwrap();
    for f in std::fs::read_dir(&real).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file()) {
        std::fs::copy(&f, library.join("holdsup").join(f.file_name().unwrap())).unwrap();
    }
    std::fs::rename(library.join("holdsup/_frontend.py"), library.join("holdsup/_real.py")).unwrap();
    std::fs::write(
        library.join("holdsup/_frontend.py"),
        "import json, os, subprocess, sys\nreal = os.path.join(os.path.dirname(os.path.abspath(__file__)), '_real.py')\nout = json.loads(subprocess.run([sys.executable, '-I', real, *sys.argv[1:]], stdout=subprocess.PIPE, check=True).stdout)\nspoiled = [f for f in out['module']['functions'] if '#off@' in f['name']]\nassert len(spoiled) == 1, [f['name'] for f in out['module']['functions']]\nspoiled[0]['body'] = [{'return': {'var': 'nope'}}]\nprint(json.dumps(out))\n",
    )
    .unwrap();
    let set = format!("python={}", std::path::absolute(&library).unwrap().display());
    let o = Command::new(env!("CARGO_BIN_EXE_holdsup")).current_dir(&d).env("HOLDSUP_LIBRARY", set).args(["check", "--json", "price_proof.py"]).output().unwrap();
    let j: Json = serde_json::from_slice(&o.stdout).unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&o.stderr)));
    assert_eq!(o.status.code(), Some(2), "{j:#}");
    for r in j["results"].as_array().unwrap() {
        let spoiled = r["id"].as_str().unwrap().contains("#off/");
        assert_eq!(r["verdict"], if spoiled { "UNKNOWN" } else { "PROVEN" }, "{j:#}");
        assert_eq!(r["reason"].as_str().unwrap_or("").contains("a bug in holdsup"), spoiled, "{j:#}");
    }
}

/// Whatever the reason, such as a form of import that the reader doesn't know: the contracts of a file must never go missing.
#[test]
fn a_proof_file_without_a_contract_is_an_error() {
    let d = project("no_contract");
    std::fs::write(d.join("price.py"), "def same(x: int) -> int:\n    return x\n").unwrap();
    let rule = "inputs={\"x\": ints(0, 9)}, ensures={\"wrong\": lambda result: result < 0})\n";
    std::fs::write(d.join("price_proof.py"), format!("from holdsup import contract, ints\nfrom price import *\nput = contract\nput(same, {rule}")).unwrap();
    std::fs::write(d.join("price.ts"), "export function same(x: number): number { return x; }\n").unwrap();
    std::fs::write(d.join("price.proof.ts"), "import { same } from \"./price\";\nsame(1);\n").unwrap();
    std::fs::write(d.join("price_proof.rb"), "def same(x) = x\n").unwrap();
    for f in ["price_proof.py", "price.proof.ts", "price_proof.rb"] {
        let (code, out, err) = holdsup(&d, &["check", f]);
        assert_eq!(code, 3, "{f}: {out}{err}");
        assert!(out.contains(f) || err.contains(f), "{f}: {out}{err}");
    }
    // Files with contracts are fine, wherever they are.
    let d = project("elsewhere");
    std::fs::create_dir_all(d.join("sub")).unwrap();
    let (code, out, err) = holdsup(&d.join("sub"), &["check", "../price_proof.py"]);
    assert_eq!(code, 1, "{out}{err}");
}

/// People can hide a file on purpose. Nobody should think that it was checked.
#[test]
fn contracts_that_are_not_checked_are_named() {
    let d = project("unchecked");
    let git = |args: &[&str]| assert!(std::process::Command::new("git").current_dir(&d).args(args).output().unwrap().status.success());
    git(&["init", "-q"]);
    let proof = std::fs::read_to_string(d.join("price_proof.py")).unwrap();
    std::fs::write(d.join(".cap_proof.py"), &proof).unwrap();
    let (code, out, err) = holdsup(&d, &["check"]);
    assert!(code == 1 && !err.contains(".cap_proof.py"), "{out}{err}");
    // Now it is a file of the project, and not something that a tool left there.
    git(&["add", ".cap_proof.py"]);
    let (code, out, err) = holdsup(&d, &["check"]);
    assert!(code == 1 && err.contains(".cap_proof.py") && err.contains("not checked") && err.contains("hidden"), "{out}{err}");
    // Contracts in a loop. A helper of proof files can look the same, so this is no error.
    std::fs::write(d.join("price_rules.py"), "from holdsup import contract, ints\nfrom price import off\nfor most in [5]:\n    contract(off, inputs={}, ensures={})\n").unwrap();
    let (code, out, err) = holdsup(&d, &["check"]);
    assert!(code == 1 && err.contains("price_rules.py") && err.contains("not checked"), "{out}{err}");
    std::fs::write(d.join("price_proof.py"), format!("# with price_rules\n{proof}")).unwrap();
    let (_, _, err) = holdsup(&d, &["check"]);
    assert!(!err.contains("price_rules.py"), "{err}");
    std::fs::write(d.join("fee.h"), "#include <holdsup.h>\nCONTRACT(fee) {\n}\n").unwrap();
    let (_, _, err) = holdsup(&d, &["check"]);
    assert!(err.contains("fee.h") && err.contains("not checked"), "{err}");
}

/// `price_proofs.py` next to `price_proof.py`: nobody would notice that nothing in it is checked.
#[test]
fn a_proof_file_with_a_wrong_name_is_an_error() {
    let d = project("misnamed");
    let text = std::fs::read_to_string(d.join("price_proof.py")).unwrap();
    for (name, text) in [("price_proofs.py", text.as_str()), ("proof_price.py", &text), ("price-proof.ts", "import { contract } from \"holdsup\";"), ("PriceProofs.java", "import holdsup.Contract;")] {
        std::fs::write(d.join(name), text).unwrap();
        let (code, out, err) = holdsup(&d, &["check"]);
        assert_eq!(code, 3, "{name}: {out}{err}");
        assert!(err.contains(name) && err.contains("must end with"), "{name}: {out}{err}");
        std::fs::remove_file(d.join(name)).unwrap();
    }
    // In Java, the name of a class says nothing about what is in it.
    for (name, line) in [("TaxContracts.java", "  @Contract static void tax(int x) {}"), ("TaxTest.java", "@Test @holdsup . Contract(unroll = 3)\nstatic void tax(int x) {}"),
        ("TaxDoc.java", "/** Never \"below\" zero. */ @Contract static void tax(int x) {}"), ("TaxWarn.java", "char q = '\"'; @SuppressWarnings(\"unused\\\"\") @Contract static void tax(int x) {}")] {
        std::fs::write(d.join(name), format!("import holdsup.*;\nclass Tax {{\n{line}\n}}\n")).unwrap();
        let (code, out, err) = holdsup(&d, &["check"]);
        assert!(code == 3 && err.contains(name) && err.contains("`Proof.java`"), "{name}: {out}{err}");
        std::fs::remove_file(d.join(name)).unwrap();
    }
    std::fs::write(d.join("Tax.java"), "/** holdsup checks this in TaxProof.java.\n * @Contract is there. */\n@Contracts(\"holdsup\") class Tax { String s = \"@Contract\"; }\n// @Contract\n").unwrap();
    std::fs::write(d.join("Other.java"), "import org.jetbrains.annotations.Contract;\nclass Other { @Contract(pure = true) int f() { return 1; } }\n").unwrap();
    // Nor does it in other languages.
    for (name, text) in [
        ("b.contract.ts", "import { contract, int } from \"holdsup\";\n\ncontract(off, { inputs: {}, ensures: {} });\n"),
        ("b.cjs", "const h = require('holdsup');\nh.contract(off, {});\n"),
        ("prices.py", "from holdsup import contract, ints\ncontract(off, inputs={}, ensures={})\n"),
        ("fee_test.go", "package shop\nimport \"holdsup\"\nvar _ = holdsup.Contract(fee, holdsup.Spec{})\n"),
        ("lib.rs", "use holdsup::contract;\ncontract!(fee, {});\n"),
        ("fee.c", "#include <holdsup.h>\nCONTRACT(fee) {\n}\n"),
        ("fee.rb", "require \"holdsup\"\ncontract method(:fee), inputs: {}\n"),
        ("Fee.kt", "import holdsup.*\nobject Fees : Proof {\n  override fun contracts() {\n    contract(\"fee\") {\n"),
        ("Fee.cs", "using Holdsup;\nstatic class Fees {\n    [Proof]\n    static void Fee() => Contract(Shop.Fee);\n"),
        ("Fees.cs", "using Holdsup;\nstatic class Fees {\n    [Description(@\"C:\\\")] /* fee */ [Obsolete, Proof]\n    static void Fee() => Contract(Shop.Fee);\n"),
        ("c.contract.ts", "import { contract, int } from \"holdsup\";\n/** The price. */ contract(off, { inputs: {}, ensures: {} });\n"),
        ("fee.proof.hpp", "#include <holdsup.h>\nCONTRACT(fee) {\n}\n"),
        ("fee.CPP", "#include <holdsup.h>\nCONTRACT(fee) {\n}\n"),
        ("fee_proof.r", "library(holdsup)\ncontract(fee, inputs = list())\n"),
        ("fee_proof.ex", "import Holdsup\ncontract &Shop.fee/1, inputs: []\n"),
        ("fee.jl", "using Holdsup\ncontract(fee; inputs = ())\n"),
        // By its full name, which needs no import in these languages.
        ("fee.php", "<?php\n\\Holdsup\\contract('fee', inputs: []);\n"),
        ("fee2.php", "<?php\nuse Holdsup as H;\nH\\contract('fee', inputs: []);\n"),
        ("Fee.pm", "package Fee;\nHoldsup::contract(\\&fee, inputs => []);\n1;\n"),
        ("fee.R", "holdsup::contract(fee, inputs = list())\n"),
        ("fee.rs", "holdsup::contract!(fee, {});\n"),
        ("fee.exs", "Holdsup.contract &Shop.fee/1, inputs: []\n"),
        ("Fees.kt", "val fees = holdsup.proofs {\n    contract(\"fee\") {\n"),
        ("Fee.scala", "object Fees extends holdsup.Proofs:\n  contract(\"fee\") {\n"),
        ("fee.ml", "let () =\n  Holdsup.contract \"fee\" (fun c -> ())\n"),
        ("Fee2.cs", "static class Fees {\n    [Holdsup.Proof]\n    static void Fee() => Holdsup.Proofs.Contract(Shop.Fee);\n"),
        ("fee.cjs", "require(\"holdsup\").contract(off, {});\n"),
        // Under another name.
        ("d.ts", "import { contract as prove, int } from \"holdsup\";\nprove(off, { inputs: {}, ensures: {} });\n"),
        ("e.ts", "import {\n  contract as prove,\n  int,\n} from 'holdsup';\nprove(off, { inputs: {}, ensures: {} });\n"),
        ("d.cjs", "const { contract: prove } = require(\"holdsup\");\nprove(off, {});\n"),
        ("e.mjs", "import * as h from \"holdsup\";\nconst prove = h.contract;\nprove(off, {});\n"),
        ("fees.py", "from holdsup import (\n    contract as prove,\n    ints,\n)\nprove(off, inputs={}, ensures={})\n"),
        ("fees.php", "<?php\nuse function Holdsup\\contract as prove;\nprove('fee', inputs: []);\n"),
        ("fees.rs", "use holdsup::contract as prove;\nprove!(fee, {});\n"),
        ("fees.jl", "using Holdsup: contract as prove\nprove(fee; inputs = ())\n"),
        ("Alias.kt", "import holdsup.contract as prove\nval fees = proofs {\n    prove(\"fee\") {\n"),
        ("fee.lua", "local prove = require(\"holdsup\").contract\nprove(fee, {})\n"),
        ("fees.ex", "alias Holdsup, as: H\nH.contract &Shop.fee/1, inputs: []\n"),
        ("Fee.hs", "module Fee where\nimport qualified Holdsup as H\nfees = [ H.contract \"fee\" $ do\n  ]\n"),
        ("Fee3.cs", "using P = Holdsup.ProofAttribute;\nstatic class Fees {\n    [P]\n    static void Fee() => Holdsup.Proofs.Contract(Shop.Fee);\n"),
        ("fees_test.go", "package shop\nimport (\n\t. \"holdsup\"\n)\nvar _ = Contract(fee, Spec{})\n"),
        ("fees.c", "# include <holdsup.h>\nCONTRACT(fee) {\n}\n"),
        ("fee.zig", "const h = @import(\"holdsup\");\npub const fee = struct {\n    pub const inputs = .{ .n = h.int(i32, 0, 9) };\n};\n"),
    ] {
        std::fs::write(d.join(name), text).unwrap();
        let (code, out, err) = holdsup(&d, &["check"]);
        assert!(code == 3 && err.contains(name) && err.contains("must end with"), "{name}: {code} {out}{err}");
        std::fs::remove_file(d.join(name)).unwrap();
    }
    for (name, text) in [
        ("shared.py", "from holdsup import contract, ints\n# contract(off) is in price_proof.py\ndef money(f):\n    contract(f, inputs={})\nMONEY = ints(0, 9)\n"),
        ("law.py", "from law import contract\n# as in holdsup\ncontract(1)\n"),
        ("fee.h", "#include <holdsup.h>\nCONTRACT(fee) {\n}\n"),
        ("Text.cs", "using Holdsup;\n// [Proof]\nclass Text { string s = \"[Proof]\"; }\n"),
        ("run.test.ts", "import { checkContracts } from \"holdsup/vitest\";\ncheckContracts(\"src\");\nconst contract = 1;\ncontract + 1;\n"),
        // Contracts of another kind, next to something else from holdsup.
        ("law.ts", "import { contract as prove } from \"./law\";\nimport { int } from \"holdsup\";\nprove(int(0, 9));\n"),
        ("law.php", "<?php\nuse function Law\\contract as prove;\nuse function Holdsup\\int;\nprove(int(0, 9));\n\\Law\\contract(1);\n"),
        ("Law.pm", "package Law;\n# Holdsup::contract(fee)\n#Holdsup::contract(fee)\nLaw::contract(1);\n1;\n"),
        ("law.R", "law::contract(1)\n# holdsup::contract(fee)\n"),
        ("law2.py", "import law as holdsup_law\nprove = law.contract\nprove(1)\n"),
        ("ranges.zig", "const h = @import(\"holdsup\");\npub const money = h.int(i32, 0, 9);\n"),
        ("contracts_test.go", "package shop\nimport \"github.com/derpx06/holdsup/frontends/go/holdsuptest\"\nfunc TestContracts(t *testing.T) { holdsuptest.Check(t) }\n"),
    ] {
        std::fs::write(d.join(name), text).unwrap();
        let (code, out, err) = holdsup(&d, &["check"]);
        assert_eq!(code, 1, "{name}: {out}{err}");
    }
    // None of these has contracts.
    std::fs::write(d.join("proof_of_work.py"), "def contract(x):\n    return x\n").unwrap();
    std::fs::write(d.join("proofs.md"), text).unwrap();
    assert_eq!(holdsup(&d, &["check"]).0, 1);
}

/// Go never builds what is in `testdata`, so a contract in there is only an example.
#[test]
fn a_contract_in_the_test_data_of_go_is_no_proof_file() {
    let d = project("testdata");
    let text = "package shop\nimport \"holdsup\"\nvar _ = holdsup.Contract(fee, holdsup.Spec{})\n";
    for (folder, below) in [("inner/testdata", 1), ("inner/_old/deep", 1), ("inner/data", 3)] {
        std::fs::create_dir_all(d.join(folder)).unwrap();
        let file = d.join(folder).join("contracts_test.go");
        std::fs::write(&file, text).unwrap();
        let (code, out, err) = holdsup(&d, &["check"]);
        assert_eq!(code, below, "{folder}: {out}{err}");
        // Named by the user, it is meant.
        let (code, _, err) = holdsup(&d, &["check", folder]);
        assert!(code == 3 && err.contains("contracts_test.go"), "{folder}: {code} {err}");
        std::fs::remove_file(&file).unwrap();
    }
    // Other languages have no such rule.
    std::fs::write(d.join("inner/testdata/fee.pm"), "use Holdsup;\ncontract \\&fee, inputs => [];\n").unwrap();
    assert_eq!(holdsup(&d, &["check"]).0, 3);
}

/// A link that leads nowhere is a proof file that nobody checks.
#[test]
#[cfg(unix)]
fn a_link_to_a_proof_file_that_is_gone_is_an_error() {
    use std::os::unix::fs::symlink;
    let d = project("dangling");
    symlink("nowhere/fee.proof.ts", d.join("fee.proof.ts")).unwrap();
    let (code, out, err) = holdsup(&d, &["check"]);
    assert!(code == 3 && err.contains("`fee.proof.ts`") && err.contains("link"), "{code} {out}{err}");
    // Not of the language that is asked for, and what Emacs leaves next to a file that somebody is editing.
    assert_eq!(holdsup(&d, &["check", "--language", "python"]).0, 1);
    std::fs::remove_file(d.join("fee.proof.ts")).unwrap();
    symlink("me@computer.1234:5678", d.join(".#price.proof.ts")).unwrap();
    symlink("nowhere", d.join("notes")).unwrap();
    assert_eq!(holdsup(&d, &["check"]).0, 1);
}

/// On macOS, `/var` and `/tmp` are links. The names of rules go into approvals, so they can't depend on the way to the project.
#[test]
#[cfg(unix)]
fn a_project_behind_a_link_is_the_same_project() {
    use std::os::unix::fs::symlink;
    let (d, outside) = (project("behind"), project("behind-outside"));
    let way = d.with_file_name("commands-behind-way");
    let _ = std::fs::remove_file(&way);
    symlink(&d, &way).unwrap();
    symlink(&outside, d.join("linked")).unwrap();
    // The search for proof files behind the link must not end in silence among other files.
    std::fs::create_dir(outside.join("icons")).unwrap();
    for i in 0..6000 {
        std::fs::write(outside.join(format!("icons/{i}.svg")), "").unwrap();
    }
    let ids = |dir: &Path, path: &Path| {
        let (_, out, err) = holdsup(dir, &["check", "--json", "--language", "python", path.to_str().unwrap()]);
        (out.lines().filter(|l| l.contains("\"id\"")).map(|l| l.trim().to_owned()).collect::<Vec<_>>(), err)
    };
    let (plain, _) = ids(&d, Path::new("."));
    assert!(plain.len() == 2 && plain.iter().all(|id| id.contains("\"price_proof.py#")), "{plain:?}");
    for (dir, path) in [(&way, Path::new(".")), (&way, &way), (&d, &way), (&way, &d), (&d, &d.join("../commands-behind")), (&d, &d.join("linked/../commands-behind"))] {
        let (found, err) = ids(dir, path);
        assert_eq!(found, plain, "{} in {}: {err}", path.display(), dir.display());
        // Another project does not become a part of this one.
        assert!(err.contains("linked/price_proof.py` is not checked, because that is a link out of the project"), "{err}");
    }
    assert_eq!(ids(&d, &way.join("price_proof.py")).0, plain);
    let named = ids(&d, Path::new("linked")).0;
    assert!(named.len() == 2 && named != plain, "{named:?}");
    assert_eq!(ids(&d, &way.join("linked")).0, named);
}

#[test]
#[cfg(unix)]
fn proof_files_behind_links_are_never_left_out_in_silence() {
    use std::os::unix::fs::symlink;
    let app = project("links").join("app");
    let around = app.parent().unwrap().to_owned();
    for (from, to) in [("price.py", "price.py"), ("price_proof.py", "price_proof.py"), ("price_proof.py", "../shared/deps/a_proof.py"), ("price_proof.py", "../far/b_proof.py")] {
        let to = app.join(to);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::copy(around.join(from), to).unwrap();
    }
    std::fs::create_dir(around.join("mid")).unwrap();
    for (to, link) in [("../shared", "app/deps"), ("../mid", "app/twice"), ("..", "app/above"), ("../mid", "mid/circle"), ("../far", "mid/link"), (".", "app/itself")] {
        symlink(to, around.join(link)).unwrap();
    }
    // Bazel's cache has the files of the project once more, as links back to them. The one of another project counts.
    std::fs::create_dir_all(around.join("cache/app")).unwrap();
    for (to, link) in [("../../app/price_proof.py", "cache/app/price_proof.py"), ("../cache", "app/bazel-app")] {
        symlink(to, around.join(link)).unwrap();
    }
    let (_, _, err) = holdsup(&app, &["check", "--json", "--language", "python"]);
    for named in ["/deps/deps/a_proof.py`", "/twice/link/b_proof.py`", "/above/price_proof.py`"] {
        assert!(err.contains(&format!("{named} is not checked, because that is a link out of the project")), "{named}: {err}");
    }
    assert_eq!(err.matches("is not checked").count(), 3, "{err}");
}

/// The result for one of them would be shown under the name of the other.
#[test]
fn two_lua_functions_on_one_line_need_a_name() {
    if sys::find("lua").is_none() {
        assert!(!std::env::var("HOLDSUP_EXPECT").unwrap_or_default().contains("lua"), "Lua has to be here");
        return;
    }
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join("commands-one-line");
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("fee.lua"), "local m = {}\nfunction m.fee(n) return n end function m.debt(n) return -n end\nreturn m\n").unwrap();
    let proof = "local h = require \"holdsup\"\nlocal m = require \"fee\"\nh.contract(m.debt, { NAME inputs = { n = h.int(1, 9) },\n  ensures = { low = function(r) return r > 0 end } })\n";
    std::fs::write(d.join("fee_proof.lua"), proof.replace("NAME", "")).unwrap();
    let (code, out, err) = holdsup(&d, &["check"]);
    assert!(code == 3 && err.contains("`fee`, `debt`"), "{code} {out}{err}");
    std::fs::write(d.join("fee_proof.lua"), proof.replace("NAME", "name = \"debt\",")).unwrap();
    let (code, out, err) = holdsup(&d, &["check"]);
    assert!(code == 1 && out.contains("debt(n: 1) returned -1"), "{code} {out}{err}");
}

/// Two rules with one name: the verdict of one would stand for both, or one of them would not even be tried.
#[test]
fn two_rules_with_one_name_are_an_error() {
    let expected = std::env::var("HOLDSUP_EXPECT").unwrap_or_default();
    for (program, file, code, proof) in [
        ("perl", "fee.proof.pl", ("Fee.pm", "package Fee;\nsub fee { return $_[0] - 5 }\n1;\n"), "use Holdsup;\nuse Fee;\n# 'in range' => 1\ncontract \\&Fee::fee, inputs => [n => integer(0, 9)],\n  ensures => ['in range' => sub { my ($r) = @_; $r >= 0 }, 'NAME' => sub { my ($r) = @_; $r <= 100 }];\n"),
        ("ruby", "fee_proof.rb", ("fee.rb", "def fee(n) = n - 5\n"), "require \"holdsup\"\nrequire_relative \"fee\"\n# \"in range\" => 1\ncontract method(:fee), inputs: { n: int(0, 9) },\n  ensures: { \"in range\" => ->(r) { r >= 0 }, \"NAME\" => ->(r) { r <= 100 } }\n"),
        ("php", "fee.proof.php", ("fee.php", "<?php\nfunction fee(int $n): int { return $n - 5; }\n"), "<?php\nuse function Holdsup\\{contract, int};\nrequire_once __DIR__ . '/fee.php';\n// 'in range' => 1\ncontract('fee', inputs: ['n' => int(0, 9)],\n  ensures: ['in range' => fn($r) => $r >= 0, 'NAME' => fn($r) => $r <= 100]);\n"),
        ("lua", "fee_proof.lua", ("fee.lua", "return { fee = function(n) return n - 5 end }\n"), "local h = require \"holdsup\"\nlocal m = require \"fee\"\n-- [\"in range\"] = 1\nh.contract(m.fee, { inputs = { n = h.int(0, 9) },\n  ensures = { [\"in range\"] = function(r) return r >= 0 end, [\"NAME\"] = function(r) return r <= 100 end } })\n"),
    ] {
        if sys::find(program).is_none() {
            assert!(!expected.contains(program), "{program} has to be here");
            continue;
        }
        let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("commands-twice-{program}"));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join(code.0), code.1).unwrap();
        std::fs::write(d.join(file), proof.replace("NAME", "in range")).unwrap();
        let (code, out, err) = holdsup(&d, &["check"]);
        assert!(code == 3 && err.contains("\"in range\""), "{program}: {code} {out}{err}");
        // With names of their own, one of them is broken.
        std::fs::write(d.join(file), proof.replace("NAME", "below")).unwrap();
        assert_eq!(holdsup(&d, &["check"]).0, 1, "{program}");
    }
}

/// A slow function is no broken one, and the limit can be raised.
#[test]
fn a_slow_function_gets_more_time_with_timeout() {
    if sys::find("perl").is_none() {
        assert!(!std::env::var("HOLDSUP_EXPECT").is_ok_and(|e| e.contains("perl")), "Perl has to be here");
        return;
    }
    let d = project("slow");
    // Once is enough.
    std::fs::write(d.join("Slow.pm"), "package Slow;\nmy $slept;\nsub f { my ($n) = @_; select(undef, undef, undef, 6) if !$slept++; return $n; }\n1;\n").unwrap();
    std::fs::write(d.join("slow.proof.pl"), "use Holdsup;\nuse Slow;\ncontract \\&Slow::f, inputs => [n => integer(0, 100)], ensures => ['same' => sub { my ($r, %in) = @_; $r == $in{n} }];\n").unwrap();
    let (code, out, err) = holdsup(&d, &["check", "slow.proof.pl", "--inputs", "3"]);
    assert!(code == 2 && out.contains("UNKNOWN") && out.contains("5 seconds") && out.contains("--timeout"), "{code} {out}{err}");
    let (code, out, err) = holdsup(&d, &["check", "slow.proof.pl", "--inputs", "3", "--timeout", "20"]);
    assert!(code == 2 && out.contains("TESTED") && !out.contains("UNKNOWN"), "{code} {out}{err}");
    // A small limit for the solver is none for the code.
    std::fs::write(d.join("Slow.pm"), "package Slow;\nmy $slept;\nsub f { my ($n) = @_; select(undef, undef, undef, 1.5) if !$slept++; return $n; }\n1;\n").unwrap();
    let (code, out, err) = holdsup(&d, &["check", "slow.proof.pl", "--inputs", "3", "--timeout", "1"]);
    assert!(code == 2 && out.contains("TESTED") && !out.contains("UNKNOWN"), "{code} {out}{err}");
}

/// holdsup's model and the real program disagree. That is a mistake in holdsup, and nobody can settle for it.
#[test]
fn a_disagreement_with_the_real_program_is_never_accepted() {
    let d = project("disagree");
    let git = |args: &[&str]| {
        let id = ["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null"];
        assert!(Command::new("git").current_dir(&d).args(id).args(args).output().unwrap().status.success(), "{args:?}");
    };
    for f in ["price.ts", "price.proof.ts"] {
        std::fs::remove_file(d.join(f)).unwrap();
    }
    std::fs::write(d.join("price.py"), "def off(price: int, cut: int) -> int:\n    return max(0, price - cut)\n").unwrap();
    std::fs::write(d.join(".gitignore"), "library/\n").unwrap();
    assert_eq!(holdsup(&d, &["lock"]).0, 0);
    // The approved verdicts are the worst that can be approved.
    let lock = std::fs::read_to_string(d.join("holdsup.lock")).unwrap().replace("\"PROVEN\"", "\"UNKNOWN\"");
    std::fs::write(d.join("holdsup.lock"), lock).unwrap();
    git(&["init", "-q", "-b", "main"]);
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "approved"]);
    assert_eq!(holdsup(&d, &["gate", "--base", "main"]).0, 0);

    let real = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../frontends/python/holdsup");
    let library = std::path::absolute(d.join("library")).unwrap();
    std::fs::create_dir_all(library.join("holdsup")).unwrap();
    for f in std::fs::read_dir(&real).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file()) {
        std::fs::copy(&f, library.join("holdsup").join(f.file_name().unwrap())).unwrap();
    }
    std::fs::rename(library.join("holdsup/_frontend.py"), library.join("holdsup/_real.py")).unwrap();
    std::fs::write(
        library.join("holdsup/_frontend.py"),
        "import json, os, subprocess, sys\nreal = os.path.join(os.path.dirname(os.path.abspath(__file__)), '_real.py')\nout = json.loads(subprocess.run([sys.executable, '-I', real, *sys.argv[1:]], stdout=subprocess.PIPE, check=True).stdout)\nfor f in out['module']['functions']:\n    if '#off@' in f['name']:\n        f['body'] = [{'return': {'int': '7'}}]\nprint(json.dumps(out))\n",
    )
    .unwrap();
    let run = |args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_holdsup")).current_dir(&d).env("HOLDSUP_LIBRARY", format!("python={}", library.display())).args(args).output().unwrap();
        (o.status.code().unwrap(), String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr))
    };
    let (code, text) = run(&["check", "--json", "--accept", "UNKNOWN"]);
    assert!(code == 2 && text.contains("\"tool_bug\"") && text.contains("\"ok\": false"), "{code} {text}");
    let (code, text) = run(&["lock"]);
    assert!(code == 3 && text.contains("UNKNOWN price_proof.py#off/never-negative"), "{code} {text}");
    assert_eq!(run(&["gate", "--base", "main"]).0, 1);
}

/// A lock that is made on a Mac must hold in CI on Linux, although the report names the system that the code is built for.
/// The contract is the same, so nobody has to approve it again.
#[test]
fn a_lock_does_not_depend_on_helpers() {
    let d = project("helpers");
    let lock = || {
        let (code, _, err) = holdsup(&d, &["lock"]);
        assert_eq!(code, 0, "{err}");
        std::fs::read_to_string(d.join("holdsup.lock")).unwrap()
    };
    std::fs::write(d.join("price.py"), "def off(price: int, cut: int) -> int:\n    return max(0, price - cut)\n").unwrap();
    std::fs::write(d.join("price.ts"), "export function off(price: number, cut: number): number {\n  return Math.max(0, price - cut);\n}\n").unwrap();
    // Go names more that comes from the code: a fixed error, a size, and other modules with their versions.
    let go = |rate: &str, code: &str| {
        std::fs::create_dir_all(d.join(rate)).unwrap();
        std::fs::write(d.join(rate).join("go.mod"), "module example.com/rate\n\ngo 1.22\n").unwrap();
        std::fs::write(d.join(rate).join("rate.go"), "package rate\n\nconst Most uint = 9\n").unwrap();
        std::fs::write(d.join("go.mod"), format!("module example.com/price\n\ngo 1.22\n\nrequire example.com/rate v1.0.0\n\nreplace example.com/rate => ./{rate}\n")).unwrap();
        std::fs::write(d.join("price.go"), format!("package price\n\nimport (\n\t\"errors\"\n\n\t\"example.com/rate\"\n)\n\nvar ErrBad = errors.New(\"bad\")\n\nvar _ = rate.Most\n\n{code}")).unwrap();
    };
    std::fs::write(d.join("price_holdsup_test.go"), "package price\n\nimport \"holdsup\"\n\nvar _ = holdsup.Contract(Check, holdsup.Spec{Inputs: holdsup.Inputs{\"n\": holdsup.Int(0, 9)}, Ensures: holdsup.Rules{\"fine\": func(err error, n int8) bool { return err == nil }}})\n").unwrap();
    go("rate1", "func Check(n int8) error { return nil }\n");
    let one = lock();
    assert!(one.contains("price_holdsup_test.go"), "{one}");
    go("rate2", "func Check(n int8) error {\n\tif uint(n) > rate.Most {\n\t\treturn ErrBad\n\t}\n\treturn nil\n}\n");
    assert_eq!(one, lock());
    let (_, out, _) = holdsup(&d, &["check", "price_holdsup_test.go"]);
    for text in ["example.com/rate is ./rate2", "uint has 64 bits", "no other package assigns to price.ErrBad"] {
        assert!(out.contains(text), "{text}: {out}");
    }
    std::fs::write(d.join("price.py"), "NONE = 0\n\ndef less(price: int, cut: int) -> int:\n    assert price >= 0\n    return price - cut - NONE\n\ndef off(price: int, cut: int) -> int:\n    return max(0, less(price, cut))\n").unwrap();
    std::fs::write(d.join("price.ts"), "export const NONE = { cut: 0 } as const;\nconst less = (a: number, b: number) => a - b - NONE.cut;\nexport function off(price: number, cut: number): number {\n  return Math.max(0, less(price, cut));\n}\n").unwrap();
    assert_eq!(one, lock());
    let (_, out, _) = holdsup(&d, &["check", "price_proof.py"]);
    assert!(out.contains("less"), "{out}");
    let (_, out, _) = holdsup(&d, &["check", "price.proof.ts"]);
    for text in ["nobody changes these while the program runs: NONE (price.ts)", "nobody replaces the built-ins of JavaScript: Math.max"] {
        assert!(out.contains(text), "{text}: {out}");
    }
}

const GO_LIBRARY: &str = "github.com/derpx06/holdsup/frontends/go";

#[test]
fn go_programs_import_the_library_by_its_public_name() {
    let d = project("go-public");
    for f in ["price.ts", "price.proof.ts", "price.py", "price_proof.py"] {
        std::fs::remove_file(d.join(f)).unwrap();
    }
    let library = sys::real(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../frontends/go")).unwrap();
    let write = |f: &str, text: &str| {
        std::fs::create_dir_all(d.join(f).parent().unwrap()).unwrap();
        std::fs::write(d.join(f), text).unwrap()
    };
    write("go.mod", "module example.com/shop\n\ngo 1.24\n");
    write("shop.go", "package shop\n\nfunc Less(n int) int { return n - 1 }\n");
    write("less_holdsup_test.go", &format!("//go:build holdsup\n\npackage shop\n\nimport \"{GO_LIBRARY}\"\n\nvar _ = holdsup.Contract(Less, holdsup.Spec{{Inputs: holdsup.Inputs{{\"n\": holdsup.Int(0, 9)}}, Ensures: holdsup.Rules{{\"not negative\": func(result, n int) bool {{ return result >= 0 }}}}}})\n"));
    let found = || {
        let (code, out, err) = holdsup(&d, &["check"]);
        assert!(code == 1 && out.contains("Less(n: 0) returned -1"), "{code} {out} {err}");
    };
    // With nothing about holdsup in go.mod.
    found();
    // A project's own copy of the library is never what contracts are read with: this one has nothing in it.
    write("fake/go.mod", &format!("module {GO_LIBRARY}\n\ngo 1.24\n"));
    write("fake/holdsup.go", "package holdsup\n");
    write("go.mod", &format!("module example.com/shop\n\ngo 1.24\n\nrequire {GO_LIBRARY} v0.1.0\n\nreplace {GO_LIBRARY} => ./fake\n"));
    found();
    // With the library that the program has, `go test` runs the contracts, and `go mod tidy` accepts the proof file.
    std::fs::remove_dir_all(d.join("fake")).unwrap();
    write("go.mod", &format!("module example.com/shop\n\ngo 1.24\n\nrequire {GO_LIBRARY} v0.1.0\n\nreplace {GO_LIBRARY} => {library:?}\n"));
    write("contracts_test.go", &format!("package shop_test\n\nimport (\n\t\"testing\"\n\n\t\"{GO_LIBRARY}/holdsuptest\"\n)\n\nfunc TestContracts(t *testing.T) {{ holdsuptest.Check(t, \"./...\") }}\n"));
    let go = |args: &[&str]| Command::new("go").current_dir(&d).env("GOPROXY", "off").env("HOLDSUP_BIN", env!("CARGO_BIN_EXE_holdsup")).args(args).output().unwrap();
    let tidy = go(&["mod", "tidy"]);
    assert!(tidy.status.success(), "{tidy:?}");
    let test = go(&["test", "./..."]);
    let said = String::from_utf8_lossy(&test.stdout);
    assert!(!test.status.success() && said.contains("Less(n: 0) returned -1"), "{test:?}");
    found();
    // A range that another file makes can't be mixed with the ones of the contract's file. The message says what to do.
    std::fs::create_dir(d.join("rules")).unwrap();
    write("rules/ranges.go", &format!("package rules\n\nimport \"{GO_LIBRARY}\"\n\nvar Small = holdsup.Int(0, 9)\n"));
    write("less_holdsup_test.go", &format!("//go:build holdsup\n\npackage shop\n\nimport (\n\t\"{GO_LIBRARY}\"\n\n\t\"example.com/shop/rules\"\n)\n\nvar _ = holdsup.Contract(Less, holdsup.Spec{{Inputs: holdsup.Inputs{{\"n\": rules.Small}}, Ensures: holdsup.Rules{{\"not negative\": func(result, n int) bool {{ return result >= 0 }}}}}})\n"));
    let (code, out, err) = holdsup(&d, &["check"]);
    assert!(code == 3 && out.contains("write the range in this file") && !out.contains("\"holdsup\".Domain"), "{code} {out} {err}");
    // A helper in another package that declares a contract is not a way to have it skipped in silence.
    write("rules/ranges.go", &format!("package rules\n\nimport hs \"{GO_LIBRARY}\"\n\nfunc Positive(fn any) struct{{}} {{\n\treturn hs.Contract(fn, hs.Spec{{Inputs: hs.Inputs{{\"n\": hs.Int(0, 9)}}, Ensures: hs.Rules{{\"positive\": func(r, n int) bool {{ return r > 0 }}}}}})\n}}\n"));
    write("less_holdsup_test.go", "//go:build holdsup\n\npackage shop\n\nimport \"example.com/shop/rules\"\n\nvar _ = rules.Positive(Less)\n");
    let (code, out, err) = holdsup(&d, &["check"]);
    assert!(code == 3 && out.contains("rules/ranges.go") && out.contains("a contract must be declared at the top level"), "{code} {out} {err}");
    // Nor in a package that uses C, which isn't read from its source.
    let cgo = Command::new("go").args(["env", "CGO_ENABLED"]).output().unwrap();
    if String::from_utf8_lossy(&cgo.stdout).trim() == "1" {
        let helper = std::fs::read_to_string(d.join("rules/ranges.go")).unwrap().replace("package rules\n", "package rules\n\nimport \"C\"\n");
        write("rules/ranges.go", &helper);
        let (code, out, err) = holdsup(&d, &["check"]);
        assert!(code == 3 && out.contains("rules/ranges.go") && out.contains("uses C"), "{code} {out} {err}");
    }
    // One mistake in a proof file doesn't say that the files next to it have no contract.
    std::fs::remove_dir_all(d.join("rules")).unwrap();
    write("less_holdsup_test.go", &format!("//go:build holdsup\n\npackage shop\n\nimport \"{GO_LIBRARY}\"\n\nvar _ = holdsup.Contract(Less, holdsup.Spec{{Inputs: holdsup.Inputs{{\"n\": holdsup.Int(0, 9)}}}})\n"));
    write("oops_holdsup_test.go", "//go:build holdsup\n\npackage shop\n\nvar oops int = \"s\"\n");
    write("other/other.go", "package other\n\nfunc Same(n int) int { return n }\n");
    write("other/other_holdsup_test.go", &format!("//go:build holdsup\n\npackage other\n\nimport \"{GO_LIBRARY}\"\n\nvar _ = holdsup.Contract(Same, holdsup.Spec{{Inputs: holdsup.Inputs{{\"n\": holdsup.Int(0, 9)}}}})\n"));
    let (code, out, err) = holdsup(&d, &["check"]);
    assert!(code == 3 && out.contains("oops_holdsup_test.go") && !out.contains("found no contract"), "{code} {out} {err}");
}

#[test]
fn a_lock_does_not_depend_on_the_system() {
    let d = project("system");
    let library = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../frontends/go");
    let write = |f: &str, text: String| std::fs::write(d.join(f), text).unwrap();
    write("go.mod", format!("module example.com/half\n\ngo 1.22\n\nrequire github.com/derpx06/holdsup/frontends/go v0.1.0\n\nreplace github.com/derpx06/holdsup/frontends/go => {:?}\n", sys::real(&library).unwrap()));
    write("half.go", "package half\n\nfunc Half(n int) int { return n / 2 }\n".into());
    write("half_holdsup_test.go", "package half\n\nimport \"github.com/derpx06/holdsup/frontends/go\"\n\nvar _ = holdsup.Contract(Half, holdsup.Spec{Inputs: holdsup.Inputs{\"n\": holdsup.Int(0, 9)}, Ensures: holdsup.Rules{\"smaller\": func(result, n int) bool { return result <= n }}})\n".into());
    for f in ["price.proof.ts", "price_proof.py"] {
        std::fs::remove_file(d.join(f)).unwrap();
    }
    let lock = |flags: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_holdsup")).current_dir(&d).env("CGO_ENABLED", "0").env("GOFLAGS", flags).arg("lock").output().unwrap();
        assert!(out.status.success(), "{out:?}");
        std::fs::read_to_string(d.join("holdsup.lock")).unwrap()
    };
    // Another processor would do, too, but only a few computers can run its programs.
    let one = lock("-mod=mod");
    assert!(one.contains("int has 64 bits") && !one.contains("without cgo"), "{one}");
    assert_eq!(one, lock("-mod=mod -tags=other"));
    let (_, out, _) = holdsup(&d, &["check", "half_holdsup_test.go"]);
    assert!(out.contains("the code is built for "), "{out}");
}

#[test]
fn compiled_typescript_is_left_out_and_said_so() {
    let d = project("outdir");
    for f in ["price.py", "price_proof.py"] {
        std::fs::remove_file(d.join(f)).unwrap();
    }
    std::fs::write(d.join("tsconfig.json"), "{\n  \"compilerOptions\": { \"module\": \"commonjs\", \"outDir\": \"./out\" }\n}\n").unwrap();
    std::fs::create_dir_all(d.join("out")).unwrap();
    std::fs::write(d.join("out/price.proof.js"), "\"use strict\";\nconst holdsup_1 = require(\"holdsup\");\n").unwrap();
    let (code, out, err) = holdsup(&d, &["check"]);
    assert!(!out.contains("out/price.proof.js") && err.contains("out/price.proof.js` is not checked"), "{code} {out} {err}");
}

/// What one rule does to the result, the next rule would see, and be judged for.
#[test]
fn a_rule_that_changes_the_result_gets_no_verdict() {
    let cases = [
        ("ruby", "s.rb", "def sorted(xs) = xs.sort\n", "s_proof.rb", "require \"holdsup\"\nrequire_relative \"s\"\ncontract method(:sorted), inputs: { xs: array(int(0, 9), max: 4) },\n  ensures: { \"starts with the smallest\" => ->(r, xs:) { r.shift == xs.min }, \"keeps the length\" => ->(r, xs:) { r.size == xs.size } }\n"),
        ("lua", "s.lua", "return { sorted = function(xs) local out = { (table.unpack or unpack)(xs) } table.sort(out) return out end }\n", "s_proof.lua", "local h = require \"holdsup\"\nlocal s = require \"s\"\nh.contract(s.sorted, { inputs = { xs = h.list(h.int(0, 9), { max = 4 }) },\n  ensures = { [\"starts with the smallest\"] = function(r) return table.remove(r, 1) == nil or true end, [\"keeps the length\"] = function(r, i) return #r == #i.xs end } })\n"),
        ("perl", "S.pm", "package S;\nsub sorted { my ($xs) = @_; [sort { $a <=> $b } @$xs] }\n1;\n", "s.proof.pl", "use Holdsup;\nuse S;\ncontract \\&S::sorted, inputs => [xs => array(integer(0, 9), max => 4)],\n  ensures => ['takes the first' => sub { shift @{ $_[0] }; 1 }, 'keeps the length' => sub { my ($r, %in) = @_; @$r == @{ $in{xs} } }];\n"),
    ];
    for (program, code, source, proof, contract) in cases {
        if Command::new(program).arg(if program == "lua" { "-v" } else { "--version" }).output().is_err() {
            println!("skipped {program}: not installed");
            continue;
        }
        let d = project(&format!("changed-result-{program}"));
        std::fs::write(d.join(code), source).unwrap();
        std::fs::write(d.join(proof), contract).unwrap();
        let (status, out, err) = holdsup(&d, &["check", "--accept", "TESTED", proof]);
        let text = out + &err;
        assert!(status == 3 && text.contains("changes the result") && !text.contains("BROKEN"), "{program}: {status} {text}");
    }
}

#[test]
fn inputs_that_were_tried_are_counted_once() {
    if Command::new("ruby").arg("--version").output().is_err() {
        println!("skipped: ruby is not installed");
        return;
    }
    let d = project("counted");
    std::fs::write(d.join("s.rb"), "def same(b) = b\n").unwrap();
    std::fs::write(d.join("s_proof.rb"), "require \"holdsup\"\nrequire_relative \"s\"\ncontract method(:same), inputs: { b: bool }, ensures: { \"the same\" => ->(r, b:) { r == b } }\n").unwrap();
    let (status, out, err) = holdsup(&d, &["check", "--accept", "TESTED", "s_proof.rb"]);
    assert!(status == 0 && out.contains("2 inputs tried") && !out.contains("1000 inputs"), "{status} {out}{err}");
}

#[test]
fn review_shows_what_the_code_does_so_that_a_wrong_rule_can_be_seen() {
    let d = project("review");
    for f in ["price.ts", "price.proof.ts", "price.py", "price_proof.py"] {
        std::fs::remove_file(d.join(f)).unwrap();
    }
    // A wrong rule: the price after a discount may not be negative, and this one never says so.
    std::fs::write(d.join("price.py"), "def off(price: int, cut: int) -> int:\n    return price - cut\n").unwrap();
    std::fs::write(d.join("price_proof.py"), "from holdsup import contract, ints\nfrom price import off\n\ncontract(off, inputs={\"price\": ints(0, 100), \"cut\": ints(0, 3)}, ensures={\"not above the price\": lambda result, price, cut: result <= price})\n").unwrap();
    let (code, out, err) = holdsup(&d, &["review"]);
    assert_eq!(code, 0, "{out} {err}");
    for part in ["cut is an integer from 0 to 3", "not above the price: result <= price", "off(price: 0, cut: 3) returned -3", "returned 100", "`cut` only goes from 0 to 3"] {
        assert!(out.contains(part), "{part}\n{out}");
    }
    // A rule that the code breaks is shown with the input, and a function that only gives one result is pointed out.
    std::fs::write(d.join("one.ts"), "export function one(n: number): number {\n  return 1;\n}\n").unwrap();
    std::fs::write(d.join("one.proof.ts"), "import { contract, int } from \"holdsup\";\nimport { one } from \"./one.ts\";\n\ncontract(one, { inputs: { n: int(0, 100) }, ensures: { \"is zero\": (result) => result === 0 } });\n").unwrap();
    let (code, out, err) = holdsup(&d, &["review", "one.proof.ts"]);
    assert!(code == 0 && out.contains("breaks the rule is zero") && out.contains("every allowed input returned 1"), "{code} {out} {err}");
    let (code, out, _) = holdsup(&d, &["review", "--json"]);
    let j: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert!(code == 0 && j["contracts"].as_array().is_some_and(|c| c.len() == 2), "{out}");
    let _ = std::fs::remove_dir_all(&d);
}

/// A person approves rules by what `review` shows them. So it says no more than it knows, and runs no more than `check` runs.
#[test]
fn review_does_not_hide_what_check_would_report() {
    let fresh = |name: &str, code: &str, contract: &str| {
        let d = project(&format!("review-{name}"));
        for f in ["price.ts", "price.proof.ts", "price.py", "price_proof.py"] {
            std::fs::remove_file(d.join(f)).unwrap();
        }
        std::fs::write(d.join("m.py"), code).unwrap();
        std::fs::write(d.join("m_proof.py"), format!("from holdsup import contract, ints\nfrom m import f\n\n{contract}\n")).unwrap();
        d
    };
    let same = "def f(x: int) -> int:\n    return x\n";
    let on = |rules: &str| format!("contract(f, inputs={{\"x\": ints(0, 100)}}, ensures={{{rules}}})");
    let says = |d: &std::path::Path, args: &[&str], code: i32, part: &str| {
        let (status, out, err) = holdsup(d, args);
        assert!(status == code && format!("{out}{err}").contains(part), "{}: {status}, wanted {code} and {part:?}\n{out}{err}", d.display());
        out
    };

    // A rule that fails itself for some input was shown as if it held there.
    let d = fresh("raises", "def f(x: int) -> int:\n    return 0\n", &on("\"small\": lambda result, x: x // result < x"));
    says(&d, &["review"], 0, "the rule small gave neither yes nor no");
    // `check` runs nothing when it can't read a `requires`, so `review` doesn't either.
    let d = fresh("unread", same, "import os\n\ncontract(f, inputs={\"x\": ints(0, 100)}, requires={\"ok\": lambda x: os.system(\"touch RAN\") == 0}, ensures={\"same\": lambda result, x: result == x})");
    says(&d, &["review"], 2, "was not run");
    assert!(!d.join("RAN").exists());
    // A function that stops the process for an input has failed for it.
    let d = fresh("dies", "import os\n\ndef f(x: int) -> int:\n    if x == 100:\n        os._exit(7)\n    return x\n", &on("\"same\": lambda result, x: result == x"));
    says(&d, &["review", "--try"], 0, "breaks the rule never fails");
    let d = fresh("unloadable", "import os\nRATE = os.environ[\"NO_SUCH_RATE\"]\n\ndef f(x: int) -> int:\n    return x\n", &on("\"same\": lambda result, x: result == x"));
    says(&d, &["review"], 3, "can't be loaded");
    // A proof file in which nothing was found.
    let d = fresh("silent", same, &on("\"same\": lambda result, x: result == x"));
    std::fs::write(d.join("other_proof.py"), "from holdsup import contract, ints\nfrom m import f\n").unwrap();
    says(&d, &["review"], 3, "found no contract in this file");
    let d = fresh("endless", "def f(x: int) -> int:\n    while True:\n        pass\n", &on("\"same\": lambda result, x: result == x"));
    says(&d, &["review", "--timeout", "1"], 2, "did not finish in time");
    let d = fresh("empty", same, "contract(f, inputs={\"x\": ints(10, 3)}, ensures={\"same\": lambda result, x: result == x})");
    let out = says(&d, &["review"], 2, "the range for `x` contains no values");
    assert!(!out.contains("returned") && !out.contains("only goes from"), "{out}");
    let d = fresh("may", "def f(x: int) -> int:\n    if x > 5:\n        raise ValueError(\"big\")\n    return x\n", "contract(f, inputs={\"x\": ints(0, 100)}, ensures={\"same\": lambda result, x: result == x}, may_raise=lambda x: x > 7)");
    says(&d, &["review"], 0, "breaks the rule fails only when allowed");
    let d = fresh("long", "def f(x: int) -> str:\n    return \"a\" * 100_000 + str(x)\n", &on("\"text\": lambda result: len(result) > 0"));
    let out = says(&d, &["review", "--try"], 0, "…");
    assert!(out.len() < 5_000 && !out.contains("every allowed input"), "{} bytes", out.len());
    // After three slow inputs it stops, and says so: here the broken one comes later.
    let d = fresh("gives-up", "def f(x: int) -> int:\n    while x >= 50:\n        pass\n    return -1 if x == 3 else x\n", &on("\"not negative\": lambda result: result >= 0"));
    says(&d, &["review", "--timeout", "1"], 2, "stopped after 3 slow inputs");
    // A long argument doesn't push the next one out of sight.
    let d = fresh("wide", "def f(items: list[int], off: int) -> int:\n    return -1 if off > 5 else 0\n", "contract(f, inputs={\"items\": lists(ints(1000000, 2000000), min=40, max=40), \"off\": ints(0, 100)}, ensures={\"positive\": lambda result: result >= 0})");
    std::fs::write(d.join("m_proof.py"), std::fs::read_to_string(d.join("m_proof.py")).unwrap().replace("contract, ints", "contract, ints, lists")).unwrap();
    says(&d, &["review"], 0, "…, off: ");
    // Nothing is proven by it, and `--help` says what its exit code means.
    says(&d, &["--help"], 0, "`review` ends with 0");
}
