mod explain;
mod before;
mod gate;
mod langs;
mod launch;
mod mcp;
mod names;
mod nearby;
mod repro;
mod review;
mod setup;
mod show;
mod strength;
mod work;

use engine::{Report, Verdict, report::exit_code, runner::Runner, texts};
use serde_json::{Value as Json, json};
use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::exit;
use std::time::{Duration, Instant};

const HELP: &str = "\
holdsup proves that your code keeps its contract for every input, or shows you the input that breaks it.

Usage: holdsup check [PATH...]     check every proof file, or only those under PATH
       holdsup explain ID          what a result means, and what to do about it
       holdsup replay ID INPUT     run the real function on one input, given as JSON, and look at one rule.
                                   With `-` alone, it reads both as a JSON list from standard input
       holdsup init                get a project ready. Add --ci for a GitHub workflow, --agents for an AGENTS.md
                                   and a skill for AI agents
       holdsup doctor              look for missing tools. Add --all for every language
       holdsup mcp                 let an AI agent check its work, over the Model Context Protocol
       holdsup strength [PATH...]  plant small bugs in the code, and show the ones that no contract would catch
       holdsup review [PATH...]    show what each contract allows and what your code then does, so that you can see
                                   a rule that says the wrong thing
       holdsup lock                record every contract in holdsup.lock, for a person to approve
       holdsup gate --base REF     check a proposed change, including whether it weakens an approved contract
       holdsup compare [PATH...]   run many inputs, and compare your code with holdsup's model of it

Options:
  --json             print one JSON document
  --inputs N         how many inputs to run for each contract, where inputs are run
  --timeout SECONDS  time limit for each question to the solver. If it is more than 5, your functions also get that long
                     for each input, except in C, C++, Java and Rust, where that stays 5
  --allow-contract-changes
                     for `gate`: list changed contracts, but don't block on them. Only for a run that a person approved
  --changed          for `check`: only what differs from the last commit, or from `--base REF`
  --try              also run functions that holdsup can't read, on many inputs. They might write files or use the
                     network, so only use it for code that is safe to run
  --language NAME    for `check`: only proof files of one language, such as `python`
  --accept VERDICT   for `check`: also pass with BOUNDED, TESTED or UNKNOWN. None of them is a proof
  --two-solvers      only call something PROVEN if a second, independent solver (cvc5) agrees. Slower
  --no-cache         ask the solver everything again
  --debug            print the translated program, and keep the solver's input in .holdsup/debug

Exit codes: 0 everything is proven. 1 something is broken, or checks nothing. 2 something is not decided. 3 an error.
`strength` ends with 0 only if every contract that it measured is STRONG, with 3 if it couldn't read all of them, and with 2 otherwise. `explain` ends with 0 for any result that it can explain, also a broken one.
`review` ends with 0 if it could show what every contract's function does, also where a rule is broken, with 2 if not, and with 3 on an error.";

fn fail(msg: impl std::fmt::Display) -> ! {
    // The message can have a name from the project. GitHub takes a line that starts like this for a command.
    let msg = texts::visible(&msg.to_string()).split('\n').map(|l| if l.trim_start().starts_with("::") { format!("| {l}") } else { l.to_owned() }).collect::<Vec<_>>().join("\n");
    eprintln!("holdsup: {msg}");
    exit(3)
}

#[derive(Default)]
struct Args {
    paths: Vec<String>,
    json: bool,
    debug: bool,
    base: Option<String>,
    allow_contract_changes: bool,
    changed: bool,
    no_cache: bool,
    two_solvers: bool,
    all: bool,
    try_unread: bool,
    ci: bool,
    agents: bool,
    timeout: Option<Duration>,
    inputs: Option<usize>,
    accept: Vec<Verdict>,
    language: Option<String>,
}

