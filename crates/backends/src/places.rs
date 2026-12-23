//! Asks CBMC for an input for each condition in the code that can be true or false, so that the real program can take that way too.
//! A line that CBMC misreads would otherwise only be noticed if one of the usual inputs gets there.

use crate::decide::{Item, Kind, Status};
use crate::tool::run;
use serde_json::Value as Json;
use std::path::Path;
use std::time::Duration;
use vir::{Contract, Domain, mask};

/// `args` are CBMC's without anything about its output. `skip` says which files don't belong to the user.
pub fn places(cbmc: &Path, args: Vec<String>, cwd: &Path, limit: Duration, skip: &dyn Fn(&str) -> bool, c: &Contract) -> Result<Vec<Item>, String> {
    // Failures were looked for before. Without them, this asks only for the conditions in the code.
    let mut a: Vec<String> = args.into_iter().filter(|a| !(a.ends_with("-check") || a.starts_with("--malloc-") || a == "--unwinding-assertions")).collect();
    a.extend(["--no-standard-checks", "--no-malloc-may-fail", "--cover", "condition", "--json-ui"].map(str::to_owned));
    let ask = |more: &str, limit| {
        let args: Vec<String> = a.iter().cloned().chain([more.to_owned()]).collect();
        run(cbmc, &args, cwd, limit, crate::tool::memory_mb()).ok().and_then(|o| serde_json::from_str::<Json>(&o.out).ok())
    };
    let part = |j: &Json, name: &str| -> Option<Vec<Json>> { j.as_array()?.iter().find_map(|m| m[name].as_array().cloned()) };
    let entry = format!("holdsup_contract_{}", c.label);
    let item = |goal: &Json, status, trace| {
        let at = &goal["sourceLocation"];
        let file = at["file"].as_str().unwrap_or("").to_owned();
        (!skip(&file)).then(|| Item { kind: Kind::Place, status, text: goal["description"].as_str().unwrap_or("").to_owned(), file, line: at["line"].as_str().and_then(|l| l.parse().ok()).unwrap_or(0), trace })
    };
    let answer = ask("--show-test-suite", limit);
    let Some((goals, tests)) = answer.as_ref().and_then(|j| Some((part(j, "goals")?, part(j, "tests").unwrap_or_default()))) else {
        // Too late, or too large. Then it only says which conditions there are.
        let all = ask("--show-properties", limit).as_ref().and_then(|j| part(j, "properties"));
        let all = all.ok_or("CBMC could not list the conditions in this code")?;
        return Ok(all.iter().filter(|p| p["sourceLocation"]["function"] != entry.as_str()).filter_map(|p| item(p, Status::Unknown, vec![])).collect());
    };
    let trace = |t: &Json| -> Vec<(String, u64)> {
        t["inputs"].as_array().into_iter().flatten().filter_map(|i| {
            let v = &i["value"];
            let bits = v["binary"].as_str().and_then(|b| u64::from_str_radix(b, 2).ok()).or_else(|| v["data"].as_bool().map(u64::from))?;
            Some((i["id"].as_str()?.to_owned(), bits))
        }).collect()
    };
    let inside = |t: &Json| {
        let t = trace(t);
        c.inputs.iter().all(|(n, d)| match d {
            Domain::BvRange { lo, hi, bits, signed } => t.iter().find(|x| x.0 == *n).is_some_and(|x| {
                let v = vir::bv_value(x.1, *bits, *signed);
                *lo <= v.into() && *hi >= v.into()
            }),
            Domain::BoolAny => true,
            _ => false,
        })
    };
    let mut out = Vec::new();
    for g in &goals {
        let test = tests.iter().find(|t| t["coveredGoals"].as_array().is_some_and(|c| c.contains(&g["goal"])));
        // The contract's own conditions include the ranges of the inputs, and those also have to be tried from outside.
        if g["sourceLocation"]["function"] == entry.as_str() && !test.is_some_and(inside) {
            continue;
        }
        out.extend(match (g["status"].as_str(), test) {
            (Some("satisfied"), Some(t)) => item(g, Status::Fails, trace(t)),
            (Some("failed"), _) => item(g, Status::Holds, vec![]),
            _ => item(g, Status::Unknown, vec![]),
        });
    }
    Ok(out)
}

/// CBMC says which ranges it used in the trace to the call, which exists if any input is allowed.
pub fn same_ranges(inputs: &[(String, Domain)], items: &[Item]) -> Result<(), String> {
    let Some(call) = items.iter().find(|i| i.kind == Kind::ReachesCall && i.status == Status::Fails) else { return Ok(()) };
    let used = |name: String| call.trace.iter().find(|t| t.0 == name).map(|t| t.1);
    for (n, d) in inputs {
        let elem = if let Domain::Array { elem, .. } = d { elem } else { d };
        let ends = match elem {
            Domain::BvRange { lo, hi, bits, .. } => {
                let low = |i: &num_bigint::BigInt| i128::try_from(i).unwrap_or_default() as u64;
                Some((mask(low(lo), *bits), mask(low(hi), *bits)))
            }
            Domain::F64Range(lo, hi) => Some((lo.to_bits(), hi.to_bits())),
            _ => None,
        };
        let same = ends.is_none_or(|(lo, hi)| used(format!("{n} lo")) == Some(lo) && used(format!("{n} hi")) == Some(hi));
        let longest = if let Domain::Array { max, .. } = d { used(format!("{n} max")) == Some(*max as u64) } else { true };
        if !same || !longest {
            return Err(format!("the prover read another range for `{n}` than your compiler. Write its ends as plain numbers"));
        }
    }
    Ok(())
}
