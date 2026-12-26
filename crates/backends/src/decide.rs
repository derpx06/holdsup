//! From a prover's answers and runs of the real program to one verdict per rule.

use engine::check::{NEVER_FAILS, describe};
use engine::inputs::{empty_part, inputs_json, near, samples, shrink};
use engine::report::{Report, Verdict, slug};
use engine::runner::{Program, Real, RunError};
use serde_json::{Value as Json, json};
use std::time::Instant;
use vir::{Contract, Domain, Number, Refusal, Rule};
use vir_interp::{Value, in_domain};

/// What a property of the prover is about.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// The code must not do this: undefined behaviour, a failed assertion, an uncaught exception.
    Fault,
    /// Rule number `i` in `ensures`.
    Rule(usize),
    /// Must fail: it shows that some allowed input gets to rule `i`.
    ReachesRule(usize),
    /// The same for the call of the function.
    ReachesCall,
    /// A loop or a recursion ends within the limit.
    Unwind,
    /// The contract is written wrongly if this fails.
    Order(String),
    /// Fails if an allowed input gets to this place in the code. The real program then has to run with that input too, because
    /// a line that the prover misreads would go unnoticed if no other input gets there.
    Place,
    /// Fails if a run ends without getting to rule `i`, so that the rule says nothing about its input.
    Skips(usize),
    /// Code that the prover doesn't have.
    NoBody(String),
    Ignore,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Status {
    Holds,
    Fails,
    Unknown,
}

#[derive(Debug)]
pub struct Item {
    pub kind: Kind,
    pub status: Status,
    pub text: String,
    pub file: String,
    pub line: u32,
    /// The inputs of a counterexample: name and bits.
    pub trace: Vec<(String, u64)>,
}

pub struct Job<'a> {
    pub c: &'a Contract,
    pub started: Instant,
    /// How many inputs to run before asking the prover.
    pub tries: usize,
    /// The numbers in the code. Inputs next to them are tried as well.
    pub numbers: Vec<Number>,
    pub assumptions: Vec<String>,
    /// Replays may also let one memory allocation fail.
    pub malloc: bool,
    /// Marks a failure of the real program that the prover doesn't look for, so that not seeing it is no mistake.
    pub unseen: &'static str,
    /// Turns what a dead process printed into a sentence, and the place if it names one.
    pub explain: &'a dyn Fn(&str) -> (String, Option<(String, u32)>),
    /// What to tell the user to change when a function can fail.
    pub exclude: &'static str,
}

pub const NOT_SEEN: &str = "running the real code did not show it";

pub fn only_checked_outside() -> Refusal {
    Refusal { function: String::new(), file: String::new(), line: 0, reason: "checked by another program".into() }
}

pub fn rule(name: &str, text: &str) -> Rule {
    Rule { name: name.to_owned(), function: Err(only_checked_outside()), text: text.to_owned() }
}

pub fn blank(c: &Contract) -> Vec<Report> {
    let rules = std::iter::once((NEVER_FAILS, "no error for any allowed input")).chain(c.ensures.iter().map(|r| (r.name.as_str(), r.text.as_str())));
    rules
        .map(|(name, text)| Report {
            id: format!("{}/{}", c.id, slug(name)),
            contract: c.id.clone(),
            function: c.label.clone(),
            rule: name.to_owned(),
            expected: text.to_owned(),
            verdict: Verdict::Error,
            file: c.file.clone(),
            line: c.line,
            input: None,
            readable: None,
            actual: None,
            failure: None,
            replayed: false,
            reason: None,
            assumptions: vec![],
            time_ms: 0,
            tool_bug: None,
        })
        .collect()
}

pub fn all(c: &Contract, v: Verdict, why: &str) -> Vec<Report> {
    let mut rs = blank(c);
    rs.iter_mut().for_each(|r| say(r, v, why));
    rs
}

fn say(r: &mut Report, v: Verdict, why: &str) {
    r.verdict = v;
    r.reason = Some(why.to_owned());
}

/// The assumptions that come from the contract itself.
pub fn given(c: &Contract) -> Vec<String> {
    let ranges: Vec<String> = c.inputs.iter().map(|(n, d)| format!("{n} is {}", describe(d))).collect();
    let ranges = (!ranges.is_empty()).then(|| format!("inputs are in the contract's ranges: {}", ranges.join(", ")));
    ranges.into_iter().chain(c.requires.iter().map(|r| format!("callers ensure {}", r.text))).collect()
}

type Outcome = Result<Real, RunError>;