fn parse(mut it: impl Iterator<Item = String>) -> Args {
    let mut a = Args::default();
    while let Some(s) = it.next() {
        match s.as_str() {
            "--json" => a.json = true,
            "--debug" => a.debug = true,
            "--changed" => a.changed = true,
            "--try" => a.try_unread = true,
            "--help" | "-h" => {
                println!("{HELP}");
                exit(0)
            }
            "--all" => a.all = true,
            "--ci" => a.ci = true,
            "--agents" => a.agents = true,
            "--no-cache" => a.no_cache = true,
            "--two-solvers" => a.two_solvers = true,
            "--allow-contract-changes" => a.allow_contract_changes = true,
            // Only what a person could reasonably settle for. Broken code never passes.
            "--accept" => match it.next().as_deref() {
                Some("BOUNDED") => a.accept.push(Verdict::Bounded),
                Some("TESTED") => a.accept.push(Verdict::Tested),
                Some("UNKNOWN") => a.accept.push(Verdict::Unknown),
                _ => fail("--accept needs BOUNDED, TESTED or UNKNOWN"),
            },
            "--language" => match it.next() {
                Some(l) if langs::LANGUAGES.iter().any(|x| x.dir == l) => a.language = Some(l),
                _ => fail(format!("--language needs one of: {}", langs::LANGUAGES.iter().map(|l| l.dir).collect::<Vec<_>>().join(", "))),
            },
            "--base" => a.base = Some(it.next().unwrap_or_else(|| fail("--base needs a branch or commit"))),
            "--inputs" => match it.next().and_then(|v| v.parse().ok()) {
                Some(n) => a.inputs = Some(n),
                None => fail("--inputs needs a number"),
            },
            "--timeout" => match it.next().and_then(|v| v.parse::<f64>().ok()).filter(|t| *t > 0.0 && *t < 1e6) {
                Some(t) => a.timeout = Some(Duration::from_secs_f64(t)),
                None => fail("--timeout needs a number of seconds"),
            },
            s if s.starts_with('-') && s != "-" => fail(format!("unknown option `{s}`. Try `holdsup --help`")),
            _ => a.paths.push(s),
        }
    }
    a
}

fn main() {
    // Nested code means nested calls here, and the first thread only has 1 MB on Windows.
    let (done, wait) = std::sync::mpsc::channel::<()>();
    let all = move || {
        let _done = done; // Gone as soon as the work ends, however it ends.
        run();
    };
    let work = std::thread::Builder::new().stack_size(engine::STACK).spawn(all).unwrap_or_else(|e| fail(format!("can't start a thread: {e}")));
    // A hard proof can take minutes. Without a word, that looks as if it hangs. Programs that read this don't need it.
    if std::io::stderr().is_terminal() && std::env::args().nth(1).is_some_and(|c| ["check", "gate", "lock", "strength"].contains(&c.as_str())) {
        let start = Instant::now();
        while wait.recv_timeout(Duration::from_secs(10)) == Err(std::sync::mpsc::RecvTimeoutError::Timeout) {
            eprintln!("holdsup: still working, {} s so far", start.elapsed().as_secs());
        }
    }
    if work.join().is_err() {
        std::process::exit(101);
    }
}

fn run() {
    // `holdsup check | head` closes the output early. That is no reason for a crash report, but no success either.
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        if p.payload().downcast_ref::<String>().is_some_and(|m| m.starts_with("failed printing to")) {
            std::process::exit(3);
        }
        usual(p);
    }));
    langs::home();
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("check") => check(parse(args)),
        // Everything else would ignore these, which must not go unnoticed.
        Some(_) if std::env::args().any(|a| a == "--accept" || a == "--language") => fail("--accept and --language only work with `check`"),
        Some("lock") => match gate::lock(&settings(&parse(args))) {
            Ok(m) => println!("{m}"),
            Err(e) => fail(e),
        },
        Some("gate") => gate(parse(args)),
        Some("strength") => strength(parse(args)),
        Some("explain") => explain(parse(args)),
        Some("replay") => replay(parse(args)),
        Some("doctor") => doctor(parse(args)),
        Some("init") => {
            let a = parse(args);
            match setup::init(&settings(&a).root, a.ci, a.agents) {
                Ok(m) if a.json => println!("{:#}", json!({"schema": 1, "exit": 0, "message": m})),
                Ok(m) => print!("{m}"),
                Err(e) => fail(e),
            }
        }
        Some("mcp") => mcp::serve().unwrap_or_else(|e| fail(e)),
        Some("compare") => compare(parse(args)),
        Some("review") => review(parse(args)),
        Some("--version" | "-V") => println!("holdsup {}", env!("CARGO_PKG_VERSION")),
        None | Some("help" | "--help" | "-h") => println!("{HELP}"),
        Some(other) => fail(format!("unknown command `{other}`. Try `holdsup --help`")),
    }
}

