//! Java: the proof class is compiled once, so JBMC and the JVM get the same class files of the user's code.

use crate::classes::{Code, Method, Name, number, read};
use crate::decide::{Item, Job, Kind, Status, all, given, rule};
use crate::tool::{Output, on_path, prove, prover};
use crate::{Problem, Settings, decide, relative};
use engine::inputs::numbers_in;
use engine::runner::{Program, Real, RunError, Runner, RunnerCommand};
use engine::{Report, Verdict};
use serde_json::{Value as Json, json};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use vir::{Contract, Domain, Number};

const COMPILE: Duration = Duration::from_secs(120);
const UTF8: (&str, &str) = ("LC_ALL", "C.UTF-8");
const PRINT_UTF8: &str = "-Dstdout.encoding=UTF-8";

pub fn check_file(file: &Path, s: &Settings, work: &Path) -> Result<Vec<Report>, Problem> {
    let fail = |m: String| Problem::at(file, s, m);
    let (java, javac, javap) = (jdk("java").map_err(fail)?, jdk("javac").map_err(fail)?, jdk("javap").map_err(fail)?);
    // Not to run a contract again for a known input.
    let (jbmc, models) = if s.visit.is_some() {
        Default::default()
    } else {
        let jbmc = prover("jbmc", s.home).map_err(fail)?;
        let models = models(&jbmc).map_err(fail)?;
        (jbmc, models)
    };
    let start = |program: &Path, args: Vec<String>| -> Result<Output, String> {
        // With any other language, Java can't read or print every name.
        let o = sys::output(sys::clean(program, &["HOME", "JAVA_HOME", "HOLDSUP_CLASSPATH"]).args(args).current_dir(s.root).env(UTF8.0, UTF8.1), 0, Some(COMPILE));
        let o = o.map_err(|e| format!("can't start `{}`: {e}", program.display()))?.ok_or_else(|| format!("`{}` did not finish", program.display()))?;
        let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
        Ok(Output { code: o.status.code(), out: text(&o.stdout), err: text(&o.stderr) })
    };

    let dir = s.home.join("frontends/java");
    let (lib, out) = (text(&work.join("lib")), work.join("out"));
    let mut args = ["-J-Xmx512m", "--release", "17", "-nowarn", "-d", &lib].map(str::to_owned).to_vec();
    for d in ["src/holdsup", "tool/holdsup"] {
        let files = std::fs::read_dir(dir.join(d)).map_err(|e| fail(format!("can't read holdsup's own files in `{}`: {e}", dir.display())))?;
        args.extend(files.flatten().map(|f| text(&f.path())));
    }
    let o = start(&javac, args).map_err(fail)?;
    if o.code != Some(0) {
        return Err(fail(format!("holdsup needs JDK 17 or newer, and this one can't build its library: {}", o.err.lines().next().unwrap_or(""))));
    }
    let o = start(&java, vec!["-Xmx512m".into(), "-XX:+UseSerialGC".into(), PRINT_UTF8.into(), "-cp".into(), lib.clone(), "holdsup.Prepare".into(), text(file), text(&out), lib.clone(), text(&dir.join("prover"))]).map_err(fail)?;
    let j = answer(&o.out, &o.err).map_err(fail)?;
    if let Some(e) = j["error"].as_str() {
        return Err(Problem { line: j["line"].as_u64().unwrap_or(1), ..fail(e.to_owned()) });
    }

    let classes = out.join("classes");
    let user = text(&classes);
    let contracts = j["contracts"].as_array().cloned().unwrap_or_default();
    let names: BTreeSet<&str> = contracts.iter().filter_map(|c| c["class"].as_str()).collect();
    let runner = |more: &[&str], path: &str| {
        let mut args = [&["-ea", "-Xmx512m", "-XX:+UseSerialGC", "-XX:TieredStopAtLevel=1", PRINT_UTF8], more, &["-cp", &lib, "holdsup.Runner", path]].concat().into_iter().map(str::to_owned).collect::<Vec<_>>();
        args.extend(names.iter().map(|n| (*n).to_owned()));
        let env = vec![(UTF8.0.to_owned(), UTF8.1.to_owned())];
        Runner::new(RunnerCommand { limit_memory: true, apart: false, program: java.clone(), args, cwd: s.root.to_owned(), env, timeout: Duration::from_secs(5), setup: None })
    };
    // The copies of the classes with a mark at every place, for JBMC and for the JVM. They have no tables for the JVM's own check of class files.
    let [marked, run] = ["places", "run"].map(|d| [text(&out.join(d)), text(&out.join("harness"))].join(sys::PATH_SEPARATOR));
    let mut real = Recorder { runner: runner(&[], &user), calls: vec![] };
    let mut copy = runner(&["-XX:+UnlockDiagnosticVMOptions", "-XX:-BytecodeVerificationRemote"], &run);

    let part = |p: &Json, k: usize| p[k].as_str().unwrap_or("").to_owned();
    let show = |path: &str, names: Vec<String>| start(&javap, [vec!["-J-Xmx512m".into(), format!("-J{PRINT_UTF8}"), "-p".into(), "-s".into(), "-c".into(), "-l".into(), "-cp".into(), path.to_owned()], names].concat()).map(|o| o.out);
    let added = j["added"].as_array().into_iter().flatten().map(|a| ((part(a, 0), part(a, 1), part(a, 2)), part(a, 3))).collect();
    let code = Code::read(&class_files(&classes, ""), added, &|names| show(&text(&out.join("steps")), names)).map_err(fail)?;
    let harness = contracts.first().and_then(|c| c["harness"].as_str()).unwrap_or("");
    let harness = read(&show(&text(&out.join("harness")), vec![harness.to_owned()]).map_err(fail)?);
    // Every place that JBMC can be asked about, by its method.
    let mut places: BTreeMap<Name, Vec<usize>> = BTreeMap::new();
    for (i, p) in j["places"].as_array().into_iter().flatten().enumerate() {
        places.entry((part(p, 0), part(p, 1), part(p, 2))).or_default().push(i);
    }
    let mut reports = Vec::new();
    for x in &contracts {
        let started = Instant::now();
        let get = |k: &str| x[k].as_str().unwrap_or("").to_owned();
        let rules = |k: &str| -> Vec<(String, String)> {
            x[k].as_array().into_iter().flatten().map(|r| (r["name"].as_str().unwrap_or("").to_owned(), r["text"].as_str().unwrap_or("").to_owned())).collect()
        };
        let (label, class) = (get("label"), get("class").replace('.', "/"));
        let mut c = Contract {
            id: format!("{}#{label}", relative(file, s.root)),
            function_name: label.clone(),
            label: label.clone(),
            function: Err(decide::only_checked_outside()),
            file: relative(file, s.root),
            line: x["line"].as_u64().unwrap_or(1) as u32,
            inputs: vec![],
            requires: rules("requires").iter().map(|(n, t)| rule(n, t)).collect(),
            ensures: rules("ensures").iter().map(|(n, t)| rule(n, t)).collect(),
            may_fail: None,
            unroll: x["unroll"].as_u64().unwrap_or(16) as usize,
            timeout_ms: 0,
            trusted: vec![],
        };
        for p in x["inputs"].as_array().into_iter().flatten() {
            let name = p[0].as_str().unwrap_or("").to_owned();
            let d = vir::parse_domain(&p[1]).map_err(|e| fail(format!("the range for `{name}` of `{label}`: {e}")))?;
            c.inputs.push((name, d));
        }

        if let Some(visit) = s.visit {
            visit(&c, &label, &mut real);
            continue;
        }
        let facts = match code.facts(&class, &label, &get("descriptor")) {
            Ok(f) => f,
            Err(r) => {
                let mut refused = all(&c, Verdict::Unknown, &r.why);
                if let Some((name, line)) = r.place {
                    let found = j["sources"].as_array().into_iter().flatten().filter_map(Json::as_str).map(|d| Path::new(d).join(&name)).find(|p| p.is_file());
                    let shown = found.map_or(name, |p| relative(&p, s.root));
                    refused.iter_mut().for_each(|r| (r.file, r.line) = (shown.clone(), line));
                }
                reports.extend(refused);
                continue;
            }
        };
        let made = harness.iter().flat_map(|(_, h)| &h.methods).find(|m| m.name == get("entry")).map(inputs_made);
        if made != Some(c.inputs.iter().flat_map(|(_, d)| inputs_wanted(d)).collect()) {
            reports.extend(all(&c, Verdict::Unknown, "the prover was given other ranges than the contract has. This is a mistake in holdsup"));
            continue;
        }
        let mut assumptions = given(&c);
        let arrays = c.inputs.iter().filter(|(_, d)| matches!(d, Domain::Array { .. })).count();
        if arrays > 0 {
            assumptions.push(format!("array inputs are not null{}", if arrays > 1 { ", and no two of them are the same array" } else { "" }));
        }
        if facts.statics {
            assumptions.push("static fields, and the objects and arrays in them, start with the values from the source, so no other code changed them".into());
        }
        if facts.floats {
            assumptions.push("the extra bits of a NaN are not modelled".into());
        }
        for from in j["compiled"].as_array().into_iter().flatten().filter_map(Json::as_str) {
            assumptions.push(format!("the program uses the compiled classes that are in `{}` now", relative(Path::new(from), s.root)));
        }
        if j["guessed"] == true {
            assumptions.push("your build compiles the sources without changing the code, and has no other class with one of these names. `Contracts.check` looks at what the build made".into());
        }
        assumptions.push(format!("the program runs on Java {}, as it does here", j["java"]));
        assumptions.push("there is enough memory and stack, `assert` is switched on, and no other thread changes the values".into());
        assumptions.push("JBMC is correct".into());

        let harness_name = get("harness");
        let limit = s.timeout.unwrap_or(Duration::from_secs(x["seconds"].as_u64().unwrap_or(60)));
        let path = [text(&out.join("harness")), text(&out.join("steps")), text(&models)].join(sys::PATH_SEPARATOR);
        let entry = format!("{harness_name}.{}", get("entry"));
        let unwind = (c.unroll + 1).to_string();
        let args = ["-cp", &path, &harness_name, "--function", &entry, "--unwind", &unwind, "--unwinding-assertions", "--no-self-loops-to-assumptions", "--throw-runtime-exceptions", "--json-ui", "--trace"];
        let args = args.map(str::to_owned).to_vec();
        let marked = [marked.clone(), text(&models)].join(sys::PATH_SEPARATOR);
        let search = format!("{harness_name}.{}", get("entry").replace('c', "search"));
        let search: Vec<String> = ["-cp", &marked, &harness_name, "--function", &search, "--unwind", &unwind, "--no-self-loops-to-assumptions", "--throw-runtime-exceptions", "--json-ui", "--trace"].map(str::to_owned).to_vec();
        let bodies: Vec<&Name> = facts.methods.iter().filter(|n| code.has_body(n) && !code.added.contains_key(n)).collect();
        let marks: Vec<String> = bodies.iter().flat_map(|n| places.get(n)).flatten().flat_map(|p| [1, 2].map(|k| format!("java::holdsup.Marks.p{p}:()V.assertion.{k}"))).collect();
        let unmarked = bodies.iter().filter(|n| !places.contains_key(n)).count();
        let kind = |id: &str, _: &str| classify(c.ensures.len(), id);
        let name = |mut items: Vec<Item>| {
            items.iter_mut().for_each(|i| i.trace = named(&c.inputs, std::mem::take(&mut i.trace)));
            items
        };
        let explain = |m: &str| (m.lines().rfind(|l| !l.trim().is_empty()).unwrap_or("the program stopped").trim().to_owned(), None);
        let mut numbers = numbers_in(&std::fs::read_to_string(file).unwrap_or_default());
        for n in facts.numbers {
            if !numbers.contains(&n) {
                numbers.push(n);
            }
        }
        // The places that JBMC can get to, or that it isn't sure about.
        let known: BTreeSet<String> = facts.starts.iter().filter_map(|n| places.get(n)).flatten().map(usize::to_string).collect();
        let known = RefCell::new(known);
        // Those for which it has an input, and the real function was run with that.
        let shown = RefCell::new(BTreeSet::new());
        let answer = || {
            // After the first line, JBMC shows its own view of the code.
            let mut items = prove(&jbmc, &args, s.root, limit, &kind).map_err(|e| e.lines().next().unwrap_or("").to_owned())?;
            // If something can fail, no other rule is proven anyway.
            if !items.iter().any(|i| i.status == Status::Fails && i.kind == Kind::Fault) {
                let ways: Vec<Item> = items.iter().filter(|i| i.status == Status::Fails).map(|i| place(Status::Fails, i.trace.clone())).collect();
                items.extend(ways);
                items.extend((0..unmarked).map(|_| place(Status::Unknown, vec![])));
                let found = reach(&jbmc, &search, s.root, limit / 4, marks);
                known.borrow_mut().extend(found.iter().filter(|i| i.status != Status::Holds).map(|i| i.text.clone()));
                shown.borrow_mut().extend(found.iter().filter(|i| i.status == Status::Fails).map(|i| i.text.clone()));
                items.extend(found);
            }
            Ok(name(items))
        };
        let job = Job { c: &c, started, tries: s.inputs, numbers, assumptions, malloc: false, unseen: "", explain: &explain, exclude: "requires" };
        real.calls.clear();
        let mut found = job.check(&mut real, answer);
        if found.iter().any(|r| r.verdict == Verdict::Proven)
            && let Err(why) = same_places(&mut copy, &real.calls, &known.borrow(), &shown.borrow())
        {
            for r in found.iter_mut().filter(|r| r.verdict == Verdict::Proven) {
                (r.verdict, r.reason) = (Verdict::Unknown, Some(why.clone()));
                r.assumptions.clear();
                r.tool_bug = Some(json!({"contract": c.id}));
            }
        }
        reports.extend(found);
    }
    Ok(reports)
}

