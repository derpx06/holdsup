//! From a contract to one verdict per rule.

use crate::inputs::{EDGES, count, empty_part, nth, from_json, inputs_json, near, samples, shrink, to_json};
use crate::report::{Report, Verdict, slug};
use crate::runner::{Program, Real, RunError};
use crate::sym::{Gap, Sym, V, concrete};
use crate::texts;
use serde_json::{Value as Json, json};
use smt::solve::{Answer, Solver};
use smt::{Model, T};
use std::time::{Duration, Instant};
use vir::{Contract, Domain, Module, Refusal, Type, Units, literals};
use vir_interp::{Outcome, Turn, Turns, Value, run_noting};

pub struct Options {
    pub solver: Solver,
    /// Overrides every contract's own time limit.
    pub timeout: Option<Duration>,
    /// Inputs to run on the interpreter before asking the solver.
    pub samples: usize,
    /// How many of those also go to the real program, to check that the model agrees with it.
    pub agreement: usize,
    /// Try every input on the interpreter when there are no more than this many.
    pub exhaustive: u64,
    /// Try functions that can't be read on this many inputs. They may do anything, so this is for the user to ask for.
    pub try_unread: usize,
}

/// The rule that every contract has without asking.
pub const NEVER_FAILS: &str = "never fails";
pub const FAILS_AS_ALLOWED: &str = "fails only when allowed";

const NEVER_RETURNS: &str = "the function never returns for an allowed input, so this rule says nothing";
const NOTHING_ALLOWED: &str = "the input rules contradict each other, so no input is allowed and there is nothing to prove";

/// Loops this long are run in full when a concrete input needs it.
const CONCRETE_LOOP: usize = 1_000_000;

pub fn check_module(m: &Module, o: &Options, runner: &mut dyn Program, only: &dyn Fn(&Contract) -> bool) -> Vec<Report> {
    m.contracts.iter().filter(|c| only(c)).flat_map(|c| check_contract(m, c, o, runner)).collect()
}

struct Job<'a> {
    m: &'a Module,
    c: &'a Contract,
    f: usize,
    requires: Vec<usize>,
    ensures: Vec<usize>,
    may_fail: Option<usize>,
    result: &'a Type,
}

/// What the interpreter says about one input.
#[derive(Debug)]
enum Judged {
    NotAllowed,
    /// The model can't follow this input.
    Limit,
    Fails { allowed: bool, msg: String, file: String, line: u32 },
    Returns { value: Value, rules: Vec<bool> },
}

impl Judged {
    /// Whether rule `i` is violated. Rule 0 is the built-in one.
    fn breaks(&self, i: usize) -> bool {
        match self {
            Judged::Fails { allowed, .. } => i == 0 && !allowed,
            Judged::Returns { rules, .. } => i > 0 && !rules[i - 1],
            _ => false,
        }
    }
}

impl Job<'_> {
    fn judge(&self, inputs: &[Value]) -> Judged {
        self.judge_noting(inputs, &mut Turns::default())
    }

    /// The same, and notes which way the function and its rules went at each branch.
    fn judge_noting(&self, inputs: &[Value], turns: &mut Turns) -> Judged {
        let mut go = |f: usize, args: Vec<Value>| run_noting(self.m, f, args, CONCRETE_LOOP, turns);
        let holds = |out: Outcome| match out {
            Outcome::Return(Value::Bool(b)) => Some(b),
            Outcome::Limit => None,
            _ => Some(false),
        };
        for &r in &self.requires {
            match holds(go(r, inputs.to_vec())) {
                Some(true) => {}
                Some(false) => return Judged::NotAllowed,
                None => return Judged::Limit,
            }
        }
        match go(self.f, inputs.to_vec()) {
            Outcome::Limit => Judged::Limit,
            Outcome::Fail { msg, file, line, .. } => {
                let allowed = match self.may_fail.map(|r| holds(go(r, inputs.to_vec()))) {
                    None => false,
                    Some(Some(b)) => b,
                    Some(None) => return Judged::Limit,
                };
                Judged::Fails { allowed, msg, file, line }
            }
            Outcome::Return(value) => {
                let mut rules = Vec::new();
                for &r in &self.ensures {
                    let args = std::iter::once(value.clone()).chain(inputs.iter().cloned()).collect();
                    match holds(go(r, args)) {
                        Some(b) => rules.push(b),
                        None => return Judged::Limit,
                    }
                }
                Judged::Returns { value, rules }
            }
        }
    }

    /// Runs the real program, and says how it differs from the model if it does.
    fn compare(&self, runner: &mut dyn Program, inputs: &[Value], j: &Judged) -> Result<Real, Differs> {
        let input = inputs_json(&self.c.inputs, inputs);
        let real = runner.call(&self.c.id, &input).map_err(|e| match e {
            RunError::Protocol(m) => Differs::Tool(m),
            e => Differs::Model(e.to_string(), json!({"input": input, "real": e.to_string(), "model": format!("{j:?}")})),
        })?;
        // As text, because `null` and `undefined` in JavaScript look the same there. The rules below still tell them apart.
        let text = |v: &Value| to_json(v, self.result);
        let same = match j {
            Judged::Limit => true,
            Judged::NotAllowed => !real.allowed,
            Judged::Fails { allowed, .. } => real.allowed && real.threw.is_some() && real.may_fail == *allowed,
            Judged::Returns { value, rules } => {
                real.allowed
                    && real.returned.as_ref().and_then(|r| from_json(r, self.result)).is_some_and(|r| text(&r) == text(value))
                    && self.c.ensures.iter().zip(rules).all(|(r, ok)| real.rules.iter().any(|(n, b)| *n == r.name && b == ok))
            }
        };
        if same {
            return Ok(real);
        }
        let model = match j {
            Judged::Returns { value, rules } => json!({"returned": to_json(value, self.result), "rules": rules}),
            other => json!(format!("{other:?}")),
        };
        let real = json!({"allowed": real.allowed, "returned": real.returned, "threw": real.threw, "may_fail": real.may_fail, "rules": real.rules.iter().map(|(n, b)| json!([n, b])).collect::<Vec<_>>()});
        Err(Differs::Model("the real function behaved differently from holdsup's model of it".into(), json!({"contract": self.c.id, "input": input, "model": model, "real": real})))
    }
}