/// Looks for mistakes in holdsup itself: places where a frontend or the interpreter misreads the language.
fn compare(a: Args) {
    let root: PathBuf = std::env::current_dir().and_then(|d| sys::real(&d)).unwrap_or_else(|e| fail(e));
    let (mut contracts, mut compared, mut refused, mut differences) = (0, 0, 0, Vec::new());
    for (lang, files) in langs::find(&root, &a.paths, a.language.as_deref()).unwrap_or_else(|e| fail(e)) {
        if lang.frontend.is_empty() {
            continue;
        }
        let p = lang.read(&root, &files, a.timeout).unwrap_or_else(|e| fail(e));
        differences.extend(p.errors.iter().map(|e| json!({"file": e.file, "line": e.line, "error": e.message})));
        let mut runner = Runner::new(p.runner);
        for (i, c) in p.module.contracts.iter().enumerate() {
            contracts += 1;
            // Not code that can't be read, but a mistake in the frontend.
            let refusals = std::iter::once(&c.function).chain(c.requires.iter().chain(&c.ensures).chain(&c.may_fail).map(|r| &r.function)).filter_map(|f| f.as_ref().err());
            differences.extend(refusals.filter(|r| r.reason.contains(vir::TRANSLATED_WRONGLY)).map(|r| json!({"file": r.file, "line": r.line, "error": r.reason})));
            match engine::check::compare(&p.module, c, &mut runner, a.inputs.unwrap_or(100), i as u64) {
                Some(r) => {
                    compared += r.compared;
                    differences.extend(r.differences);
                }
                None => refused += 1,
            }
        }
    }
    if a.json {
        println!("{:#}", json!({"schema": 1, "contracts": contracts, "refused": refused, "compared": compared, "differences": differences}));
    } else {
        for d in &differences {
            println!("{d:#}");
        }
        // Files that can't be read are listed with the differences, but they are none.
        let errors = differences.iter().filter(|d| d.get("line").is_some()).count();
        let unread = if errors > 0 { format!(", {errors} errors") } else { String::new() };
        println!("{contracts} contracts ({refused} can't be read), {compared} inputs compared, {} differences{unread}", differences.len() - errors);
    }
    // Nothing compared is no agreement.
    exit(if !differences.is_empty() { 3 } else if compared == 0 { 2 } else { 0 })
}

fn settings(a: &Args) -> work::Settings {
    let root = std::env::current_dir().and_then(|d| sys::real(&d)).unwrap_or_else(|e| fail(e));
    let changed = a.changed.then(|| a.base.clone().unwrap_or_else(|| "HEAD".into()));
    work::Settings { root, timeout: a.timeout, inputs: a.inputs, debug: a.debug, try_unread: a.try_unread, cache: !a.no_cache, two_solvers: a.two_solvers, changed }
}

fn check(a: Args) {
    let start = Instant::now();
    let set = settings(&a);
    let found = langs::find(&set.root, &a.paths, a.language.as_deref()).unwrap_or_else(|e| fail(e));
    if found.is_empty() {
        fail("there are no proof files here");
    }
    let mut left_out = 0;
    let found = match &set.changed {
        None => found,
        Some(base) => {
            let (found, n) = work::only_changed(found, &set, base).unwrap_or_else(|e| fail(e));
            left_out = n;
            found
        }
    };
    let w = work::run(found, &set).unwrap_or_else(|e| fail(e));
    // Where holdsup's model and the real program disagree, holdsup has a mistake. Nobody can settle for that.
    let accepted = |r: &Report| a.accept.contains(&r.verdict) && r.tool_bug.is_none();
    let code = if w.errors.is_empty() { exit_code(w.reports.iter().filter(|r| !accepted(r)).map(|r| r.verdict)) } else { 3 };
    if a.json {
        // `ok` and `message` are for the libraries, so that they all judge and explain a result in the same way.
        let result = |r: &Report| {
            let mut j = r.to_json();
            j["ok"] = json!(r.verdict == Verdict::Proven || accepted(r));
            j["message"] = json!(show::message(r));
            j
        };
        let errors: Vec<_> = w.errors.iter().map(|e| json!({"file": e.file, "line": e.line, "message": e.message})).collect();
        println!("{:#}", json!({"schema": 1, "exit": code, "results": w.reports.iter().map(result).collect::<Vec<_>>(), "errors": errors, "left_out": left_out}));
    } else {
        let st = show::Style::detect();
        print!("{}", show::reports(&w.reports, st));
        tests(&set.root, &w.reports, st);
        for e in &w.errors {
            println!("{}  {}:{}\n", st.verdict(Verdict::Error, "✗ ERROR"), texts::in_line(&e.file), e.line);
            println!("  {}\n", texts::lines(&e.message));
        }
        // The frontends give a refused contract's place, and no input was ever run.
        let unread = w.reports.iter().filter(|r| r.verdict == Verdict::Unknown && !r.replayed).count();
        if unread > 0 && !a.try_unread {
            println!("{}", st.dim("For code that holdsup can't read, `--try` runs it on many inputs instead. Only use that if the code is safe to run."));
        }
        if left_out > 0 {
            println!("{}", st.dim(&format!("Not checked: {left_out} proof files that the changes don't touch")));
        }
        println!("{}", show::summary(&w.reports, w.errors.len(), start.elapsed().as_secs_f64(), st));
    }
    exit(code)
}