/// The real program, and what it was asked and said.
struct Recorder {
    runner: Runner,
    calls: Vec<(String, Json, Real)>,
}

impl Program for Recorder {
    fn call(&mut self, contract: &str, inputs: &Json) -> Result<Real, RunError> {
        let said = self.runner.call(contract, inputs);
        if let Ok(r) = &said {
            self.calls.push((contract.to_owned(), inputs.clone(), r.clone()));
        }
        said
    }
    fn restart(&mut self) {
        self.runner.restart();
    }
}

/// Runs the copy of the code that has marks for the same inputs. It has to do the same, may only get to places that JBMC knows, and
/// has to get to all for which JBMC gave an input. Otherwise JBMC follows other code than the JVM.
fn same_places(copy: &mut Runner, calls: &[(String, Json, Real)], known: &BTreeSet<String>, shown: &BTreeSet<String>) -> Result<(), String> {
    let mut reached = BTreeSet::new();
    for (contract, inputs, real) in calls {
        let mut again = copy.call(contract, inputs).map_err(|e| format!("could not run the function a second time to compare the places that it gets to: {e}"))?;
        // `Runner.java` lists the places here.
        let places = std::mem::take(&mut again.unsure);
        if again != *real {
            return Err(format!("the function does not do the same every time for the input {inputs}"));
        }
        if places.iter().any(|p| !known.contains(p)) {
            return Err(format!("the real function gets to a place that the prover says it never gets to, for the input {inputs}. So the prover's answers about it can't be trusted"));
        }
        reached.extend(places);
    }
    if !shown.is_subset(&reached) {
        return Err("the prover has an input that gets to a place in the code, and the real function doesn't get there with it. So the prover's answers about it can't be trusted".into());
    }
    Ok(())
}

