//! `holdsup review`: what each contract allows and what the code then does, so that a person can see a rule that says the wrong thing.

use crate::langs::{self, Language};
use crate::show;
use crate::work::{self, Settings};
use engine::check::{FAILS_AS_ALLOWED, NEVER_FAILS, blocked, describe};
use engine::inputs::{empty_part, inputs_json, samples};
use engine::runner::{Program, RunError, Runner};
use engine::texts;
use serde_json::{Value as Json, json};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use vir::{Contract, Domain};

/// One input and what the code did with it.
pub struct Example {
    pub inputs: Json,
    /// `returned 3`, or `failed with ...`.
    pub outcome: String,
    /// The rules that were false for it.
    pub broken: Vec<String>,
    /// The rules that said neither yes nor no, such as one that failed itself.
    pub unsure: Vec<String>,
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
    /// The function ran for an allowed input, and finished for each one that was tried.
    pub looked: bool,
}

/// With fewer values than this, a range of whole numbers is pointed out.
const NARROW: u32 = 10;
/// How many examples are shown, apart from the ones that break a rule.
const SHOWN: usize = 6;
/// A result or an argument that is longer is cut off where it is shown.
const LONG: usize = 200;

fn short(text: &str) -> String {
    match text.char_indices().nth(LONG) {
        Some((at, _)) => format!("{}…", &text[..at]),
        None => text.to_owned(),
    }
}

pub fn run(found: Vec<(&'static Language, Vec<PathBuf>)>, set: &Settings) -> Result<(Vec<Review>, Vec<langs::Problem>, Vec<String>), String> {
    let (mut reviews, mut errors, mut left) = (Vec::new(), Vec::new(), Vec::new());
    for (lang, files) in found {
        if lang.frontend.is_empty() {
            left.push(format!("{} has no review yet: it works for Python, TypeScript, JavaScript and Go", lang.name));
            continue;
        }
        let p = lang.read(&set.root, &files, set.timeout)?;
        let before = errors.len();
        errors.extend(p.errors);
        // As in `check`. One reason why nothing at all could be read is enough.
        if !p.module.contracts.is_empty() || errors.len() == before {
            let named = work::named(&set.root, p.module.contracts.iter().map(|c| c.id.as_str()), &errors);
            let unfound = work::unfound(&set.root, lang, &files, &named, &errors);
            errors.extend(unfound);
        }
        let mut runner = Runner::new(p.runner);
        for (i, c) in p.module.contracts.iter().enumerate() {
            // Code that can't be read might write files or use the network, so it only runs when that was asked for.
            if let Some(why) = blocked(c)
                && !set.try_unread
            {
                left.push(format!("{} was not run, because holdsup can't read it ({}). Add --try if it is safe to run", c.label, why.reason));
                continue;
            }
            match one(c, &mut runner, set.inputs.unwrap_or(200), i as u64) {
                Ok(r) => reviews.push(r),
                Err(e) => errors.push(langs::Problem { file: c.file.clone(), line: c.line.into(), message: format!("could not run the function: {e}") }),
            }
        }
    }
    Ok((reviews, errors, left))
}

fn one(c: &Contract, runner: &mut dyn Program, tries: usize, seed: u64) -> Result<Review, RunError> {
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
        looked: false,
    };
    if let Some(name) = c.inputs.iter().find_map(|(n, d)| empty_part(n, d)) {
        out.notes.push(format!("the range for `{name}` contains no values, so no input is allowed: the rules promise nothing"));
        return Ok(out);
    }
    let never = if c.may_fail.is_some() { FAILS_AS_ALLOWED } else { NEVER_FAILS };
    let (mut ran, mut costly, mut slow, mut seen) = (0usize, 0, None, Vec::<(Example, Option<f64>)>::new());
    for (tried, v) in samples(&c.inputs, tries, seed).into_iter().enumerate() {
        // Each slow call takes as long as thousands of others.
        if costly == 3 {
            out.notes.push(format!("stopped after 3 slow inputs, with {tried} of {tries} tried: nothing is known about the others"));
            break;
        }
        let inputs = inputs_json(&c.inputs, &v);
        let began = Instant::now();
        let answer = runner.call(&c.id, &inputs);
        if let Err(e) = &answer {
            costly += usize::from(matches!(e, RunError::Timeout) || began.elapsed() > Duration::from_secs(1));
        }
        let shown = texts::inputs(&c.inputs, &inputs);
        let (outcome, broken, unsure, value) = match answer {
            Ok(real) => {
                ran += 1;
                if !real.allowed {
                    continue;
                }
                let value = real.shown.or(real.returned).unwrap_or(Json::Null);
                let not = |unsure: bool| real.rules.iter().filter(|(n, ok)| !ok && real.unsure.contains(n) == unsure).map(|(n, _)| n.clone()).collect::<Vec<_>>();
                match &real.threw {
                    Some(why) => (format!("failed with {why}"), if real.may_fail { vec![] } else { vec![never.into()] }, vec![], None),
                    None => (format!("returned {}", show::value(&value)), not(false), not(true), Some(value)),
                }
            }
            // How long it takes and how much memory it needs are not a part of the contract.
            Err(e @ (RunError::Timeout | RunError::Memory)) => {
                slow.get_or_insert_with(|| format!("for {}({}) {e}, so nothing is known about that input", c.label, args(&shown)));
                continue;
            }
            Err(e @ RunError::Protocol(_)) => return Err(e),
            Err(e) => (format!("failed: {e}"), vec![never.into()], vec![], None),
        };
        // What makes a result small or large: its value, or how long it is.
        let size = match &value {
            Some(Json::Number(n)) => n.as_f64(),
            Some(Json::String(t)) => Some(t.chars().count() as f64),
            Some(Json::Array(xs)) => Some(xs.len() as f64),
            _ => None,
        };
        seen.push((Example { inputs: shown, outcome, broken, unsure }, size));
    }
    let allowed = seen.len();
    // An input that did not finish might be the one that breaks a rule.
    out.looked = allowed > 0 && slow.is_none();
    let same = slow.is_none() && seen.iter().all(|e| e.0.outcome == seen[0].0.outcome);
    let first = seen.first().map(|e| short(&e.0.outcome));
    out.examples = pick(seen);
    out.notes.extend(slow);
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
    Ok(out)
}