/// Keeps each failing input as a test, and says where.
fn tests(root: &std::path::Path, rs: &[Report], st: show::Style) {
    let mut numbers = std::collections::HashMap::new();
    let mut lines = Vec::new();
    for r in rs {
        // Some disks take `Pay` and `pay` for the same file.
        let n = numbers.entry(r.function.to_lowercase()).or_insert(0);
        if let Some(f) = repro::write_test(root, r, *n + 1) {
            *n += 1;
            lines.push(format!("  {}", texts::in_line(&f.to_string())));
        }
    }
    if !lines.is_empty() {
        println!("{}\n{}\n", st.dim("Tests that keep these inputs, to copy into your own:"), lines.join("\n"));
    }
}

fn explain(a: Args) {
    let [id] = &a.paths[..] else { fail("explain needs the id of one result, such as `price.proof.ts#applyDiscount/never-negative`") };
    let set = settings(&a);
    let file = id.split('#').next().unwrap_or("").to_owned();
    let found = langs::find(&set.root, &[file], None).unwrap_or_else(|e| fail(e));
    let w = work::run(found, &set).unwrap_or_else(|e| fail(e));
    // The id of a contract stands for all of its rules.
    let hits: Vec<&Report> = w.reports.iter().filter(|r| r.id == *id || r.contract == *id || !id.contains('#')).collect();
    if hits.is_empty() {
        let near: Vec<String> = w.reports.iter().map(|r| format!("  {}", r.id)).collect();
        let errors: Vec<String> = w.errors.iter().map(|e| format!("  {}:{}: {}", e.file, e.line, e.message)).collect();
        fail(format!("there is no result `{id}`. These exist in that file:\n{}", [near, errors].concat().join("\n")));
    }
    // It explains, and judges nothing: `check` has the exit codes for that. But a file with errors was not read as a whole.
    for e in &w.errors {
        eprintln!("holdsup: {}:{}: {}", texts::in_line(&e.file), e.line, texts::lines(&e.message));
    }
    let code = if w.errors.is_empty() { 0 } else { 3 };
    if a.json {
        let st = show::Style { color: false };
        let all: Vec<_> = hits.iter().map(|r| json!({"result": r.to_json(), "explanation": explain::text(r, st)})).collect();
        println!("{:#}", json!({"schema": 1, "exit": code, "results": all}));
    } else {
        let st = show::Style::detect();
        hits.iter().for_each(|r| println!("{}", explain::text(r, st)));
    }
    exit(code)
}

fn replay(a: Args) {
    let not_json = |e: serde_json::Error| -> ! { fail(format!("the input is not JSON: {e}")) };
    let (id, input): (String, Json) = match &a.paths[..] {
        [both] if both == "-" => serde_json::from_reader(std::io::stdin()).unwrap_or_else(|e| not_json(e)),
        [id, input] => (id.clone(), serde_json::from_str(input).unwrap_or_else(|e| not_json(e))),
        _ => fail("replay needs the id of a rule and an input as JSON"),
    };
    let r = repro::replay(&settings(&a).root, &id, &input, a.timeout).unwrap_or_else(|e| fail(e));
    let code = i32::from(matches!(r, repro::Again::Fails(_)));
    if a.json {
        let (repro::Again::Holds(j) | repro::Again::Fails(j)) = &r;
        println!("{:#}", json!({"schema": 1, "exit": code, "result": j}));
    } else {
        println!("{}", repro::text(&r));
    }
    exit(code)
}