fn place(status: Status, trace: Vec<(String, u64)>) -> Item {
    Item { kind: Kind::Place, status, text: String::new(), file: String::new(), line: 0, trace }
}

/// Asks JBMC for an input for each of these marks. JBMC says nothing at all if it is stopped, so a set that takes too long is cut in half.
fn reach(jbmc: &Path, args: &[String], root: &Path, budget: Duration, marks: Vec<String>) -> Vec<Item> {
    let end = Instant::now() + budget;
    let (mut out, mut todo) = (vec![], vec![marks]);
    while let Some(mut set) = todo.pop().filter(|s| !s.is_empty()) {
        let left = end.saturating_duration_since(Instant::now());
        let args: Vec<String> = args.iter().cloned().chain(set.iter().flat_map(|m| ["--property".to_owned(), m.clone()])).collect();
        let ids = RefCell::new(vec![]);
        let kind = |id: &str, _: &str| {
            ids.borrow_mut().push(id.to_owned());
            Kind::Place
        };
        match if left.is_zero() { Err(String::new()) } else { prove(jbmc, &args, root, left / 2, &kind) } {
            Ok(items) => out.extend(items.into_iter().zip(ids.borrow().iter()).map(|(i, id)| Item { text: mark(id), ..i })),
            Err(_) if set.len() > 1 && !left.is_zero() => {
                let half = set.split_off(set.len() / 2);
                todo.extend([set, half]);
            }
            Err(_) => out.extend(set.iter().map(|m| Item { text: mark(m), ..place(Status::Unknown, vec![]) })),
        }
    }
    out
}

