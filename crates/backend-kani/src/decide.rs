//! From Kani's answers and runs of the real code to one verdict per rule.

use crate::Contract;
use crate::kani::{Answer, Check, Kind, NOT_ON_WINDOWS, Places, Status, decode};
use engine::check::{FAILS_AS_ALLOWED, NEVER_FAILS, describe};
use engine::inputs::{empty_part, inputs_json, near, samples, shrink};
use engine::report::{Report, Verdict, slug};
use engine::runner::{Program, Real, RunError, Runner, RunnerCommand};
use serde_json::json;
use std::time::Instant;
use vir::Number;
use vir_interp::Value;

/// How many inputs from Kani run on the real code.
pub const MOST_VALUES: usize = 64;

type Outcome = Result<Real, RunError>;

/// One contract on its way to its verdicts.
pub struct Case<'a> {
    pub c: &'a Contract,
    cmd: &'a RunnerCommand,
    /// One for the built-in rule, then one for each rule in `ensures`.
    reports: Vec<Report>,
    /// An input that broke each rule on the real code.
    found: Vec<Option<Vec<Value>>>,
    any_allowed: bool,
    /// How many allowed inputs ran, and for how many of them the function returned.
    ran: [usize; 2],
    /// An input for which the real code did not finish in time.
    late: Option<Vec<Value>>,
    /// The conditions in the code, and for how many of them the real code has not run.
    places: [usize; 2],
    done: bool,
    started: Instant,
}

/// Whether the real code broke rule `i`. Rule 0 is the built-in one.
/// Running late is no proof of anything: the code may only be slow.
fn breaks(o: &Outcome, i: usize, c: &Contract) -> bool {
    match o {
        Ok(r) if !r.allowed => false,
        Ok(r) if r.threw.is_some() => i == 0,
        Ok(r) => i > 0 && !r.rules.iter().any(|(n, ok)| *n == c.ensures[i - 1].0 && *ok),
        Err(RunError::Died(_)) => i == 0,
        Err(_) => false,
    }
}

fn say(r: &mut Report, v: Verdict, why: &str) {
    r.verdict = v;
    r.reason = Some(why.to_owned());
}

impl<'a> Case<'a> {
    pub fn new(c: &'a Contract, shown: &str, cmd: &'a RunnerCommand) -> Self {
        let builtin = if c.may_panic.is_some() { FAILS_AS_ALLOWED } else { NEVER_FAILS };
        let rules = std::iter::once((builtin, "no error for any allowed input")).chain(c.ensures.iter().map(|(n, t)| (n.as_str(), t.as_str())));
        let id = format!("{shown}#{}", c.name);
        let blank = |(name, text): (&str, &str)| Report {
            id: format!("{id}/{}", slug(name)),
            contract: id.clone(),
            function: c.name.clone(),
            rule: name.to_owned(),
            expected: text.to_owned(),
            verdict: Verdict::Error,
            file: shown.to_owned(),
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
        };
        let reports: Vec<Report> = rules.map(blank).collect();
        Case { c, cmd, found: vec![None; reports.len()], reports, any_allowed: false, ran: [0; 2], late: None, places: [0; 2], done: false, started: Instant::now() }
    }

    fn all(&mut self, v: Verdict, why: &str) {
        self.reports.iter_mut().for_each(|r| say(r, v, why));
        self.done = true;
    }

    /// Runs one input on the real code, and remembers what it breaks.
    fn try_out(&mut self, real: &mut Runner, v: Vec<Value>) -> Outcome {
        let o = real.call(&self.c.id, &inputs_json(&self.c.inputs, &v));
        // Without an answer in time, nobody knows if the input was allowed.
        self.any_allowed |= match &o {
            Ok(r) => r.allowed,
            Err(e) => matches!(e, RunError::Died(_)),
        };
        if let Ok(r) = &o {
            self.ran[0] += usize::from(r.allowed);
            self.ran[1] += usize::from(r.allowed && r.returned.is_some());
        }
        for i in 0..self.found.len() {
            if self.found[i].is_none() && breaks(&o, i, self.c) {
                self.found[i] = Some(v.clone());
            }
        }
        o
    }