fn doctor(a: Args) {
    let checks = setup::doctor(&settings(&a).root, a.all).unwrap_or_else(|e| fail(e));
    let code = if checks.iter().any(|c| c.needed && !c.ok) { 3 } else { 0 };
    if a.json {
        println!("{:#}", json!({"schema": 1, "exit": code, "checks": checks.iter().map(setup::Check::to_json).collect::<Vec<_>>()}));
    } else {
        let st = show::Style::detect();
        checks.iter().for_each(|c| println!("{}", c.text(st)));
        println!("\n{}", if code == 0 { "Ready." } else { "Something that this project needs is missing." });
    }
    exit(code)
}

fn strength(a: Args) {
    let set = settings(&a);
    let found = langs::find(&set.root, &a.paths, None).unwrap_or_else(|e| fail(e));
    let (results, errors) = strength::run(found, &set).unwrap_or_else(|e| fail(e));
    let code = strength::exit_code(&results, &errors);
    if a.json {
        let errors: Vec<_> = errors.iter().map(|e| json!({"file": e.file, "line": e.line, "message": e.message})).collect();
        println!("{:#}", json!({"schema": 1, "exit": code, "results": results.iter().map(strength::Strength::to_json).collect::<Vec<_>>(), "errors": errors}));
    } else {
        let st = show::Style::detect();
        results.iter().for_each(|r| println!("{}", r.text(st)));
        for e in &errors {
            println!("{}  {}:{}\n", st.verdict(Verdict::Error, "✗ ERROR"), texts::in_line(&e.file), e.line);
            println!("  {}\n", texts::lines(&e.message));
        }
        println!("{}", st.dim("This is evidence, not a grade: it only tries small, simple bugs."));
    }
    exit(code)
}

fn review(a: Args) {
    let set = settings(&a);
    let found = langs::find(&set.root, &a.paths, a.language.as_deref()).unwrap_or_else(|e| fail(e));
    if found.is_empty() {
        fail("there are no proof files here");
    }
    let (reviews, errors, left) = review::run(found, &set).unwrap_or_else(|e| fail(e));
    // It shows, and decides nothing. A contract that could not be looked at is not a success, though.
    let code = if !errors.is_empty() { 3 } else if reviews.is_empty() || !left.is_empty() || reviews.iter().any(|r| !r.looked) { 2 } else { 0 };
    if a.json {
        let errors: Vec<_> = errors.iter().map(|e| json!({"file": e.file, "line": e.line, "message": e.message})).collect();
        println!("{:#}", json!({"schema": 1, "exit": code, "contracts": reviews.iter().map(review::Review::to_json).collect::<Vec<_>>(), "left_out": left, "errors": errors}));
    } else {
        let st = show::Style::detect();
        reviews.iter().for_each(|r| println!("{}", r.text(st)));
        left.iter().for_each(|l| println!("{}\n", texts::in_line(l)));
        for e in &errors {
            println!("{}  {}:{}\n", st.verdict(Verdict::Error, "✗ ERROR"), texts::in_line(&e.file), e.line);
            println!("  {}\n", texts::lines(&e.message));
        }
        println!("{}", st.dim("This proves nothing. Read each rule and example, and ask whether that is what you want the function to do."));
    }
    exit(code)
}

fn gate(a: Args) {
    let Some(base) = &a.base else { fail("gate needs `--base`, the branch that the change goes into, such as `--base origin/main`") };
    let (items, compared) = gate::gate(&settings(&a), base, a.allow_contract_changes).unwrap_or_else(|e| fail(e));
    let blocked = items.iter().filter(|i| i.blocks).count();
    let code = i32::from(blocked > 0);
    if a.json {
        println!("{:#}", json!({"schema": 1, "exit": code, "base": {"name": compared.name, "commit": compared.commit}, "items": items.iter().map(gate::Item::to_json).collect::<Vec<_>>()}));
    } else {
        let st = show::Style::detect();
        items.iter().for_each(|i| println!("{}", i.text(st)));
        println!("{}", st.dim(&format!("Compared with {}, commit {}", compared.name, compared.commit.get(..12).unwrap_or(&compared.commit))));
        let unsure = items.iter().any(|i| i.kind != "new");
        println!("{}", if blocked > 0 { format!("Blocked by {blocked} of these. A person has to approve a change of contracts, or the code has to be fixed.") } else if unsure { "Nothing is blocked. But some of what is marked REVIEW could weaken an approved contract, so a person should read that.".into() } else { "Nothing weakens an approved contract.".into() });
    }
    exit(code)
}