/// The number in `java::holdsup.Marks.p12:()V.assertion.1`.
fn mark(id: &str) -> String {
    id.trim_start_matches("java::holdsup.Marks.p").split(':').next().unwrap_or("").to_owned()
}

/// The names of the classes in a folder, as the class files have them.
fn class_files(dir: &Path, package: &str) -> Vec<String> {
    let mut out = Vec::new();
    for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = f.file_name().to_string_lossy().into_owned();
        if f.path().is_dir() {
            out.extend(class_files(&f.path(), &format!("{package}{name}/")));
        } else if let Some(n) = name.strip_suffix(".class") {
            out.push(format!("{package}{n}"));
        }
    }
    out
}

/// The values that an entry point makes for JBMC, and the numbers that it compares them with, in order.
fn inputs_made(entry: &Method) -> Vec<String> {
    let compares = |i: usize| entry.code.get(i + 1).is_some_and(|c| matches!(c.1.as_str(), "lcmp" | "dcmpl" | "dcmpg"));
    let one = |(i, (_, op, target)): (usize, &(u32, String, String))| match target.strip_prefix("org/cprover/CProver.nondet") {
        Some(t) => t.split(':').next().map(str::to_owned),
        None => number(op, target).filter(|_| compares(i)).map(|n| shown(&n)),
    };
    entry.code.iter().enumerate().filter_map(one).collect()
}