/// Whether the real program broke rule `i`. Rule 0 is the built-in one.
/// Running late is no proof of anything: the program may only be slow.
fn breaks(o: &Outcome, i: usize, c: &Contract) -> bool {
    match o {
        Ok(r) if !r.allowed => false,
        Ok(r) if r.threw.is_some() => i == 0,
        Ok(r) => i > 0 && r.rules.iter().any(|(n, ok)| *n == c.ensures[i - 1].name && !ok),
        Err(RunError::Died(_)) => i == 0,
        Err(_) => false,
    }
}

impl Job<'_> {
    pub fn check(&self, real: &mut dyn Program, prove: impl FnOnce() -> Result<Vec<Item>, String>) -> Vec<Report> {
        let mut reports = self.decide(real, prove);
        let ms = self.started.elapsed().as_millis() as u64;
        reports.iter_mut().for_each(|r| r.time_ms = ms);
        reports
    }

    fn decide(&self, real: &mut dyn Program, prove: impl FnOnce() -> Result<Vec<Item>, String>) -> Vec<Report> {
        let c = self.c;
        if let Some(name) = c.inputs.iter().find_map(|(n, d)| empty_part(n, d)) {
            return all(c, Verdict::Vacuous, &format!("the range for `{name}` contains no values, so no input is allowed"));
        }
        let mut reports = blank(c);

        // The real program first. It finds most bugs, and shows whether the prover's view of the code can be trusted.
        let mut found: Vec<Option<Vec<Value>>> = vec![None; reports.len()];
        let (mut any_allowed, mut unseen) = (false, false);
        let mut late: Option<Vec<Value>> = None;
        for v in samples(&c.inputs, self.tries, 1).into_iter().chain(near(&c.inputs, &self.numbers, 1)) {
            let o = real.call(&c.label, &inputs_json(&c.inputs, &v));
            match &o {
                Err(RunError::Protocol(m)) => return all(c, Verdict::Error, &format!("could not run the function: {m}")),
                Err(RunError::Timeout | RunError::Memory) => {
                    late = Some(v);
                    break;
                }
                Ok(r) => {
                    if let Some((name, _)) = r.rules.iter().find(|(n, _)| !c.ensures.iter().any(|e| e.name == *n)) {
                        return all(c, Verdict::Error, &format!("the rule `{name}` is not directly in the contract, so it would not be checked. Write it there"));
                    }
                }
                Err(_) => {}
            }
            any_allowed |= !matches!(&o, Ok(r) if !r.allowed);
            for (i, slot) in found.iter_mut().enumerate() {
                if slot.is_none() && breaks(&o, i, c) {
                    unseen |= i == 0 && matches!(&o, Err(RunError::Died(m)) if !self.unseen.is_empty() && m.contains(self.unseen));
                    *slot = Some(v.clone());
                }
            }
        }

        let answer = prove();
        // The way to every place that the prover knows, taken for real.
        let (mut places, mut missed) = (0, 0);
        for x in answer.iter().flatten().filter(|x| x.kind == Kind::Place && x.status != Status::Holds) {
            places += 1;
            let Some(v) = self.values(x).filter(|_| x.status == Status::Fails && late.is_none()) else {
                missed += 1;
                continue;
            };
            let o = real.call(&c.label, &inputs_json(&c.inputs, &v));
            any_allowed |= matches!(&o, Ok(r) if r.allowed);
            for (i, slot) in found.iter_mut().enumerate() {
                if slot.is_none() && breaks(&o, i, c) {
                    unseen |= i == 0 && matches!(&o, Err(RunError::Died(m)) if !self.unseen.is_empty() && m.contains(self.unseen));
                    *slot = Some(v.clone());
                }
            }
            if matches!(o, Err(RunError::Timeout | RunError::Memory)) {
                late = Some(v);
            }
        }

        for (i, r) in reports.iter_mut().enumerate() {
            if let Some(v) = &found[i] {
                self.replay(real, r, i, v.clone());
            }
        }
        let open = |r: &Report| r.verdict != Verdict::Broken;
        let items = match answer {
            Ok(items) => items,
            Err(why) => {
                reports.iter_mut().filter(|r| open(r)).for_each(|r| say(r, Verdict::Unknown, &why));
                return reports;
            }
        };
        let status = |k: &Kind| {
            let of: Vec<Status> = items.iter().filter(|i| i.kind == *k).map(|i| i.status).collect();
            if of.contains(&Status::Fails) {
                Status::Fails
            } else if of.is_empty() || of.contains(&Status::Unknown) {
                Status::Unknown
            } else {
                Status::Holds
            }
        };

        if let Some(what) = items.iter().find_map(|i| match &i.kind {
            Kind::Order(what) if i.status == Status::Fails => Some(what),
            _ => None,
        }) {
            return all(c, Verdict::Error, &format!("this contract is written wrongly: {what}"));
        }
        if let Some((i, name)) = items.iter().find_map(|i| match &i.kind {
            Kind::NoBody(name) if i.status != Status::Holds => Some((i, name)),
            _ => None,
        }) {
            for r in reports.iter_mut().filter(|r| open(r)) {
                (r.file, r.line) = (i.file.clone(), i.line);
                say(r, Verdict::Unknown, &no_code(name));
            }
            return reports;
        }

        let complete = items.iter().filter(|i| i.kind == Kind::Unwind).all(|i| i.status == Status::Holds);
        let reached = status(&Kind::ReachesCall) == Status::Fails;
        if !reached && !any_allowed {
            return if complete && status(&Kind::ReachesCall) == Status::Holds {
                all(c, Verdict::Vacuous, "the input rules contradict each other, so no input is allowed and there is nothing to prove")
            } else {
                all(c, Verdict::Unknown, "could not tell whether any input is allowed")
            };
        }

        // Something fails for real although the prover saw nothing. Then it misreads this code, and none of its proofs count.
        let faults: Vec<&Item> = items.iter().filter(|i| i.kind == Kind::Fault && i.status != Status::Holds).collect();
        let misread = !reached
            || (complete && (0..found.len()).any(|i| found[i].is_some() && if i == 0 { faults.is_empty() && !unseen } else { status(&Kind::Rule(i - 1)) == Status::Holds }));

        // Replaying a broken rule can show a failure that the prover doesn't look for.
        for x in items.iter().filter(|x| x.status == Status::Fails && matches!(x.kind, Kind::Rule(_))) {
            let Some(v) = self.values(x).filter(|_| open(&reports[0]) && !self.unseen.is_empty()) else { continue };
            if matches!(real.call(&c.label, &inputs_json(&c.inputs, &v)), Err(RunError::Died(m)) if m.contains(self.unseen)) {
                unseen = true;
                self.replay(real, &mut reports[0], 0, v);
            }
        }

        // The prover's counterexamples, tried on the real program.
        let mut unconfirmed: Vec<Option<&Item>> = vec![None; reports.len()];
        for (i, r) in reports.iter_mut().enumerate() {
            let mine = |x: &&Item| x.status == Status::Fails && if i == 0 { x.kind == Kind::Fault } else { x.kind == Kind::Rule(i - 1) };
            for x in items.iter().filter(mine).take(8) {
                if !open(r) || self.confirm(real, r, i, x) {
                    unconfirmed[i] = None;
                    break;
                }
                unconfirmed[i] = unconfirmed[i].or(Some(x));
            }
        }
        // A rule that fails only for the prover is a sign that it reads this code differently, in whatever way.
        let doubtful = unconfirmed[1..].iter().any(Option::is_some);

        let bounded = format!("holds as long as no loop or recursion runs more than {} times. Longer runs were not checked", c.unroll);
        for (i, r) in reports.iter_mut().enumerate() {
            if !open(r) {
                continue;
            }
            let own = if i == 0 { if faults.is_empty() { Status::Holds } else { Status::Unknown } } else { status(&Kind::Rule(i - 1)) };
            if i > 0 && (!faults.is_empty() || unseen) {
                say(r, Verdict::Unknown, &self.can_fail());
            } else if let Some(x) = unconfirmed[i] {
                (r.file, r.line) = (x.file.clone(), x.line);
                say(r, Verdict::Unknown, &format!("the prover reports a problem ({}), but {NOT_SEEN}", plain(&x.text)));
                r.tool_bug = Some(json!({"contract": c.id, "property": x.text, "file": x.file, "line": x.line, "input": self.values(x).map(|v| inputs_json(&c.inputs, &v))}));
            } else if misread || doubtful {
                say(r, Verdict::Unknown, "the prover and the real code disagree about this function, so the prover's answers about it can't be trusted");
                r.tool_bug = Some(json!({"contract": c.id, "found": found.iter().flatten().map(|v| inputs_json(&c.inputs, v)).collect::<Vec<_>>()}));
            } else if own != Status::Holds {
                say(r, Verdict::Unknown, "the prover could not decide this");
            } else if let Some(v) = &late {
                // The prover says that the function ends, or that it follows a loop for longer than it can.
                say(r, Verdict::Unknown, &format!("the real function ran out of time or memory for the input {}, so nothing is claimed about it", inputs_json(&c.inputs, v)));
            } else if i > 0 && status(&Kind::ReachesRule(i - 1)) != Status::Fails {
                if complete {
                    say(r, Verdict::Vacuous, "no allowed input ever gets to this rule, so it says nothing");
                } else {
                    say(r, Verdict::Unknown, &format!("every run that gets to this rule follows a loop more than {} times", c.unroll));
                }
            } else {
                r.assumptions = self.assumptions.clone();
                if let Some(x) = items.iter().find(|x| i > 0 && x.kind == Kind::Skips(i - 1) && x.status != Status::Holds) {
                    let example = self.values(x).map_or(String::new(), |v| format!(", for example for the input {}", inputs_json(&c.inputs, &v)));
                    r.assumptions.push(format!("this rule is not needed for the allowed inputs with which the contract ends before it{example}"));
                }
                if missed > 0 {
                    r.assumptions.push(format!("the prover reads the code correctly in {missed} of {places} places where the real function was not run, because no input that gets there was found"));
                }
                if complete {
                    r.verdict = Verdict::Proven;
                } else {
                    say(r, Verdict::Bounded, &bounded);
                }
            }
        }
        reports
    }

    fn can_fail(&self) -> String {
        format!("the function can fail for an allowed input (see `{NEVER_FAILS}`), and then nothing is certain about this rule. Fix that, or exclude those inputs with {}", self.exclude)
    }

    /// The inputs of a counterexample.
    fn values(&self, x: &Item) -> Option<Vec<Value>> {
        let get = |n: &str| x.trace.iter().rev().find(|t| t.0 == n).map(|t| t.1);
        let one = |d: &Domain, b: u64| match d {
            Domain::BvRange { bits, .. } => Value::Bv(vir::mask(b, *bits)),
            Domain::BoolAny => Value::Bool(b != 0),
            _ => Value::F64(f64::from_bits(b)),
        };
        let vs: Option<Vec<Value>> = self.c.inputs.iter().map(|(n, d)| match d {
            Domain::Array { elem, .. } => {
                let size = get(&format!("{n} size"))? as usize;
                let items: Vec<Value> = x.trace.iter().filter(|t| t.0 == format!("{n} item")).take(size).map(|t| one(elem, t.1)).collect();
                (items.len() == size).then_some(Value::Array(items))
            }
            d => get(n).map(|b| one(d, b)),
        }).collect();
        vs.filter(|vs| vs.iter().zip(&self.c.inputs).all(|(v, (_, d))| in_domain(d, v)))
    }

    fn confirm(&self, real: &mut dyn Program, r: &mut Report, i: usize, x: &Item) -> bool {
        let Some(v) = self.values(x) else { return false };
        if breaks(&real.call(&self.c.label, &inputs_json(&self.c.inputs, &v)), i, self.c) {
            self.replay(real, r, i, v);
        } else if self.malloc {
            for k in 1..=8 {
                let mut input = inputs_json(&self.c.inputs, &v);
                input["failing malloc"] = json!(k);
                let o = real.call(&self.c.label, &input);
                if breaks(&o, i, self.c) {
                    self.broken(r, input, o);
                    break;
                }
            }
        }
        r.verdict == Verdict::Broken
    }

    /// Makes a failing input small, and reports what the real program does with it.
    fn replay(&self, real: &mut dyn Program, r: &mut Report, i: usize, v: Vec<Value>) {
        let ds = &self.c.inputs;
        let v = shrink(ds, v, 200, |v| breaks(&real.call(&self.c.label, &inputs_json(ds, v)), i, self.c));
        let input = inputs_json(ds, &v);
        let o = real.call(&self.c.label, &input);
        if breaks(&o, i, self.c) {
            self.broken(r, input, o);
        } else {
            say(r, Verdict::Unknown, "a failure was seen once but did not happen again for the same input, so the function is not deterministic");
        }
    }

    fn broken(&self, r: &mut Report, input: Json, o: Outcome) {
        r.verdict = Verdict::Broken;
        r.replayed = true;
        r.input = Some(input);
        match o {
            Ok(real) => (r.actual, r.failure) = (real.shown.or(real.returned), real.threw),
            Err(RunError::Died(m)) => {
                let (what, place) = (self.explain)(&m);
                r.failure = Some(what);
                if let Some(p) = place {
                    (r.file, r.line) = p;
                }
            }
            Err(e) => r.failure = Some(e.to_string()),
        }
    }
}

pub fn no_code(name: &str) -> String {
    format!("there is no code for `{name}`, so nobody knows what it does. If it is yours, name its file in a `holdsup:` comment in the proof file")
}

/// A property's own words, without the parts that only make sense inside the prover.
fn plain(text: &str) -> String {
    let t = text.strip_prefix("holdsup|ensures|").map_or(text, |t| t.split('|').next().unwrap_or(t));
    t.chars().take(200).collect()
}