enum Differs {
    /// The program under test can't be talked to.
    Tool(String),
    Model(String, Json),
}

fn blank(c: &Contract, rule: &str, expected: &str) -> Report {
    Report {
        id: format!("{}/{}", c.id, slug(rule)),
        contract: c.id.clone(),
        function: c.label.clone(),
        rule: rule.to_owned(),
        expected: expected.to_owned(),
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
    }
}

pub fn check_contract(m: &Module, c: &Contract, o: &Options, runner: &mut dyn Program) -> Vec<Report> {
    let start = Instant::now();
    let builtin = if c.may_fail.is_some() { FAILS_AS_ALLOWED } else { NEVER_FAILS };
    let promise = c.may_fail.as_ref().map_or("no error for any allowed input".to_owned(), |r| format!("an error only if {}", r.text));
    let mut reports = vec![blank(c, builtin, &promise)];
    reports.extend(c.ensures.iter().map(|r| blank(c, &r.name, &r.text)));
    if let Ok(f) = c.function {
        for r in &mut reports {
            (r.file, r.line) = (m.functions[f].file.clone(), m.functions[f].line);
        }
    }

    let refuse = |r: &mut Report, why: &Refusal| {
        r.verdict = Verdict::Unknown;
        (r.file, r.line) = (why.file.clone(), why.line);
        r.reason = Some(why.reason.clone());
    };
    if let Some(why) = blocked(c) {
        reports.iter_mut().for_each(|r| refuse(r, why));
        try_open(c, o, runner, &mut reports);
        return reports;
    }
    if let Some(name) = c.inputs.iter().find_map(|(n, d)| empty_part(n, d)) {
        for r in &mut reports {
            r.verdict = Verdict::Vacuous;
            r.reason = Some(format!("the range for `{name}` contains no values, so no input is allowed"));
        }
        return reports;
    }

    let f = *c.function.as_ref().expect("checked above");
    let idx = |r: &vir::Rule| *r.function.as_ref().expect("checked above");
    let known: Vec<usize> = (0..c.ensures.len()).filter(|&i| c.ensures[i].function.is_ok()).collect();
    for (i, r) in c.ensures.iter().enumerate() {
        if let Err(why) = &r.function {
            refuse(&mut reports[i + 1], why);
        }
    }
    let narrowed = Contract { ensures: known.iter().map(|&i| c.ensures[i].clone()).collect(), ..c.clone() };
    let job = Job {
        m,
        c: &narrowed,
        f,
        requires: c.requires.iter().map(idx).collect(),
        ensures: narrowed.ensures.iter().map(idx).collect(),
        may_fail: c.may_fail.as_ref().map(idx),
        result: &m.functions[f].result,
    };
    let mut open: Vec<Report> = std::iter::once(reports[0].clone()).chain(known.iter().map(|&i| reports[i + 1].clone())).collect();
    decide(&job, o, runner, &mut open);
    search(&job, o, runner, &mut open);
    let ms = start.elapsed().as_millis() as u64;
    for (r, to) in open.into_iter().zip(std::iter::once(0).chain(known.iter().map(|&i| i + 1))) {
        reports[to] = Report { time_ms: ms, ..r };
    }
    try_open(c, o, runner, &mut reports);
    // The function can be read, so it does nothing but compute, and is safe to run. Only some of its rules can't be read.
    if o.try_unread == 0 && known.len() < c.ensures.len() && reports[0].tool_bug.is_none() && reports[0].verdict != Verdict::Vacuous {
        let unread = Contract { ensures: c.ensures.iter().filter(|r| r.function.is_err()).cloned().collect(), ..c.clone() };
        let tried = test_contract(&unread, runner, 300, 1);
        // By place, because two rules can still have the same id here.
        let places = (0..c.ensures.len()).filter(|&i| c.ensures[i].function.is_err());
        for (i, t) in places.zip(tried.into_iter().skip(1)).filter(|(_, t)| t.verdict == Verdict::Broken) {
            reports[i + 1] = t;
        }
    }
    reports
}

/// Why nothing may be run without `--try`: a function, precondition or failure rule that holdsup can't read might do anything, and
/// leaves nothing to stand on. A refused guarantee only loses itself.
pub fn blocked(c: &Contract) -> Option<&Refusal> {
    c.function.as_ref().err().or_else(|| c.requires.iter().chain(&c.may_fail).find_map(|r| r.function.as_ref().err()))
}