/// The same, from the ranges that the real program is run with.
fn inputs_wanted(d: &Domain) -> Vec<String> {
    let whole = |n: &dyn std::fmt::Display| n.to_string();
    let kind = |bits: u32, signed: bool| match (bits, signed) {
        (8, _) => "Byte",
        (16, true) => "Short",
        (16, false) => "Char",
        (32, _) => "Int",
        _ => "Long",
    };
    match d {
        Domain::BvRange { lo, hi, bits, signed } => vec![kind(*bits, *signed).to_owned(), whole(lo), whole(hi)],
        Domain::BoolAny => vec!["Boolean".into()],
        Domain::F64Any => vec!["Double".into()],
        Domain::F64Range(lo, hi) => vec!["Double".into(), shown(&Number::Float(*lo)), shown(&Number::Float(*hi))],
        Domain::Array { elem, min, max, .. } => [vec!["Int".to_owned(), whole(min), whole(max)], (0..*max).flat_map(|_| inputs_wanted(elem)).collect()].concat(),
        _ => vec!["something else".into()],
    }
}

fn shown(n: &Number) -> String {
    match n {
        Number::Whole(i) => i.to_string(),
        Number::Float(f) => format!("double {:016x}", f.to_bits()),
    }
}

fn text(p: &Path) -> String {
    p.display().to_string()
}

fn jdk(name: &str) -> Result<PathBuf, String> {
    // Not another one if it isn't in there: a program can do something else on each version.
    if let Some(home) = std::env::var_os("JAVA_HOME").filter(|h| !h.is_empty()) {
        return sys::in_folder(&Path::new(&home).join("bin"), name).ok_or_else(|| {
            format!("JAVA_HOME says `{}`, but there is no `{name}` in it. Checking Java needs a JDK, version 17 or newer. If your tests run on a Java without a compiler, run them on a JDK", home.display())
        });
    }
    on_path(name).ok_or_else(|| format!("`{name}` is not installed. Checking Java needs a JDK, version 17 or newer. Put it on your PATH or set JAVA_HOME"))
}