    /// The real code first. It finds most bugs, and shows whether Kani's view of the code can be trusted.
    pub fn sample(&mut self, tries: usize, numbers: &[Number]) {
        self.started = Instant::now();
        if let Some(name) = self.c.inputs.iter().find_map(|(n, d)| empty_part(n, d)) {
            return self.all(Verdict::Vacuous, &format!("the range for `{name}` contains no values, so no input is allowed"));
        }
        let mut real = Runner::new(self.cmd.clone());
        for v in samples(&self.c.inputs, tries, 1).into_iter().chain(near(&self.c.inputs, numbers, 1)) {
            match self.try_out(&mut real, v.clone()) {
                Err(RunError::Protocol(m)) => return self.stop(&m),
                Err(RunError::Timeout | RunError::Memory) => {
                    self.late = Some(v);
                    break;
                }
                _ => {}
            }
        }
    }

    /// Whether Kani still has something to say.
    pub fn is_open(&self) -> bool {
        !self.done && self.found.iter().any(Option::is_none)
    }

    /// Whether Kani saw a problem that the real code has not shown yet, or no input was allowed so far.
    pub fn needs_values(&self, checks: &[Check]) -> bool {
        let unseen = |k: &Check| match &k.kind {
            Kind::Fault => self.found[0].is_none(),
            Kind::Rule(n) => self.c.ensures.iter().position(|e| e.0 == *n).is_some_and(|i| self.found[i + 1].is_none()),
            _ => false,
        };
        let reached = checks.iter().any(|k| k.kind == Kind::ReachesCall && k.status == Status::Holds);
        checks.iter().any(|k| k.status == Status::Fails && unseen(k)) || (reached && !self.any_allowed)
    }

    /// Tries the inputs that Kani picked on the real code.
    pub fn try_values(&mut self, all: &[Vec<Vec<u8>>]) {
        let mut real = Runner::new(self.cmd.clone());
        for v in all.iter().filter_map(|v| decode(self.c, v)).take(MOST_VALUES) {
            match self.try_out(&mut real, v.clone()) {
                Err(RunError::Protocol(m)) => return self.stop(&m),
                Err(RunError::Timeout | RunError::Memory) => {
                    self.late = Some(v);
                    break;
                }
                _ => {}
            }
        }
    }

    /// Whether one of the rules could be `PROVEN` or `BOUNDED` with this answer.
    pub fn could_hold(&self, checks: &[Check]) -> bool {
        let bad = |k: &Check| match k.kind {
            Kind::Fault | Kind::Unsupported => matches!(k.status, Status::Fails | Status::Unknown),
            _ => false,
        };
        self.is_open() && self.late.is_none() && !checks.iter().any(bad)
    }

    /// Runs the real code with an input for each condition in it, see `Kani::places`.
    pub fn take_every_way(&mut self, places: Places) {
        match places {
            Ok((values, all, missed)) => {
                self.places = [all, missed];
                self.try_values(&values);
            }
            Err(why) => self.all(Verdict::Unknown, &why),
        }
    }

    /// The contract can't be run.
    fn stop(&mut self, why: &str) {
        match why.strip_prefix("not the same: ") {
            Some(why) => self.all(Verdict::Unknown, why),
            None => self.all(Verdict::Error, &format!("could not run this contract: {why}")),
        }
    }

    /// `rounds` is how often loops were followed.
    pub fn finish(mut self, answer: &Answer, assumptions: &[String], rounds: u64) -> Vec<Report> {
        if !self.done {
            self.decide(answer, assumptions, rounds);
        }
        let ms = self.started.elapsed().as_millis() as u64;
        self.reports.iter_mut().for_each(|r| r.time_ms = ms);
        self.reports
    }