/// With `--try`, runs the function on many inputs for each rule that is still undecided.
fn try_open(c: &Contract, o: &Options, runner: &mut dyn Program, reports: &mut [Report]) {
    let open = |r: &Report| r.verdict == Verdict::Unknown && r.tool_bug.is_none();
    if o.try_unread == 0 || !reports.iter().any(open) {
        return;
    }
    for (r, tried) in reports.iter_mut().zip(test_contract(c, runner, o.try_unread, 1)).filter(|(r, _)| open(r)) {
        let why = r.reason.take().unwrap_or_default();
        let how = tried.reason.clone().unwrap_or_default();
        match tried.verdict {
            Verdict::Broken => *r = tried,
            Verdict::Tested => {
                r.verdict = Verdict::Tested;
                r.reason = Some(format!("{how}. It is not proven because: {why}"));
            }
            _ => r.reason = Some(format!("{why}. Running it did not help either: {how}")),
        }
    }
}

/// Looks for a failing input by plain running, where reasoning did not settle a rule. The model is quick, so this tries many.
fn search(job: &Job, o: &Options, runner: &mut dyn Program, reports: &mut [Report]) {
    let open = |r: &Report| matches!(r.verdict, Verdict::Unknown | Verdict::Bounded) && r.tool_bug.is_none();
    let time = o.timeout.unwrap_or(Duration::from_millis(job.c.timeout_ms)).min(Duration::from_secs(10)) / 5;
    let deadline = Instant::now() + time;
    let mut seed = 2;
    while reports.iter().any(open) && Instant::now() < deadline {
        for v in samples(&job.c.inputs, 200, seed) {
            let j = job.judge(&v);
            for (i, r) in reports.iter_mut().enumerate() {
                if open(r) && j.breaks(i) {
                    broken(job, runner, r, i, v.clone());
                }
            }
            // One slow input can take as long as a thousand others.
            if Instant::now() >= deadline {
                break;
            }
        }
        seed += 1;
    }
}

