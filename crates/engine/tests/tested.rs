//! `TESTED` has to mean that the rule was really tried.

use engine::runner::{Program, Real, RunError, Runner, RunnerCommand};
use engine::{Verdict, test_program};
use serde_json::{Value as Json, json};
use std::time::Duration;
use vir::{Contract, Domain, Refusal, Rule};

fn contract() -> Contract {
    let unread = || Refusal { function: String::new(), file: String::new(), line: 0, reason: String::new() };
    let int = Domain::IntRange(Some(0.into()), Some(1000.into()));
    Contract {
        id: "c".into(),
        label: "f".into(),
        function_name: "f".into(),
        function: Err(unread()),
        file: "a".into(),
        line: 1,
        inputs: vec![("x".into(), int)],
        requires: vec![],
        ensures: vec![Rule { name: "e".into(), text: "e".into(), function: Err(unread()) }],
        may_fail: Some(Rule { name: "may fail".into(), text: "x > 5".into(), function: Err(unread()) }),
        unroll: 0,
        timeout_ms: 0,
        trusted: vec![],
    }
}

struct Fake<F>(F, usize);
impl<F: FnMut(i64) -> Result<Real, RunError>> Program for Fake<F> {
    fn call(&mut self, _: &str, i: &Json) -> Result<Real, RunError> {
        self.1 += 1;
        (self.0)(i["x"].as_i64().unwrap())
    }
}

fn threw() -> Real {
    Real { allowed: true, returned: None, threw: Some("no".into()), may_fail: true, rules: vec![], unsure: vec![], shown: None }
}

#[test]
fn a_rule_that_never_ran_is_not_tested() {
    let r = test_program(&[contract()], &mut Fake(|_| Ok(threw()), 0), 100, 1);
    assert_eq!((r[0].verdict, r[1].verdict), (Verdict::Tested, Verdict::Unknown), "{r:?}");
    // The message names the rule about failures.
    assert!(r[0].expected.contains("x > 5"), "{}", r[0].expected);
    // How often a rule was tried is how often the function returned.
    let r = test_program(&[contract()], &mut Fake(|x| Ok(if x > 5 { threw() } else { Real { returned: Some(json!(x)), threw: None, rules: vec![("e".into(), true)], ..threw() } }), 0), 200, 1);
    assert_eq!(r[1].verdict, Verdict::Tested);
    let count = |i: usize| r[i].reason.as_ref().unwrap().split(' ').next().unwrap().parse::<usize>().unwrap();
    assert!(count(1) < count(0), "{r:?}");
}

#[test]
fn a_function_that_hangs_is_not_tried_for_hours() {
    let mut p = Fake(|x| if x > 0 { Err(RunError::Timeout) } else { Ok(Real { returned: Some(json!(0)), threw: None, rules: vec![("e".into(), true)], ..threw() }) }, 0);
    let r = test_program(&[contract()], &mut p, 1000, 1);
    // It could also just be slow, so nothing is broken.
    assert_eq!((r[0].verdict, r[1].verdict), (Verdict::Unknown, Verdict::Unknown), "{r:?}");
    assert!(r[0].input.is_none() && r[0].reason.as_ref().unwrap().contains("did not finish in time for {"), "{r:?}");
    assert!(p.1 < 30, "{} calls", p.1);
}