    fn decide(&mut self, answer: &Answer, assumptions: &[String], rounds: u64) {
        let c = self.c;
        for i in 0..self.found.len() {
            if let Some(v) = self.found[i].clone() {
                self.replay(i, v);
            }
        }
        // `replay` only leaves an open verdict behind if the same input did not fail again.
        if self.reports.iter().zip(&self.found).any(|(r, f)| f.is_some() && r.verdict != Verdict::Broken) {
            let why = "the function does not always do the same with the same input. It remembers something between calls, or is not deterministic";
            return self.reports.iter_mut().filter(|r| r.verdict != Verdict::Broken).for_each(|r| say(r, Verdict::Unknown, why));
        }
        let open = |r: &Report| r.verdict == Verdict::Error;
        let rest = |reports: &mut Vec<Report>, why: &str| reports.iter_mut().filter(|r| open(r)).for_each(|r| say(r, Verdict::Unknown, why));
        let checks = match answer {
            Ok(checks) => checks,
            Err(why) if why == NOT_ON_WINDOWS => return self.tested(why),
            Err(why) => return rest(&mut self.reports, why),
        };
        let complete = checks.iter().all(|k| k.kind != Kind::Unwind || k.status == Status::Holds);
        // The worst of all checks of one kind. After a loop that is too long, `Unsure` means that shorter runs are fine.
        let worst = |k: &Kind| {
            let of = |s: Status| checks.iter().find(|x| x.kind == *k && x.status == s);
            of(Status::Fails).or(of(Status::Unknown)).or(of(Status::Unsure).filter(|_| complete))
        };
        let holds = |k: &Kind| checks.iter().any(|x| x.kind == *k) && worst(k).is_none();
        let reached = |k: &Kind| checks.iter().any(|x| x.kind == *k && x.status == Status::Holds);

        if let Some(k) = worst(&Kind::Unsupported) {
            for r in self.reports.iter_mut().filter(|r| open(r)) {
                if k.line > 0 {
                    (r.file, r.line) = (k.file.clone(), k.line);
                }
                say(r, Verdict::Unknown, &unsupported(&k.text));
            }
            return;
        }
        if !reached(&Kind::ReachesCall) {
            let never = complete && worst(&Kind::ReachesCall).is_some_and(|k| k.status == Status::Fails);
            if never && !self.any_allowed {
                return self.all(Verdict::Vacuous, "the input rules contradict each other, so no input is allowed and there is nothing to prove");
            } else if !never {
                return rest(&mut self.reports, "could not tell whether any input is allowed");
            }
        }

        let rule = |i: usize| Kind::Rule(c.ensures[i - 1].0.clone());
        let fault = worst(&Kind::Fault);
        // Something fails for real although Kani saw nothing. Then it misreads this code, and none of its proofs count.
        let missed = |i: usize| self.found[i].is_some() && if i == 0 { fault.is_none() } else { holds(&rule(i)) };
        let misread = !reached(&Kind::ReachesCall) || (complete && (0..self.found.len()).any(missed));
        let rule_broken = self.found[1..].iter().any(Option::is_some);
        let failing = json!(self.found.iter().flatten().map(|v| inputs_json(&c.inputs, v)).collect::<Vec<_>>());

        for (i, r) in self.reports.iter_mut().enumerate().filter(|(_, r)| open(r)) {
            let own = if i == 0 { fault } else { worst(&rule(i)) };
            if misread {
                say(r, Verdict::Unknown, "the real code failed where Kani saw no problem, so its answers about this function can't be trusted");
                r.tool_bug = Some(json!({"contract": c.id, "found": failing}));
            } else if i == 0 && fault.is_some() && rule_broken {
                say(r, Verdict::Unknown, "Kani sees a failure, but maybe only inside of a rule that is broken. Fix that rule first");
            } else if let Some(k) = own.filter(|k| k.status == Status::Fails) {
                (r.file, r.line) = if k.line > 0 { (k.file.clone(), k.line) } else { (r.file.clone(), r.line) };
                // A wrong access to memory often does no harm that can be seen.
                let hint = if i == 0 { ". If this is about `unsafe` code, it can still be a real mistake" } else { "" };
                say(r, Verdict::Unknown, &format!("Kani reports a problem ({}), but running the real code did not show it{hint}", plain(&k.text)));
                r.tool_bug = Some(json!({"contract": c.id, "check": k.text, "file": k.file, "line": k.line}));
            } else if i > 0 && (fault.is_some() || self.found[0].is_some()) {
                say(r, Verdict::Unknown, &format!("the function can fail for an allowed input (see `{NEVER_FAILS}`), and then nothing is certain about this rule. Fix that, or exclude those inputs with `requires` or `may_panic`"));
            } else if own.is_some() || (i > 0 && !holds(&rule(i))) {
                say(r, Verdict::Unknown, "Kani could not decide this");
            } else if let Some(v) = &self.late {
                say(r, Verdict::Unknown, &format!("the real function ran out of time or memory for the input {}, so nothing is claimed about it", inputs_json(&c.inputs, v)));
            } else if !self.any_allowed {
                say(r, Verdict::Unknown, "no allowed input was found to run on the real code, so nothing shows that Kani understands it. Simpler `requires` rules can help");
            } else if i > 0 && !reached(&Kind::ReachesRule(c.ensures[i - 1].0.clone())) {
                if complete {
                    say(r, Verdict::Vacuous, "the function never returns for an allowed input, so this rule says nothing");
                } else {
                    say(r, Verdict::Unknown, &format!("every run that gets to this rule follows a loop more than {rounds} times"));
                }
            } else {
                r.assumptions = given(c).into_iter().chain(assumptions.iter().cloned()).collect();
                if checks.iter().any(|k| matches!(k.kind, Kind::Floats { .. })) {
                    r.assumptions.push("nothing depends on the bits of a NaN, such as its sign. Rust leaves them open, and Kani only looks at one possibility".into());
                }
                if checks.iter().any(|k| k.kind == Kind::Prints) {
                    r.assumptions.push("printing works. `println!` and the like panic if it doesn't, for example when the output goes to a program that has ended".into());
                }
                let [all, missed] = self.places;
                if missed > 0 {
                    r.assumptions.push(format!("Kani reads the code correctly in {missed} of {all} places where the real function was not run, because no input that gets there was found in time"));
                }
                if complete {
                    r.verdict = Verdict::Proven;
                } else {
                    say(r, Verdict::Bounded, &format!("holds as long as no loop or recursion runs more than {rounds} times. Longer runs were not checked"));
                }
            }
        }
    }

