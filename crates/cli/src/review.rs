//! `holdsup review`: what each contract allows and what the code then does, so that a person can see a rule that says the wrong thing.

use crate::langs::{self, Language};
use crate::show;
use crate::work::Settings;
use engine::check::describe;
use engine::inputs::{inputs_json, samples};
use engine::runner::{Program, RunError, Runner};
use engine::texts;
use serde_json::{Value as Json, json};
use std::path::PathBuf;
use vir::{Contract, Domain};

/// One input and what the code did with it.
pub struct Example {
    pub inputs: Json,
    /// `returned 3`, or `failed with ...`.
    pub outcome: String,
    /// The rules that were false for it.
    pub broken: Vec<String>,
}

pub struct Review {
    pub id: String,
    pub function: String,
    pub file: String,
    pub line: u32,
    pub inputs: Vec<(String, String)>,
    pub requires: Vec<String>,
    pub rules: Vec<(String, String)>,
    pub examples: Vec<Example>,
    /// What a person should look at again.
    pub notes: Vec<String>,
}

/// With fewer values than this, a range of whole numbers is pointed out.
const NARROW: u32 = 10;
/// How many examples are shown, apart from the ones that break a rule.
const SHOWN: usize = 6;

pub fn run(found: Vec<(&'static Language, Vec<PathBuf>)>, set: &Settings) -> Result<(Vec<Review>, Vec<langs::Problem>, Vec<String>), String> {
    let (mut reviews, mut errors, mut left) = (Vec::new(), Vec::new(), Vec::new());
    for (lang, files) in found {
        if lang.frontend.is_empty() {
            left.push(format!("{} has no review yet: it works for Python, TypeScript, JavaScript and Go", lang.name));
            continue;
        }
        let p = lang.read(&set.root, &files, set.timeout)?;
        errors.extend(p.errors);
        let mut runner = Runner::new(p.runner);
        for (i, c) in p.module.contracts.iter().enumerate() {
            // Code that can't be read might write files or use the network, so it only runs when that was asked for.
            if let Err(why) = &c.function
                && !set.try_unread
            {
                left.push(format!("{} was not run, because holdsup can't read it ({}). Add --try if it is safe to run", c.label, why.reason));
                continue;
            }
            reviews.push(one(c, &mut runner, set.inputs.unwrap_or(200), i as u64));
        }
    }
    Ok((reviews, errors, left))
}

fn one(c: &Contract, runner: &mut dyn Program, tries: usize, seed: u64) -> Review {
    let mut out = Review {
        id: c.id.clone(),
        function: c.label.clone(),
        file: c.file.clone(),
        line: c.line,
        inputs: c.inputs.iter().map(|(n, d)| (n.clone(), describe(d))).collect(),
        requires: c.requires.iter().map(|r| r.text.clone()).collect(),
        rules: c.ensures.iter().map(|r| (r.name.clone(), r.text.clone())).chain(c.may_fail.iter().map(|r| ("may fail if".into(), r.text.clone()))).collect(),
        examples: Vec::new(),
        notes: Vec::new(),
    };
    let (mut ran, mut seen) = (0usize, Vec::<(Example, Option<f64>)>::new());
    for v in samples(&c.inputs, tries, seed) {
        let inputs = inputs_json(&c.inputs, &v);
        let real = match runner.call(&c.id, &inputs) {
            Ok(r) => r,
            // Slow and large inputs say nothing about the rules.
            Err(RunError::Timeout | RunError::Memory) => continue,
            Err(e) => {
                out.notes.push(format!("the code could not be run: {e}"));
                break;
            }
        };
        ran += 1;
        if !real.allowed {
            continue;
        }
        let value = real.shown.as_ref().or(real.returned.as_ref()).unwrap_or(&Json::Null);
        let outcome = match &real.threw {
            Some(why) => format!("failed with {why}"),
            None => format!("returned {}", show::value(value)),
        };
        let mut broken: Vec<String> = real.rules.iter().filter(|(n, ok)| !ok && !real.unsure.contains(n)).map(|(n, _)| n.clone()).collect();
        if real.threw.is_some() && !real.may_fail {
            broken.push("never fails".into());
        }
        // What makes a result small or large: its value, or how long it is.
        let size = match value {
            _ if real.threw.is_some() => None,
            Json::Number(n) => n.as_f64(),
            Json::String(t) => Some(t.chars().count() as f64),
            Json::Array(xs) => Some(xs.len() as f64),
            _ => None,
        };
        seen.push((Example { inputs: texts::inputs(&c.inputs, &inputs), outcome, broken }, size));
    }
    let allowed = seen.len();
    let same = seen.iter().all(|e| e.0.outcome == seen[0].0.outcome);
    let first = seen.first().map(|e| e.0.outcome.clone());
    out.examples = pick(seen);
    if ran > 0 && allowed == 0 {
        out.notes.push(format!("none of the {ran} tried inputs passes `requires`, so the rules may promise nothing"));
    } else if allowed * 10 < ran {
        out.notes.push(format!("only {allowed} of {ran} tried inputs pass `requires`: see that it isn't stricter than you mean"));
    }
    if allowed > 1 && same && let Some(x) = first {
        out.notes.push(format!("every allowed input {x}: the rules were only tried on one result"));
    }
    if c.ensures.is_empty() {
        out.notes.push("there is no rule about the result, only that the function doesn't fail".into());
    }
    out.notes.extend(c.inputs.iter().filter_map(|(n, d)| narrow(n, d)));
    out
}

/// The first input, the ones with the smallest and the largest result, and the first that breaks each rule or gives a new result.
fn pick(mut seen: Vec<(Example, Option<f64>)>) -> Vec<Example> {
    let sized = |i: &usize| seen[*i].1.filter(|v| !v.is_nan()).map(|v| (*i, v));
    let all = 0..seen.len();
    let small = all.clone().filter_map(|i| sized(&i)).min_by(|a, b| a.1.total_cmp(&b.1)).map(|e| e.0);
    // `max_by` takes the last of equals, and the first one has the simpler input.
    let large = all.clone().rev().filter_map(|i| sized(&i)).max_by(|a, b| a.1.total_cmp(&b.1)).map(|e| e.0);
    let (mut chosen, mut broken) = (Vec::<usize>::new(), Vec::<&String>::new());
    for i in all.clone().take(1).chain(small).chain(large) {
        if !chosen.iter().any(|&c| seen[c].0.outcome == seen[i].0.outcome) {
            chosen.push(i);
        }
    }
    broken.extend(chosen.iter().flat_map(|&i| &seen[i].0.broken));
    for i in all {
        let new_break = seen[i].0.broken.iter().any(|r| !broken.contains(&r));
        if new_break || chosen.len() < SHOWN && !chosen.iter().any(|&c| seen[c].0.outcome == seen[i].0.outcome) {
            broken.extend(&seen[i].0.broken);
            chosen.push(i);
        }
    }
    // Taken out from the back, so that the other places stay.
    let mut order: Vec<(usize, usize)> = chosen.into_iter().enumerate().map(|(at, i)| (i, at)).collect();
    order.sort_unstable_by(|a, b| b.0.cmp(&a.0));
    let mut picked: Vec<(usize, Example)> = order.into_iter().map(|(i, at)| (at, seen.swap_remove(i).0)).collect();
    picked.sort_by_key(|e| e.0);
    picked.into_iter().map(|e| e.1).collect()
}

/// A range that leaves out most of what the code could get.
fn narrow(name: &str, d: &Domain) -> Option<String> {
    match d {
        Domain::F64Whole(lo, hi) | Domain::BvRange { lo, hi, .. } | Domain::IntRange(Some(lo), Some(hi)) if hi - lo < NARROW.into() => {
            Some(format!("`{name}` only goes from {lo} to {hi}: nothing is claimed about other values"))
        }
        Domain::Array { max, .. } if *max < 2 => Some(format!("`{name}` has at most {max} items: nothing is claimed about longer ones")),
        _ => None,
    }
}

fn args(j: &Json) -> String {
    j.as_object().into_iter().flatten().map(|(k, v)| format!("{k}: {}", show::value(v))).collect::<Vec<_>>().join(", ")
}

impl Review {
    pub fn to_json(&self) -> Json {
        json!({
            "contract": self.id, "function": self.function, "file": self.file, "line": self.line,
            "inputs": self.inputs.iter().map(|(n, d)| json!({"name": n, "allowed": d})).collect::<Vec<_>>(),
            "requires": self.requires,
            "rules": self.rules.iter().map(|(n, t)| json!({"name": n, "text": t})).collect::<Vec<_>>(),
            "examples": self.examples.iter().map(|e| json!({"inputs": e.inputs, "outcome": e.outcome, "broken": e.broken})).collect::<Vec<_>>(),
            "notes": self.notes,
        })
    }

    pub fn text(&self, st: show::Style) -> String {
        let line = |t: &str| texts::in_line(t);
        let mut out = format!("{}  {}:{}\n", st.bold(&line(&self.function)), line(&self.file), self.line);
        for (n, d) in &self.inputs {
            out += &format!("  {} is {}\n", line(n), line(d));
        }
        for r in &self.requires {
            out += &format!("  only if   {}\n", line(r));
        }
        for (n, t) in &self.rules {
            out += &format!("  rule      {}: {}\n", line(n), line(t));
        }
        out += "  what your code does\n";
        for e in &self.examples {
            out += &format!("    {}({}) {}\n", line(&self.function), line(&args(&e.inputs)), line(&e.outcome));
            for r in &e.broken {
                out += &format!("      breaks the rule {}\n", line(r));
            }
        }
        for n in &self.notes {
            out += &format!("  look again: {}\n", line(n));
        }
        out
    }
}