#[test]
fn a_program_can_not_take_all_the_memory() {
    // Asks for more than the limit, but doesn't touch it, so that a failing test does no harm. macOS only counts what was touched.
    // 0x4000 is MAP_NORESERVE, which Python has no name for before 3.13.
    let ask = if cfg!(target_os = "linux") {
        "import mmap; b = mmap.mmap(-1, 20 << 30, flags=mmap.MAP_PRIVATE | mmap.MAP_ANONYMOUS | 0x4000)"
    } else if cfg!(windows) {
        "import ctypes; f = ctypes.windll.kernel32.VirtualAlloc; f.restype = ctypes.c_void_p; f.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.c_ulong, ctypes.c_ulong]\n  if not f(None, 4 << 30, 0x3000, 4): raise OSError"
    } else {
        "b = bytearray(4 << 30); import time; time.sleep(1)"
    };
    let code = format!("import sys\nfor l in sys.stdin:\n try:\n  {ask}\n  t = 'none'\n except OSError: t = 'MemoryError'\n print('{{\"allowed\": true, \"threw\": \"%s\"}}' % t, flush=True)");
    let args = vec!["-I".to_owned(), "-c".to_owned(), code];
    // An Intel Mac at GitHub had not even touched it all after 20 seconds.
    let mut r = Runner::new(RunnerCommand { limit_memory: true, apart: false, program: sys::python(), args, cwd: ".".into(), env: vec![], timeout: Duration::from_secs(120), setup: None });
    match r.call("c", &json!({})) {
        Err(RunError::Memory) => {}
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_function_without_memory_is_not_broken() {
    // holdsup sets the limit, so reaching it says nothing about the function.
    let mut p = Fake(|x| if x > 0 { Err(RunError::Memory) } else { Ok(Real { returned: Some(json!(0)), threw: None, rules: vec![("e".into(), true)], ..threw() }) }, 0);
    let r = test_program(&[contract()], &mut p, 1000, 1);
    assert_eq!((r[0].verdict, r[1].verdict), (Verdict::Unknown, Verdict::Unknown), "{r:?}");
    assert!(r[0].input.is_none() && r[0].reason.as_ref().unwrap().contains("ran out of memory. holdsup allows 3 GB"), "{r:?}");
}

#[test]
fn a_program_says_that_it_has_no_memory() {
    let run = |limit_memory, code: &str| {
        let args = vec!["-I".to_owned(), "-c".to_owned(), format!("import os, sys\ninput()\n{code}")];
        Runner::new(RunnerCommand { limit_memory, apart: false, program: sys::python(), args, cwd: ".".into(), env: vec![], timeout: Duration::from_secs(60), setup: None }).call("c", &json!({}))
    };
    let caught = |m: &str| format!("print('{{\"allowed\": true, \"threw\": \"{m}\"}}', flush=True)");
    assert_eq!(run(true, "sys.exit('fatal error: runtime: out of memory')"), Err(RunError::Memory));
    assert_eq!(run(true, &caught("java.lang.OutOfMemoryError: Java heap space")), Err(RunError::Memory));
    // Messages of the user's own, and a program that limits itself.
    assert!(matches!(run(true, &caught("not enough memory on the device")), Ok(r) if r.threw.is_some()));
    assert!(matches!(run(true, &caught("ValueError: not enough memory")), Ok(r) if r.threw.is_some()));
    assert_eq!(run(true, &caught("not enough memory")), Err(RunError::Memory));
    for own in ["shop.Shelf$NoMemoryError: shelf is full", "shop::NoMemoryError: shelf is full", "CardMemoryError: full"] {
        assert!(matches!(run(true, &caught(own)), Ok(r) if r.threw.is_some()), "{own}");
    }
    for real in ["MemoryError", "NoMemoryError: failed to allocate memory", "OutOfMemoryError: Java heap space (Shop.java:3)", "OutOfMemoryError()", "System.OutOfMemoryException: x"] {
        assert_eq!(run(true, &caught(real)), Err(RunError::Memory), "{real}");
    }
    assert_eq!(run(true, &caught("Error: cannot allocate vector of size 74.5 Gb")), Err(RunError::Memory));
    assert!(matches!(run(true, &caught("Error: the printer is out of memory")), Ok(r) if r.threw.is_some()));
    assert_eq!(run(false, "sys.exit('out of memory')"), Err(RunError::Died("out of memory".into())));
    assert_eq!(run(true, "sys.exit('stack overflow')"), Err(RunError::Died("stack overflow".into())));
    if cfg!(unix) {
        assert_eq!(run(true, "os.kill(os.getpid(), 9)"), Err(RunError::Memory));
    }
}

#[test]
fn a_range_of_all_doubles_is_sampled_all_over() {
    let ds = [("x".to_owned(), Domain::F64Range(f64::MIN, f64::MAX))];
    let far = engine::inputs::samples(&ds, 600, 1).iter().filter(|v| matches!(v[0], vir_interp::Value::F64(x) if x.abs() > 1e307 && x.abs() < f64::MAX)).count();
    assert!(far > 50, "{far}");
}

#[test]
fn a_failure_that_does_not_come_back_is_named() {
    let mut calls = 0;
    let fine = |x: i64| Real { returned: Some(json!(x)), threw: None, may_fail: false, rules: vec![("e".into(), true)], ..threw() };
    let mut p = Fake(|x| { calls += 1; Ok(if calls == 20 { Real { threw: Some("too many open files".into()), returned: None, ..fine(x) } } else { fine(x) }) }, 0);
    let r = test_program(&[contract()], &mut p, 100, 1);
    assert!(r[0].verdict == Verdict::Unknown && r[0].reason.as_ref().unwrap().contains("too many open files"), "{r:?}");
}