    /// The verdicts where nothing can prove anything, but the real code ran.
    fn tested(&mut self, why: &str) {
        for (i, r) in self.reports.iter_mut().enumerate().filter(|(_, r)| r.verdict == Verdict::Error) {
            match (&self.late, self.ran[usize::from(i > 0)]) {
                (Some(v), _) => say(r, Verdict::Unknown, &format!("the real function ran out of time or memory for the input {}", inputs_json(&self.c.inputs, v))),
                (None, 0) => say(r, Verdict::Unknown, &format!("none of the inputs that were tried put this rule to the test. {why}")),
                (None, n) => say(r, Verdict::Tested, &format!("{n} inputs tried, none failed. This is not a proof. {why}")),
            }
        }
    }

    /// Makes a failing input small, and reports what the real code does with it in a new process. If it doesn't fail there, the
    /// report stays open.
    fn replay(&mut self, i: usize, v: Vec<Value>) {
        let (c, ds) = (self.c, &self.c.inputs);
        let mut real = Runner::new(self.cmd.clone());
        let small = shrink(ds, v.clone(), 200, |v| breaks(&real.call(&c.id, &inputs_json(ds, v)), i, c));
        let r = &mut self.reports[i];
        // In a new process nothing is left over from earlier calls.
        for v in [small, v] {
            let input = inputs_json(ds, &v);
            let o = Runner::new(self.cmd.clone()).call(&c.id, &input);
            if !breaks(&o, i, c) {
                continue;
            }
            (r.verdict, r.replayed, r.input) = (Verdict::Broken, true, Some(input));
            match o {
                Ok(o) => {
                    // `a panic: text (src/price.rs:4)`
                    let place = o.threw.as_ref().and_then(|t| t.strip_suffix(')')?.rsplit_once('(')?.1.rsplit_once(':'));
                    if let Some((file, line)) = place.and_then(|(f, l)| Some((f, l.parse().ok()?))).filter(|(f, _)| !f.starts_with('/')) {
                        (r.file, r.line) = (file.to_owned(), line);
                    }
                    (r.actual, r.failure) = (o.shown.or(o.returned), o.threw);
                }
                Err(RunError::Died(m)) if m.contains("has overflowed its stack") => r.failure = Some("a stack overflow".into()),
                Err(RunError::Died(m)) if m.trim().is_empty() => r.failure = Some("the end of the whole program".into()),
                Err(e) => r.failure = Some(e.to_string()),
            }
            return;
        }
    }
}

fn has_list(inputs: &[(String, vir::Domain)]) -> bool {
    use vir::Domain::*;
    fn any(d: &vir::Domain) -> bool {
        match d {
            Array { min, max, elem, .. } => min != max || any(elem),
            Option(d, _) => any(d),
            Record(fs) => fs.iter().any(|f| any(&f.1)),
            _ => false,
        }
    }
    inputs.iter().any(|(_, d)| any(d))
}

