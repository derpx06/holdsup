//! Failing inputs, kept as tests, and `holdsup replay`, which those tests run.

use crate::{langs, work};
use crate::show::value;
use engine::check::{FAILS_AS_ALLOWED, NEVER_FAILS};
use engine::inputs::from_json;
use engine::report::{rule_ids, slug};
use engine::runner::{Program, Real, RunError, Runner};
use engine::{Report, Verdict};
use serde_json::{Value as Json, json};
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;
use vir_interp::in_domain;

/// What running a rule again showed.
pub enum Again {
    Holds(Json),
    Fails(Json),
}

/// Runs the real function once and looks at one rule. `id` is what `check` prints: `file#function/rule`.
pub fn replay(root: &Path, id: &str, input: &Json, timeout: Option<Duration>) -> Result<Again, String> {
    let (contract, rule) = id.rsplit_once('/').filter(|(c, _)| c.contains('#')).ok_or_else(|| format!("`{id}` is not the id of a rule. `holdsup check --json` lists them"))?;
    let file = contract.split('#').next().unwrap_or("").to_owned();
    let Some((lang, files)) = langs::find(root, &[file], None)?.pop() else { return Err("that file holds no contracts".into()) };
    let missing = || format!("there is no contract `{contract}`");
    let (contracts, mut runner) = if !lang.frontend.is_empty() {
        let p = lang.read(root, &files, timeout)?;
        if let Some(e) = p.errors.first() {
            return Err(format!("{}:{}: {}", e.file, e.line, e.message));
        }
        (p.module.contracts, Runner::new(p.runner))
    } else if lang.runner.is_empty() {
        // The program is built and has started, so if it dies, that is what the function does.
        let answer = Mutex::new(None);
        let visit = |c: &vir::Contract, name: &str, real: &mut dyn Program| {
            if c.id == contract {
                let died = |m: String| Real { allowed: true, returned: None, threw: Some(m), may_fail: false, rules: vec![], unsure: vec![], shown: None };
                let run = || match real.call(name, input) {
                    Err(RunError::Died(m)) => Ok(died(m.lines().find(|l| !l.trim().is_empty()).unwrap_or("the end of the whole program").trim().to_owned())),
                    r => r,
                };
                *answer.lock().expect("no panic") = Some(look(c, rule, input, run));
            }
        };
        let set = backends::Settings { root, home: &langs::home(), inputs: 0, timeout, visit: Some(&visit) };
        let problems = work::outside(lang, &files, &set).map_or(vec![], |d| d.1);
        return answer.into_inner().expect("no panic").unwrap_or_else(|| Err(problems.first().map_or_else(missing, |p| format!("{}:{}: {}", p.file, p.line, p.message))));
    } else {
        lang.describe(root, &files, timeout)?
    };
    let c = contracts.iter().find(|c| c.id == contract).ok_or_else(missing)?;
    look(c, rule, input, || runner.call(contract, input))
}

fn look(c: &vir::Contract, rule: &str, input: &Json, run: impl FnOnce() -> Result<Real, RunError>) -> Result<Again, String> {
    let fits = |(name, d): &(String, vir::Domain)| input.get(name).and_then(|v| from_json(v, &d.ty())).is_some_and(|v| in_domain(d, &v));
    if input.as_object().is_none_or(|o| o.len() != c.inputs.len()) || !c.inputs.iter().all(fits) {
        return Err(format!("{} doesn't take this input, so this test checks nothing", c.id));
    }
    let real = run().map_err(|e| format!("could not run it: {e}"))?;
    // In the order of `check`, which starts with the rule that every contract has.
    let names: Vec<&str> = std::iter::once(if c.may_fail.is_some() { FAILS_AS_ALLOWED } else { NEVER_FAILS }).chain(c.ensures.iter().map(|r| r.name.as_str())).collect();
    let at = rule_ids(names.iter().copied()).iter().position(|id| id == rule);
    at.and_then(|at| judge(&real, names[at], at == 0)).ok_or_else(|| format!("{} has no rule `{rule}`, no longer allows this input, or can't tell, so this test checks nothing", c.id))
}