/// The first input, the ones with the smallest and the largest result, and the first that breaks each rule or gives a new result.
fn pick(mut seen: Vec<(Example, Option<f64>)>) -> Vec<Example> {
    let sized = |i: &usize| seen[*i].1.filter(|v| !v.is_nan()).map(|v| (*i, v));
    let all = 0..seen.len();
    let small = all.clone().filter_map(|i| sized(&i)).min_by(|a, b| a.1.total_cmp(&b.1)).map(|e| e.0);
    // `max_by` takes the last of equals, and the first one has the simpler input.
    let large = all.clone().rev().filter_map(|i| sized(&i)).max_by(|a, b| a.1.total_cmp(&b.1)).map(|e| e.0);
    let wrong = |i: usize| seen[i].0.broken.iter().map(|r| (false, r)).chain(seen[i].0.unsure.iter().map(|r| (true, r)));
    let (mut chosen, mut broken) = (Vec::<usize>::new(), Vec::<(bool, &String)>::new());
    for i in all.clone().take(1).chain(small).chain(large) {
        if !chosen.iter().any(|&c| seen[c].0.outcome == seen[i].0.outcome) {
            chosen.push(i);
        }
    }
    broken.extend(chosen.iter().flat_map(|&i| wrong(i)));
    for i in all {
        let new_break = wrong(i).any(|r| !broken.contains(&r));
        if new_break || chosen.len() < SHOWN && !chosen.iter().any(|&c| seen[c].0.outcome == seen[i].0.outcome) {
            broken.extend(wrong(i));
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
    j.as_object().into_iter().flatten().map(|(k, v)| format!("{k}: {}", short(&show::value(v)))).collect::<Vec<_>>().join(", ")
}

impl Review {
    pub fn to_json(&self) -> Json {
        json!({
            "contract": self.id, "function": self.function, "file": self.file, "line": self.line,
            "inputs": self.inputs.iter().map(|(n, d)| json!({"name": n, "allowed": d})).collect::<Vec<_>>(),
            "requires": self.requires,
            "rules": self.rules.iter().map(|(n, t)| json!({"name": n, "text": t})).collect::<Vec<_>>(),
            "examples": self.examples.iter().map(|e| json!({"inputs": e.inputs, "outcome": short(&e.outcome), "broken": e.broken, "unsure": e.unsure})).collect::<Vec<_>>(),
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
            out += &format!("    {}({}) {}\n", line(&self.function), line(&args(&e.inputs)), line(&short(&e.outcome)));
            for r in &e.broken {
                out += &format!("      breaks the rule {}\n", line(r));
            }
            for r in &e.unsure {
                out += &format!("      the rule {} gave neither yes nor no for this: it may fail itself\n", line(r));
            }
        }
        for n in &self.notes {
            out += &format!("  look again: {}\n", line(n));
        }
        out
    }
}