fn decide(job: &Job, o: &Options, runner: &mut dyn Program, reports: &mut [Report]) {
    let c = job.c;
    let all = |reports: &mut [Report], v: Verdict, why: &str| {
        for r in reports.iter_mut() {
            r.verdict = v;
            r.reason = Some(why.to_owned());
        }
    };

    // Concrete runs first: they find most bugs at once, and show whether the model can be trusted here.
    let mut found: Vec<Option<Vec<Value>>> = vec![None; reports.len()];
    let (mut any_allowed, mut any_returned, mut compared) = (false, false, 0);
    let roots: Vec<usize> = std::iter::once(job.f).chain(job.requires.iter().chain(&job.ensures).copied()).chain(job.may_fail).collect();
    let numbers = literals(job.m, &roots);
    // Every way that the function can take has to be taken for real at least once.
    let mut seen = Turns::default();
    let timeout = o.timeout.unwrap_or(Duration::from_millis(c.timeout_ms));
    let enough = Instant::now() + timeout;
    for (k, v) in samples(&c.inputs, o.samples, 1).into_iter().chain(near(&c.inputs, &numbers, 1)).enumerate() {
        let mut turns = Turns::default();
        let j = job.judge_noting(&v, &mut turns);
        let allowed = matches!(j, Judged::Fails { .. } | Judged::Returns { .. });
        any_allowed |= allowed;
        any_returned |= matches!(j, Judged::Returns { .. });
        for (i, slot) in found.iter_mut().enumerate() {
            if slot.is_none() && j.breaks(i) {
                *slot = Some(v.clone());
            }
        }
        if allowed && (k < EDGES || compared < o.agreement || k >= o.samples || !turns.is_subset(&seen)) {
            compared += usize::from(k >= EDGES);
            seen.extend(turns);
            if let Err(d) = job.compare(runner, &v, &j) {
                return disagree(reports, d);
            }
        }
        // The solver finds the rest.
        if Instant::now() >= enough {
            break;
        }
    }

    // With few inputs, trying them all is a proof, and often quicker than reasoning about them.
    if let Some(total) = c.inputs.iter().try_fold(1u64, |n, d| n.checked_mul(count(&d.1)?)).filter(|n| *n <= o.exhaustive) {
        let deadline = Instant::now() + timeout;
        let mut extra = Vec::new();
        let finished = (0..total).all(|i| {
            let mut i = i;
            let v: Vec<Value> = c.inputs.iter().map(|(_, d)| nth(d, &mut i)).collect();
            let mut turns = Turns::default();
            let j = job.judge_noting(&v, &mut turns);
            any_allowed |= !matches!(j, Judged::NotAllowed);
            any_returned |= matches!(j, Judged::Returns { .. });
            if (compared + extra.len() < o.agreement || !turns.is_subset(&seen)) && !matches!(j, Judged::NotAllowed) {
                extra.push(v.clone());
                seen.extend(turns);
            }
            for (i, slot) in found.iter_mut().enumerate() {
                if slot.is_none() && j.breaks(i) {
                    *slot = Some(v.clone());
                }
            }
            !matches!(j, Judged::Limit) && Instant::now() < deadline
        });
        if finished {
            if !any_allowed {
                return all(reports, Verdict::Vacuous, NOTHING_ALLOWED);
            }
            for v in extra {
                if let Err(d) = job.compare(runner, &v, &job.judge(&v)) {
                    return disagree(reports, d);
                }
            }
            for (i, r) in reports.iter_mut().enumerate() {
                match found[i].take() {
                    Some(v) => broken(job, runner, r, i, v),
                    None if i > 0 && !any_returned => (r.verdict, r.reason) = (Verdict::Vacuous, Some(NEVER_RETURNS.into())),
                    None => (r.verdict, r.assumptions) = (Verdict::Proven, assumptions(c)),
                }
            }
            return;
        }
    }

    let mut s = Sym::new(job.m, c.unroll);
    let inputs: Vec<V> = c.inputs.iter().map(|(n, d)| s.input(n, d)).collect();
    let q = match queries(&mut s, job, &inputs) {
        Some(q) => q,
        None => {
            for (i, r) in reports.iter_mut().enumerate() {
                match found[i].take() {
                    Some(v) => broken(job, runner, r, i, v),
                    None => {
                        r.verdict = Verdict::Unknown;
                        r.reason = Some("the function is too large to analyse in full. Try a smaller array limit or `unroll`".into());
                    }
                }
            }
            return;
        }
    };
    let mut ways: Vec<(Turn, T)> = std::mem::take(&mut s.turns).into_iter().map(|(w, when)| (w, s.pool.or(&when))).collect();
    let longest = std::mem::take(&mut s.longest);
    // The order of a hash map is different each time.
    ways.sort_by_key(|w| w.1);
    let pool = &s.pool;
    let to_inputs = |model: &Model| -> Vec<Value> { c.inputs.iter().map(|(n, d)| concrete(n, d, model)).collect() };
    let fits = |v: &[Value]| c.inputs.iter().zip(v).all(|((_, d), v)| vir_interp::in_domain(d, v));
    let ask_for = |t: T, timeout: Duration, ok: &mut dyn FnMut(&[Value]) -> bool| o.solver.check(pool, t, timeout, &mut |m| {
        let v = to_inputs(m);
        fits(&v) && ok(&v)
    });
    let ask = |t: T, ok: &mut dyn FnMut(&[Value]) -> bool| ask_for(t, timeout, ok);

    // Is anything allowed at all? If no sample was, the real program hasn't run yet either. It must, before anything can be
    // proven: only then does it show that it loads, and that it does what the model says.
    if compared == 0 {
        match ask(q.allowed, &mut |v| !matches!(job.judge(v), Judged::NotAllowed)) {
            Answer::Sat(m) => {
                let v = to_inputs(&m);
                if let Err(d) = job.compare(runner, &v, &job.judge(&v)) {
                    return disagree(reports, d);
                }
            }
            Answer::Unsat(_) => {
                // An input rule can loop, too, and says nothing about inputs for which that is more than the model follows.
                let lost: Vec<T> = std::iter::once(q.limits[0]).chain(q.gaps[0].iter().map(|g| g.when)).collect();
                if !lost.into_iter().all(|t| matches!(ask(t, &mut |_| true), Answer::Unsat(_))) {
                    return all(reports, Verdict::Unknown, &format!("no allowed input was found, but for some, the input rules do more than holdsup can follow, such as loops of more than {} rounds. `unroll` can raise that", c.unroll));
                }
                return all(reports, Verdict::Vacuous, NOTHING_ALLOWED);
            }
            Answer::Unknown(why) => {
                return all(reports, Verdict::Unknown, &format!("could not tell whether any input is allowed ({why})"));
            }
        }
    }

    // One question per rule, all at once.
    let answers: Vec<Option<Answer>> = std::thread::scope(|scope| {
        let handles: Vec<_> = q
            .violations
            .iter()
            .enumerate()
            .map(|(i, &t)| {
                let (skip, ask) = (found[i].is_some(), &ask);
                std::thread::Builder::new().stack_size(crate::STACK).spawn_scoped(scope, move || (!skip).then(|| ask(t, &mut |v| job.judge(v).breaks(i)))).expect("the system can start a thread")
            })
            .collect();
        handles.into_iter().map(|h| h.join().expect("no panic")).collect()
    });
    // Whether any input reaches past what was unrolled. Rules can loop too, so each has its own answer.
    let limit_cache = std::cell::RefCell::new(Vec::<(T, Option<bool>)>::new());
    // `None` if the solver can't tell.
    let happens = |t: T| -> Option<bool> {
        if let Some((_, b)) = limit_cache.borrow().iter().find(|x| x.0 == t) {
            return *b;
        }
        let b = match ask(t, &mut |_| true) {
            Answer::Unsat(_) => Some(false),
            Answer::Sat(_) => Some(true),
            Answer::Unknown(_) => None,
        };
        limit_cache.borrow_mut().push((t, b));
        b
    };

    let longer = |or: &str| longest.iter().map(|(text, n)| format!("{or} {} that the code builds gets longer than {n}", if *text { "text" } else { "list" })).collect::<String>();
    let assumptions = assumptions(c);
    for (i, (r, answer)) in reports.iter_mut().zip(answers).enumerate() {
        r.assumptions = assumptions.clone();
        match answer {
            None => broken(job, runner, r, i, found[i].take().expect("skipped because it was found")),
            Some(Answer::Sat(m)) => broken(job, runner, r, i, to_inputs(&m)),
            Some(Answer::Unknown(why)) => {
                r.verdict = Verdict::Unknown;
                r.reason = Some(format!("the solver could not decide this ({why})"));
            }
            Some(Answer::Unsat(_)) => {
                if let Some((g, sure)) = q.gaps[i].iter().map(|g| (g, happens(g.when))).find(|x| x.1 != Some(false)) {
                    r.verdict = Verdict::Unknown;
                    (r.file, r.line) = (g.file.clone(), g.line);
                    r.reason = Some(if sure.is_some() { g.why.clone() } else { format!("the solver could not rule this out in time: {}", g.why) });
                } else if happens(q.limits[i]) == Some(false) {
                    r.verdict = Verdict::Proven;
                } else if happens(q.covered[i]) == Some(false) {
                    // Then the rule holds for all inputs within the limit because there are none.
                    r.verdict = Verdict::Unknown;
                    r.reason = Some(format!("nothing was checked: for every allowed input, a loop runs more than {} times{}. `unroll` can raise the number of rounds", c.unroll, longer(", or a")));
                } else {
                    r.verdict = Verdict::Bounded;
                    r.reason = Some(format!("holds as long as no loop runs more than {} times{}. Anything beyond that was not checked", c.unroll, longer(" and no")));
                }
            }
        }
    }
    let proven = |r: &Report| matches!(r.verdict, Verdict::Proven | Verdict::Bounded);
    if !any_returned && reports[1..].iter().any(proven) {
        match ask(q.returned, &mut |v| matches!(job.judge(v), Judged::Returns { .. })) {
            Answer::Sat(m) => {
                let v = to_inputs(&m);
                if let Err(d) = job.compare(runner, &v, &job.judge(&v)) {
                    return disagree(reports, d);
                }
            }
            answer => {
                for r in reports[1..].iter_mut().filter(|r| proven(r)) {
                    (r.verdict, r.reason) = match answer {
                        Answer::Unsat(_) if r.verdict == Verdict::Proven => (Verdict::Vacuous, Some(NEVER_RETURNS.into())),
                        _ => (Verdict::Unknown, Some("no allowed input was found for which the function returns within the limits that holdsup can follow, so this rule may say nothing".into())),
                    };
                }
            }
        }
    }
    if !reports.iter().any(proven) {
        return;
    }

    // A mistake in the translation of a line that no input so far has reached would go unnoticed. So the solver finds inputs
    // that get there, and the real function has to agree on them too. The same for both sides of a choice inside of an
    // expression, such as `max(0, x)`, and for everything that can fail.
    let until = Instant::now() + timeout.min(Duration::from_secs(20));
    let mut missed = 0;
    for (way, when) in ways {
        if seen.contains(&way) {
            continue;
        }
        let mut turns = Turns::default();
        let gets_there = &mut |v: &[Value]| {
            turns.clear();
            matches!(job.judge_noting(v, &mut turns), Judged::Fails { .. } | Judged::Returns { .. }) && turns.contains(&way)
        };
        let left = until.saturating_duration_since(Instant::now()).min(Duration::from_secs(2));
        match if left.is_zero() { Answer::Unknown(String::new()) } else { ask_for(when, left, gets_there) } {
            Answer::Sat(m) => {
                let v = to_inputs(&m);
                if let Err(d) = job.compare(runner, &v, &job.judge(&v)) {
                    return disagree(reports, d);
                }
                seen.extend(turns);
            }
            Answer::Unsat(_) => {}
            Answer::Unknown(_) => missed += 1,
        }
    }
    if missed > 0 {
        let note = format!("holdsup reads the code correctly in {missed} place{} where the real function was not run, because no input that gets there was found", if missed == 1 { "" } else { "s" });
        reports.iter_mut().filter(|r| proven(r)).for_each(|r| r.assumptions.push(note.clone()));
    }
}