fn judge(r: &Real, rule: &str, own: bool) -> Option<Again> {
    if !r.allowed || r.unsure.iter().any(|n| n == rule) {
        return None;
    }
    let what = json!({"returned": r.shown.as_ref().or(r.returned.as_ref()), "failure": r.threw});
    // Rules about the result say nothing about a call that has none.
    let holds = if own || r.threw.is_some() { r.threw.is_none() || r.may_fail } else { r.rules.iter().find(|(n, _)| n == rule)?.1 };
    Some(if holds { Again::Holds(what) } else { Again::Fails(what) })
}

/// Writes a test for a broken rule. Returns where, or `None` for a language without such a test.
pub fn write_test(root: &Path, r: &Report, number: usize) -> Option<String> {
    let input = r.input.as_ref().filter(|_| r.verdict == Verdict::Broken)?;
    let file = r.contract.split('#').next()?;
    let title = format!("{}: {}", r.function, r.rule);
    // JSON text is also a valid literal in JavaScript and Python. Its quotes and backslashes are escaped twice, as text in text.
    let quote = |s: &str| json!(s).to_string();
    let (id, input, title) = (quote(&r.id), quote(&input.to_string()), quote(&title));
    let (ending, text) = if file.ends_with("_proof.py") {
        let name: String = slug(&r.rule).chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
        (
            "_test.py",
            format!(
                "# An input that broke this rule. Copy this file into your tests to keep it. Run it from the project's main folder.\n\
                 import os\nimport shutil\nimport subprocess\nimport sys\n\n\ndef test_{name}():\n    {title}\n\
                 \x20   # Without the command on PATH, the package in this Python has it.\n\
                 \x20   found = os.environ.get(\"HOLDSUP_BIN\") or shutil.which(\"holdsup\")\n\
                 \x20   holdsup = [found] if found else [sys.executable, \"-m\", \"holdsup\"]\n\
                 \x20   subprocess.run([*holdsup, \"replay\", {id}, {input}], check=True)\n"
            ),
        )
    } else if [".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs"].iter().any(|e| file.ends_with(e)) {
        // On Windows, npm makes `holdsup` a script. Only a shell starts that, and no text is safe to pass through every shell.
        let both = quote(&json!([r.id, r.input]).to_string());
        let has = |name: &str| std::fs::read_to_string(root.join("package.json")).is_ok_and(|p| p.contains(&format!("\"{name}\"")));
        let test = if has("vitest") { "import { test } from \"vitest\";\n" } else if has("jest") { "" } else { "import { test } from \"node:test\";\n" };
        (
            ".repro.mjs",
            format!(
                "// An input that broke this rule. Copy this file into your tests to keep it. Run it from the project's main folder.\n\
                 import {{ execSync }} from \"node:child_process\";\n{test}\n\
                 test({title}, () => {{\n  execSync(\"holdsup replay -\", {{ input: {both}, stdio: [\"pipe\", \"inherit\", \"inherit\"] }});\n}});\n"
            ),
        )
    } else {
        return None;
    };
    let dir = root.join(".holdsup/repro");
    std::fs::create_dir_all(&dir).ok()?;
    let _ = std::fs::write(root.join(".holdsup/.gitignore"), "*\n");
    let safe: String = r.function.chars().map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' }).collect();
    let name = if ending.starts_with('_') { format!("{safe}_{number}{ending}") } else { format!("{safe}-{number}{ending}") };
    std::fs::write(dir.join(&name), text).ok()?;
    Some(format!(".holdsup/repro/{name}"))
}

pub fn text(a: &Again) -> String {
    let (word, j) = match a {
        Again::Holds(j) => ("The rule holds for this input", j),
        Again::Fails(j) => ("The rule is broken for this input", j),
    };
    match j["failure"].as_str() {
        Some(f) => format!("{word}. The function failed with {}", engine::texts::lines(f)),
        None => format!("{word}. The function returned {}", value(&j["returned"])),
    }
}