/// The assumptions that come from the contract itself.
fn given(c: &Contract) -> Vec<String> {
    let ranges: Vec<String> = c.inputs.iter().map(|(n, d)| format!("{n} is {}", describe(d))).collect();
    let ranges = (!ranges.is_empty()).then(|| format!("inputs are in the contract's ranges: {}", ranges.join(", ")));
    let requires = c.requires.iter().map(|r| format!("callers ensure {}", r.1));
    let panics = c.may_panic.as_ref().map(|p| format!("where `{p}`, the function may panic or return anything. Those inputs were not checked"));
    let lists = has_list(&c.inputs).then(|| "every `Vec` among the inputs has a capacity that is equal to its length".into());
    ranges.into_iter().chain(requires).chain(panics).chain(lists).collect()
}

/// Kani's own words, without the parts that only make sense to its authors.
fn plain(text: &str) -> String {
    let t = text.strip_prefix("holdsup|rule|").unwrap_or(text);
    t.split(". Please").next().unwrap_or(t).chars().take(200).collect()
}

fn unsupported(text: &str) -> String {
    if let Some(name) = text.strip_prefix("Function `").and_then(|t| t.split_once("` with missing definition")) {
        return format!("this uses `{}`, which is not written in Rust or has no code that Kani can read, so nobody knows what it does", name.0);
    }
    let what = text.split(" is not currently supported by Kani").next().unwrap_or(text);
    // Where Linux, macOS and Windows have them from. Linux has other things from `syscall`, too.
    if let Some(name) = ["syscall", "getrandom", "getentropy", "CCRandomGenerateBytes", "ProcessPrng"].iter().find(|n| what.ends_with(&format!("`{n}`"))) {
        return format!("Kani can't follow what comes from the system through `{name}`, such as the random numbers that each `HashMap` starts with");
    }
    format!("Kani can't follow this: {}", plain(what))
}

pub fn failed(c: &Contract, shown: &str, cmd: &RunnerCommand, v: Verdict, why: &str) -> Vec<Report> {
    let mut case = Case::new(c, shown, cmd);
    case.all(v, why);
    case.reports
}


#[cfg(test)]
mod tests {
    use super::*;
    use vir::Domain;

    #[test]
    fn says_that_numbers_are_random() {
        for name in ["syscall", "CCRandomGenerateBytes"] {
            assert!(unsupported(&format!("call to foreign \"C\" function `{name}` is not currently supported by Kani. Please")).contains("random numbers"));
        }
        assert!(unsupported("call to foreign \"C\" function `getppid` is not currently supported by Kani").ends_with("function `getppid`"));
    }

    /// What every contract for Rust gets on Windows.
    #[test]
    fn without_kani_the_real_code_still_runs() {
        let c = Contract {
            id: "c".into(),
            name: "f".into(),
            proof: String::new(),
            file: "a".into(),
            line: 1,
            inputs: vec![("x".into(), Domain::IntRange(Some(0.into()), Some(9.into())))],
            requires: vec![],
            ensures: vec![("good".into(), "good".into()), ("small".into(), "small".into())],
            may_panic: None,
            unwind: 1,
            timeout: 1,
        };
        let code = "import json, sys\nfor l in sys.stdin:\n x = json.loads(l)['inputs']['x']\n print(json.dumps({'allowed': True, 'returned': x, 'rules': {'good': True, 'small': x < 7}}), flush=True)";
        let args = ["-I", "-c", code].map(str::to_owned).to_vec();
        let cmd = RunnerCommand { program: sys::python(), args, cwd: ".".into(), env: vec![], timeout: std::time::Duration::from_secs(9), setup: None, limit_memory: false, apart: false };
        let mut case = Case::new(&c, "a", &cmd);
        case.sample(20, &[]);
        let r = case.finish(&Err(NOT_ON_WINDOWS.into()), &[], 1);
        assert_eq!(r.iter().map(|r| r.verdict).collect::<Vec<_>>(), [Verdict::Tested, Verdict::Tested, Verdict::Broken]);
        assert_eq!(r[2].input, Some(json!({"x": 7})));
        assert!(r[1].reason.as_ref().unwrap().contains("not a proof") && r[1].reason.as_ref().unwrap().contains("WSL"));
    }
}