fn disagree(reports: &mut [Report], d: Differs) {
    for r in reports {
        match &d {
            Differs::Tool(m) => {
                r.verdict = Verdict::Error;
                r.reason = Some(format!("could not run the function: {m}"));
            }
            Differs::Model(m, bug) => {
                r.verdict = Verdict::Unknown;
                r.reason = Some(m.clone());
                r.tool_bug = Some(bug.clone());
            }
        }
    }
}

/// Makes a failing input small, then confirms it on the real function. Only then is it `BROKEN`.
fn broken(job: &Job, runner: &mut dyn Program, r: &mut Report, rule: usize, found: Vec<Value>) {
    let until = Instant::now() + Duration::from_secs(5);
    let v = shrink(&job.c.inputs, found, 3000, |v| Instant::now() < until && job.judge(v).breaks(rule));
    let j = job.judge(&v);
    let real = match job.compare(runner, &v, &j) {
        Ok(real) => real,
        Err(d) => return disagree(std::slice::from_mut(r), d),
    };
    r.verdict = Verdict::Broken;
    r.reason = None;
    r.replayed = true;
    let input = inputs_json(&job.c.inputs, &v);
    r.readable = Some(texts::inputs(&job.c.inputs, &input));
    r.input = Some(input);
    r.actual = real.shown.or(real.returned);
    if let Judged::Fails { file, line, msg, .. } = j {
        (r.file, r.line) = (file, line);
        r.failure = Some(real.threw.filter(|t| !t.is_empty()).unwrap_or(msg));
    }
    r.assumptions.clear();
}

struct Queries {
    allowed: T,
    /// The function returns for an allowed input.
    returned: T,
    /// Per rule: an allowed input breaks it.
    violations: Vec<T>,
    /// Per rule: an allowed input outruns the model on the way to it.
    limits: Vec<T>,
    /// The same for what the model can't follow at all.
    gaps: Vec<Vec<Gap>>,
    /// The inputs for which nothing was given up, for each rule.
    covered: Vec<T>,
}