/// JBMC's models of `java.lang`. Their licence is the GPL with the Classpath exception, so holdsup only looks for them.
fn models(jbmc: &Path) -> Result<PathBuf, String> {
    if let Some(p) = std::env::var_os("HOLDSUP_JAVA_MODELS").map(PathBuf::from) {
        return if p.is_file() { Ok(p) } else { Err(format!("HOLDSUP_JAVA_MODELS says `{}`, but there is no such file", p.display())) };
    }
    let real = sys::real(jbmc).unwrap_or_else(|_| jbmc.to_owned());
    // Homebrew puts it into the second one.
    let places = real.parent().and_then(Path::parent).map(|d| [d.join("lib/core-models.jar"), d.join("libexec/lib/core-models.jar")]);
    places.into_iter().flatten().find(|p| p.is_file()).ok_or_else(|| {
        "`core-models.jar` is missing. JBMC needs it to know Java's own classes. It is in the packages at https://github.com/diffblue/cbmc/releases, \
         under usr/lib. Set HOLDSUP_JAVA_MODELS to where it is"
            .to_owned()
    })
}

/// Gives the numbered values of a trace the names that the contract uses.
fn named(inputs: &[(String, Domain)], trace: Vec<(String, u64)>) -> Vec<(String, u64)> {
    let mut sized = BTreeSet::new();
    let name = |n: &str| {
        let i: usize = n.strip_prefix('#')?.parse().ok()?;
        let (name, d) = inputs.get(i)?;
        Some(match d {
            Domain::Array { .. } if sized.insert(i) => format!("{name} size"),
            Domain::Array { .. } => format!("{name} item"),
            _ => name.clone(),
        })
    };
    let names: Vec<Option<String>> = trace.iter().map(|t| t.0.as_str()).map(name).collect();
    names.into_iter().zip(trace).filter_map(|(n, t)| Some((n?, t.1))).collect()
}

fn classify(rules: usize, id: &str) -> Kind {
    if let Some(m) = id.strip_prefix("java::holdsup.Rules.").and_then(|m| m.split(':').next()).filter(|_| id.contains(".assertion.")) {
        let site = |p: &str| m.strip_prefix(p)?.parse::<usize>().ok().filter(|i| *i < rules);
        if m == "call" {
            return Kind::ReachesCall;
        }
        if let Some(i) = site("reach") {
            return Kind::ReachesRule(i);
        }
        if m.starts_with("skip") {
            return site("skip").map_or(Kind::Ignore, Kind::Skips);
        }
        if let Some(i) = site("rule") {
            return Kind::Rule(i);
        }
    }
    if id.contains(".unwind.") || id.ends_with(".recursion") {
        return Kind::Unwind;
    }
    match id.split_once(".no-body.") {
        Some((_, name)) => Kind::NoBody(name.to_owned()),
        None => Kind::Fault,
    }
}

/// What `holdsup.Prepare` said. If that can't be read, the message has whatever there is to go by.
fn answer(out: &str, err: &str) -> Result<Json, String> {
    serde_json::from_str(out).map_err(|e| match err.lines().next() {
        Some(line) => format!("can't read its contracts: {line}"),
        None if out.is_empty() => "can't read its contracts: holdsup's Java program ended without an answer".into(),
        None => format!("can't read its contracts, because holdsup's own Java program gave a wrong answer ({e}): {}", out.chars().skip(e.column().saturating_sub(60)).take(80).collect::<String>()),
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn an_answer_that_cant_be_read_is_explained() {
        let said = |out, err| super::answer(out, err).unwrap_err();
        assert!(said("", "Exception in thread main\n  at x").contains("Exception in thread main"));
        assert!(said("", "").contains("without an answer"));
        let wrong = said(r#"{"sources":["/a""/b"]}"#, "");
        assert!(wrong.contains("column 17") && wrong.contains(r#"["/a""/b"]"#), "{wrong}");
    }
}