fn queries(s: &mut Sym, job: &Job, inputs: &[V]) -> Option<Queries> {
    // A rule that fails counts as false, so its own failures are dropped once its path is known.
    // Where the model gives up inside the rule, the rule is neither true nor false.
    let rule = |s: &mut Sym, f: usize, args: Vec<V>| -> T {
        let start = s.path;
        let kept = s.failures.len();
        let V::S(b) = s.call(f, args) else { unreachable!("rules return a boolean") };
        s.failures.truncate(kept);
        let ok = s.pool.and(&[s.path, b]);
        s.path = start;
        ok
    };
    for &r in &job.requires {
        s.path = rule(s, r, inputs.to_vec());
    }
    let allowed = s.path;
    s.closely = true;
    let result = s.call(job.f, inputs.to_vec());
    s.closely = false;
    let returned = s.path;
    let failed: Vec<T> = s.failures.iter().map(|f| f.when).collect();
    let mut bad = s.pool.or(&failed);
    // What the model gave up on since the last time, as conditions and as reasons.
    let lost = |s: &mut Sym, limits: &mut Vec<T>, gaps: &mut Vec<Gap>| -> T {
        let own: Vec<T> = s.limits.iter().copied().chain(s.gaps.iter().map(|g| g.when)).collect();
        limits.append(&mut s.limits);
        gaps.append(&mut s.gaps);
        let lost = s.pool.or(&own);
        s.pool.not(lost)
    };
    let (mut shared, mut shared_gaps) = (vec![], vec![]);
    lost(s, &mut shared, &mut shared_gaps);
    if let Some(r) = job.may_fail {
        s.path = allowed;
        let ok = rule(s, r, inputs.to_vec());
        let not_ok = s.pool.not(ok);
        let known = lost(s, &mut shared, &mut shared_gaps);
        bad = s.pool.and(&[bad, not_ok, known]);
    }
    let all_shared = s.pool.or(&shared);
    let within = s.pool.not(all_shared);
    let within = s.pool.and(&[allowed, within]);
    let (mut violations, mut limits, mut gaps, mut covered) = (vec![bad], vec![all_shared], vec![shared_gaps.clone()], vec![within]);
    for &r in &job.ensures {
        s.path = returned;
        let ok = rule(s, r, std::iter::once(result.clone()).chain(inputs.iter().cloned()).collect());
        let not_ok = s.pool.not(ok);
        let (mut own, mut own_gaps) = (shared.clone(), shared_gaps.clone());
        let known = lost(s, &mut own, &mut own_gaps);
        violations.push(s.pool.and(&[returned, not_ok, known]));
        limits.push(s.pool.or(&own));
        gaps.push(own_gaps);
        covered.push(s.pool.and(&[returned, known, within]));
    }
    (!s.too_big).then_some(Queries { allowed, returned, violations, limits, gaps, covered })
}

fn assumptions(c: &Contract) -> Vec<String> {
    let ranges: Vec<String> = c.inputs.iter().map(|(n, d)| format!("{n} is {}", describe(d))).collect();
    let mut out = Vec::new();
    if !ranges.is_empty() {
        out.push(format!("inputs are in the contract's ranges: {}", ranges.join(", ")));
    }
    out.extend(c.requires.iter().map(|r| format!("callers ensure {}", r.text)));
    out.extend(c.trusted.iter().cloned());
    out
}

/// One of several values as code would have it. Frontends call the number 5 `the number 5`, and a text that looks like such a name comes in quotes.
pub fn shown(name: &str) -> String {
    let plain = ["the number ", "the boolean "].iter().find_map(|w| name.strip_prefix(w));
    plain.or(name.starts_with('"').then_some(name)).map_or_else(|| crate::texts::quoted(vir::Units::CodePoints, &name.chars().map(u32::from).collect::<Vec<_>>()).expect("every character has a number"), str::to_owned)
}

/// A range in plain words.
pub fn describe(d: &Domain) -> String {
    let fields = |fs: &[(String, Domain)]| fs.iter().map(|(n, d)| format!("{n}: {}", describe(d))).collect::<Vec<_>>().join(", ");
    match d {
        Domain::F64Whole(lo, hi) => format!("a whole number from {lo} to {hi}{}", if *lo <= 0.into() && *hi >= 0.into() { " (never -0)" } else { "" }),
        Domain::F64Range(lo, hi) => format!("a number from {lo} to {hi}"),
        Domain::F64Any => "any number, including NaN and infinities".into(),
        Domain::IntRange(lo, hi) => match (lo, hi) {
            (Some(lo), Some(hi)) => format!("an integer from {lo} to {hi}"),
            (Some(lo), None) => format!("an integer of at least {lo}"),
            (None, Some(hi)) => format!("an integer of at most {hi}"),
            (None, None) => "any integer".into(),
        },
        Domain::BvRange { lo, hi, .. } => format!("an integer from {lo} to {hi}"),
        Domain::BoolAny => "true or false".into(),
        Domain::Unit => "nothing".into(),
        Domain::Array { elem, min, max, text: Some(units) } => {
            // Up to the second number, a unit is a character of its own.
            let (all, single, unit, any) = match units {
                Units::CodePoints => (0x10_FFFF, 0x10_FFFF, "character", ", also halves of characters"),
                Units::Utf16 => (0xFFFF, 0xD7FF, "UTF-16 unit", ", also halves of characters (one above U+FFFF counts as 2)"),
                Units::Utf8 => (0xFF, 0x7F, "byte", ", also broken characters (one above U+007F counts as 2 to 4)"),
            };
            let up_to = |most: i32| matches!(&**elem, Domain::IntRange(_, Some(hi)) if *hi <= most.into());
            let unit = if up_to(single) { "character" } else { unit };
            let size = if min == max { format!("{min} {unit}{}", if *min == 1 { "" } else { "s" }) } else { format!("{min} to {max} {unit}s") };
            match &**elem {
                Domain::IntRange(Some(lo), Some(hi)) if *lo <= 0.into() && *hi >= all.into() => format!("a text of {size} of any kind{any}"),
                Domain::IntRange(Some(lo), Some(hi)) if *units == Units::Utf8 && !up_to(single) => format!("a text of {size}, each from 0x{lo:02X} to 0x{hi:02X}{any}"),
                Domain::IntRange(Some(lo), Some(hi)) => format!("a text of {size}, each from U+{lo:04X} to U+{hi:04X}{}", if up_to(single) { "" } else { any }),
                other => format!("a text of {size}, each {}", describe(other)),
            }
        }
        Domain::Array { elem, min, max, .. } if min == max => format!("a list of {min} {}, each {}", if *min == 1 { "item" } else { "items" }, describe(elem)),
        Domain::Array { elem, min, max, .. } => format!("a list of {min} to {max} items, each {}", describe(elem)),
        Domain::Record(fs) if fs.iter().enumerate().all(|(i, f)| f.0 == i.to_string()) => format!("a tuple ({})", fs.iter().map(|f| describe(&f.1)).collect::<Vec<_>>().join(", ")),
        Domain::Record(fs) => format!("a record {{{}}}", fields(fs)),
        Domain::Option(d, word) => format!("{} or {}", word.unwrap_or("absent"), describe(d)),
        Domain::Union(vs) if vs.iter().all(|v| v.1 == Domain::Unit) => format!("one of {}", vs.iter().map(|v| shown(&v.0)).collect::<Vec<_>>().join(", ")),
        Domain::Union(vs) => format!("one of {{{}}}", fields(vs)),
    }
}

/// One call on the model, reported as if it were the real program.
pub fn simulate(m: &Module, id: &str, inputs: &Json) -> Option<Real> {
    let c = m.contracts.iter().find(|c| c.id == id)?;
    // A refused rule is not part of what is checked, so it has no answer here either.
    let known = Contract { ensures: c.ensures.iter().filter(|r| r.function.is_ok()).cloned().collect(), ..c.clone() };
    let job = job(m, &known)?;
    let v = c.inputs.iter().map(|(n, d)| from_json(&inputs[n], &d.ty())).collect::<Option<Vec<Value>>>()?;
    let real = |allowed| Real { allowed, returned: None, threw: None, may_fail: false, rules: vec![], unsure: vec![], shown: None };
    Some(match job.judge(&v) {
        Judged::Limit => return None,
        Judged::NotAllowed => real(false),
        Judged::Fails { allowed, msg, .. } => Real { threw: Some(msg), may_fail: allowed, ..real(true) },
        Judged::Returns { value, rules } => Real { returned: Some(to_json(&value, job.result)), rules: known.ensures.iter().map(|r| r.name.clone()).zip(rules).collect(), ..real(true) },
    })
}

/// Whether plain runs of the model already show that a rule is broken. `Some(false)` proves nothing, and `None` means that
/// the function seems to run forever.
pub fn breaks_on_samples(m: &Module, c: &Contract, n: usize) -> Option<bool> {
    let job = job(m, c)?;
    if c.inputs.iter().any(|(n, d)| empty_part(n, d).is_some()) {
        return Some(false);
    }
    let mut endless = 0;
    for v in samples(&c.inputs, n, 1) {
        let j = job.judge(&v);
        if (0..=c.ensures.len()).any(|i| j.breaks(i)) {
            return Some(true);
        }
        endless += usize::from(matches!(j, Judged::Limit));
        // Each of these takes long, and the next one won't be better.
        if endless == 3 {
            return None;
        }
    }
    Some(false)
}

/// `None` if the function or one of its rules was refused.
fn job<'a>(m: &'a Module, c: &'a Contract) -> Option<Job<'a>> {
    let rules = |rs: &[vir::Rule]| rs.iter().map(|r| r.function.clone().ok()).collect::<Option<Vec<usize>>>();
    let f = c.function.clone().ok()?;
    let may_fail = c.may_fail.as_ref().map(|r| r.function.clone().ok()).map_or(Some(None), |r| r.map(Some))?;
    Some(Job { m, c, f, requires: rules(&c.requires)?, ensures: rules(&c.ensures)?, may_fail, result: &m.functions[f].result })
}

/// How well the model of one function matches the real one.
pub struct Agreement {
    pub id: String,
    /// Inputs where both gave an answer.
    pub compared: usize,
    pub differences: Vec<Json>,
}

/// Runs `n` inputs on the model and on the real program. `None` if the function or one of its rules was refused.
pub fn compare(m: &Module, c: &Contract, runner: &mut dyn Program, n: usize, seed: u64) -> Option<Agreement> {
    let job = job(m, c)?;
    let mut out = Agreement { id: c.id.clone(), compared: 0, differences: vec![] };
    if c.inputs.iter().any(|(n, d)| empty_part(n, d).is_some()) {
        return Some(out);
    }
    for v in samples(&c.inputs, n, seed) {
        let j = job.judge(&v);
        if matches!(j, Judged::Limit) {
            continue;
        }
        out.compared += 1;
        match job.compare(runner, &v, &j) {
            Ok(_) => {}
            Err(Differs::Model(_, bug)) => out.differences.push(bug),
            Err(Differs::Tool(e)) => {
                out.differences.push(json!({"contract": c.id, "error": e}));
                break;
            }
        }
    }
    Some(out)
}

/// Runs a program that holdsup can't read, on many inputs. The best verdict is `TESTED`.
pub fn test_program(contracts: &[Contract], runner: &mut dyn Program, tries: usize, seed: u64) -> Vec<Report> {
    contracts.iter().flat_map(|c| test_contract(c, runner, tries, seed)).collect()
}

fn test_contract(c: &Contract, runner: &mut dyn Program, tries: usize, seed: u64) -> Vec<Report> {
    let start = Instant::now();
    let builtin = if c.may_fail.is_some() { FAILS_AS_ALLOWED } else { NEVER_FAILS };
    let promise = c.may_fail.as_ref().map_or("no error for any allowed input".to_owned(), |r| format!("an error only if {}", r.text));
    let mut reports = vec![blank(c, builtin, &promise)];
    reports.extend(c.ensures.iter().map(|r| blank(c, &r.name, &r.text)));
    if let Some(name) = c.inputs.iter().find_map(|(n, d)| empty_part(n, d)) {
        for r in &mut reports {
            r.verdict = Verdict::Vacuous;
            r.reason = Some(format!("the range for `{name}` contains no values, so no input is allowed"));
        }
        return reports;
    }
    let breaks = |real: &Result<Real, RunError>, i: usize| match real {
        Ok(r) if !r.allowed => false,
        Ok(r) if r.threw.is_some() => i == 0 && !r.may_fail,
        Ok(r) => i > 0 && !r.unsure.contains(&c.ensures[i - 1].name) && !r.rules.iter().any(|(n, ok)| *n == c.ensures[i - 1].name && *ok),
        // How long it takes and how much memory it needs are not a part of the contract.
        Err(RunError::Timeout | RunError::Memory) => false,
        Err(_) => i == 0,
    };
    let (mut allowed, mut returned, mut costly, mut slow) = (0, 0, 0, None);
    let mut unsure: Vec<String> = Vec::new();
    let mut found: Vec<Option<Vec<Value>>> = vec![None; reports.len()];
    let mut first = None;
    // A small range gives the same input many times, and it was still only one that was tried.
    let mut tried = std::collections::HashSet::new();
    for v in samples(&c.inputs, tries, seed) {
        let began = Instant::now();
        let real = runner.call(&c.id, &inputs_json(&c.inputs, &v));
        if let Err(e @ RunError::Protocol(_)) = &real {
            for r in &mut reports {
                r.verdict = Verdict::Error;
                r.reason = Some(e.to_string());
            }
            return reports;
        }
        let new = tried.insert(inputs_json(&c.inputs, &v).to_string());
        allowed += usize::from(new && !matches!(&real, Ok(r) if !r.allowed));
        returned += usize::from(new && matches!(&real, Ok(r) if r.returned.is_some()));
        if let Err(e) = &real {
            // An endless recursion can take seconds to fail, too.
            costly += usize::from(matches!(e, RunError::Timeout) || began.elapsed() > Duration::from_secs(1));
            let input = || inputs_json(&c.inputs, &v);
            match e {
                RunError::Timeout => _ = slow.get_or_insert_with(|| format!("the function did not finish in time for {}. It may run forever, or only take long", input())),
                RunError::Memory => _ = slow.get_or_insert_with(|| format!("the function could not finish for {}: {e}", input())),
                _ => {}
            }
        }
        if let Ok(r) = &real {
            unsure.extend(r.unsure.iter().cloned());
            unsure.sort();
            unsure.dedup();
        }
        for (i, slot) in found.iter_mut().enumerate() {
            if slot.is_none() && breaks(&real, i) {
                *slot = Some(v.clone());
                if i == 0 {
                    first = match &real {
                        Ok(r) => r.threw.clone(),
                        Err(e) => Some(e.to_string()),
                    };
                }
            }
        }
        // Each of these takes as long as thousands of other calls.
        if found.iter().all(Option::is_some) || costly == 3 {
            break;
        }
    }
    for (i, r) in reports.iter_mut().enumerate() {
        if let Some(v) = found[i].take() {
            let until = Instant::now() + Duration::from_secs(20);
            let v = if slow.is_some() { v } else { shrink(&c.inputs, v, 400, |v| Instant::now() < until && breaks(&runner.call(&c.id, &inputs_json(&c.inputs, v)), i)) };
            let input = inputs_json(&c.inputs, &v);
            // Earlier calls must not have a part in it.
            runner.restart();
            let real = runner.call(&c.id, &input);
            if !breaks(&real, i) {
                r.verdict = Verdict::Unknown;
                let what = first.take().filter(|_| i == 0).map(|m| format!(" ({m})")).unwrap_or_default();
                r.reason = Some(format!("a failure{what} was seen once but did not happen again for the same input, so the function is not deterministic"));
                continue;
            }
            r.verdict = Verdict::Broken;
            r.replayed = true;
            r.readable = Some(texts::inputs(&c.inputs, &input));
            r.input = Some(input);
            match real {
                Ok(real) => (r.actual, r.failure) = (real.shown.or(real.returned), real.threw),
                Err(e) => r.failure = Some(e.to_string()),
            }
        } else if i > 0 && unsure.contains(&c.ensures[i - 1].name) {
            r.verdict = Verdict::Unknown;
            r.reason = Some("for some inputs this rule gave neither true nor false, or it asks whether two values are one and the same object, which holdsup can't tell".into());
        } else if allowed == 0 {
            r.verdict = Verdict::Unknown;
            r.reason = Some(format!("none of the {tries} inputs tried was allowed by the contract"));
        } else if i > 0 && returned == 0 {
            r.verdict = Verdict::Unknown;
            r.reason = Some(format!("the function never returned a result for the {allowed} inputs tried, so this rule was never put to the test"));
        } else if let Some(why) = &slow {
            r.verdict = Verdict::Unknown;
            r.reason = Some(why.clone());
        } else {
            r.verdict = Verdict::Tested;
            r.reason = Some(format!("{} inputs tried, none failed. This is not a proof", if i == 0 { allowed } else { returned }));
        }
    }
    let ms = start.elapsed().as_millis() as u64;
    reports.iter_mut().for_each(|r| r.time_ms = ms);
    reports
}
