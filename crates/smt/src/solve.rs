//! Runs Z3 as a separate process, so that a crash, a hang or a memory blow-up can't take the tool with it.

use crate::arith::{parse_number, ratio_to_f64, split};
use crate::{Model, Pool, Read, Script, T, arith, bits};
use num_bigint::BigInt;
use num_traits::ToPrimitive;
use sha2::{Digest, Sha256};
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::mpsc;
use std::time::{Duration, Instant};
use sys::Process;
use vir::mask;
use vir_interp::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    Arith,
    Bits,
}

#[derive(Debug)]
pub enum Answer {
    /// No assignment satisfies the condition.
    Unsat(Encoding),
    /// An assignment that `confirm` accepted.
    Sat(Model),
    /// Why there's no answer.
    Unknown(String),
}

#[derive(Clone, Debug)]
pub struct Solver {
    pub z3: PathBuf,
    pub memory_mb: u32,
    /// Where to write each script, for `--debug`.
    pub dump: Option<PathBuf>,
    /// Remembers which questions had no solution.
    pub cache: Option<Cache>,
    /// cvc5, which then has to agree with every "no solution". It shares no code with Z3.
    pub second: Option<Second>,
}

#[derive(Clone, Debug)]
pub struct Second {
    pub cvc5: PathBuf,
    pub cache: Option<Cache>,
}

/// Holds one empty file for each exact question that Z3 answered with "unsat". The name is a fingerprint of the whole question
/// and of the solver, so an entry can't go out of date: other code asks another question. Nothing else is remembered. A
/// solution is tried out each time anyway, and a time limit may not be hit again.
// ponytail: never cleaned up. An entry is an empty file, and deleting the folder is always safe.
#[derive(Clone, Debug)]
pub struct Cache {
    pub dir: PathBuf,
    pub solver: String,
}

impl Cache {
    pub fn new(dir: PathBuf, z3: &Path) -> Result<Self, String> {
        std::fs::create_dir_all(&dir).map_err(|e| format!("can't create {}: {e}", dir.display()))?;
        // The same version can be built in more than one way.
        let file = std::fs::read(z3).map_err(|e| format!("can't read {}: {e}", z3.display()))?;
        Ok(Self { dir, solver: hex(&Sha256::digest(file)) })
    }
    fn file(&self, script: &Script) -> PathBuf {
        let mut h = Sha256::new();
        h.update(self.solver.as_bytes());
        h.update(script.text.as_bytes());
        self.dir.join(hex(&h.finalize()))
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

impl Solver {
    pub fn version(z3: &Path) -> Result<String, String> {
        let out = sys::command(z3).arg("--version").output().map_err(|e| match e.kind() {
            // The one that comes with holdsup is built for glibc, and that is what Alpine says about it.
            std::io::ErrorKind::NotFound if z3.is_file() => format!("{} is not built for this system. Install Z3 with the system's own packages (Alpine: `apk add z3`) and set HOLDSUP_Z3 to it", z3.display()),
            _ => format!("can't run {}: {e}", z3.display()),
        })?;
        let text = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        if out.status.success() && text.starts_with("Z3 version") { Ok(text) } else { Err(format!("{} is not Z3", z3.display())) }
    }

    /// Whether `condition` can hold. `confirm` runs a candidate on the plain interpreter: one encoding's candidates may not
    /// be real, and a wrong one from the exact encoding means a bug here, so neither is taken on trust.
    pub fn check(&self, pool: &Pool, condition: T, timeout: Duration, confirm: &mut dyn FnMut(&Model) -> bool) -> Answer {
        let write = |pool: &Pool, condition: T| -> Vec<(Encoding, Script)> {
            [(Encoding::Arith, arith::script(pool, condition)), (Encoding::Bits, bits::script(pool, condition))].into_iter().filter_map(|(e, s)| Some((e, s?))).collect()
        };
        // The second solver gets the question as it was, so that a mistake in the simplifier can't fool both.
        let original = || if pool.as_bool(condition).is_some() { None } else { Some(write(pool, condition)) };
        let agree = |by: Encoding| match self.second.as_ref().and_then(|_| original()) {
            Some(scripts) => self.agree(by, &scripts, timeout),
            None => Answer::Unsat(by),
        };
        let (pool, condition) = crate::known::simplify(pool, condition);
        let pool = &pool;
        match pool.as_bool(condition) {
            Some(false) => return agree(Encoding::Arith),
            Some(true) => {
                let empty = Model::new();
                return if confirm(&empty) { Answer::Sat(empty) } else { Answer::Unknown("the model and the interpreter disagree".into()) };
            }
            None => {}
        }
        let scripts = write(pool, condition);
        if scripts.is_empty() {
            return Answer::Unknown("no encoding covers this combination of integer and bit operations".into());
        }
        if let Some(c) = &self.cache
            && let Some((enc, _)) = scripts.iter().find(|(_, s)| c.file(s).exists())
        {
            return agree(*enc);
        }
        let deadline = Instant::now() + timeout;
        let (tx, rx) = mpsc::channel();
        let mut children: Vec<Process> = Vec::new();
        let mut why: Vec<String> = Vec::new();
        for (i, (enc, script)) in scripts.iter().enumerate() {
            match self.start(*enc, script, timeout) {
                Ok(mut child) => {
                    let mut out = child.child.stdout.take().expect("piped");
                    let tx = tx.clone();
                    std::thread::spawn(move || {
                        let mut text = String::new();
                        let _ = out.read_to_string(&mut text);
                        let _ = tx.send((i, text));
                    });
                    children.push(child);
                }
                Err(e) => why.push(e),
            }
        }
        drop(tx);
        let mut answer = None;
        for _ in 0..children.len() {
            // Z3 stops itself at the time limit. The extra second covers one that doesn't.
            let left = (deadline + Duration::from_secs(1)).saturating_duration_since(Instant::now());
            let Ok((i, text)) = rx.recv_timeout(left) else {
                why.push("time limit".into());
                break;
            };
            let (enc, script) = &scripts[i];
            match text.lines().next().unwrap_or("").trim() {
                "unsat" => {
                    if let Some(c) = &self.cache {
                        // Without the entry, the question is only asked again.
                        let _ = std::fs::write(c.file(script), "");
                    }
                    answer = Some(Answer::Unsat(*enc));
                    break;
                }
                "sat" => match script.read(&text) {
                    Some(m) if confirm(&m) => {
                        answer = Some(Answer::Sat(m));
                        break;
                    }
                    Some(_) if *enc == Encoding::Bits => why.push("a counterexample from the exact encoding did not hold up, which is a bug in holdsup".into()),
                    Some(_) => why.push("rounding could not be bounded tightly enough".into()),
                    None => why.push("the solver's counterexample could not be read".into()),
                },
                "timeout" | "unknown" => why.push("time limit".into()),
                "" => why.push("the solver stopped without an answer, perhaps out of memory".into()),
                other if other.contains("out of memory") => why.push("memory limit".into()),
                other => why.push(format!("solver error: {other}")),
            }
        }
        drop(children);
        if let Some(Answer::Unsat(enc)) = answer {
            return agree(enc);
        }
        answer.unwrap_or_else(|| {
            why.sort();
            why.dedup();
            Answer::Unknown(why.join("; "))
        })
    }

    /// What is left of Z3's "no solution" to the script `by`, once the second solver had its say, if there is one.
    fn agree(&self, by: Encoding, scripts: &[(Encoding, Script)], timeout: Duration) -> Answer {
        let Some(second) = &self.second else { return Answer::Unsat(by) };
        if second.cache.as_ref().is_some_and(|c| scripts.iter().any(|(_, s)| c.file(s).exists())) {
            return Answer::Unsat(by);
        }
        // It is often slower than Z3, and this is only asked for when being sure matters more.
        let timeout = 3 * timeout;
        let deadline = Instant::now() + timeout;
        let (tx, rx) = mpsc::channel();
        let mut children = Vec::new();
        for (i, (_, script)) in scripts.iter().enumerate() {
            match second.start(script, timeout, self.memory_mb) {
                Ok(mut child) => {
                    let mut out = child.child.stdout.take().expect("piped");
                    let tx = tx.clone();
                    std::thread::spawn(move || {
                        let mut text = String::new();
                        let _ = out.read_to_string(&mut text);
                        let _ = tx.send((i, text));
                    });
                    children.push(child);
                }
                Err(e) => return Answer::Unknown(e),
            }
        }
        drop(tx);
        let mut answer = Answer::Unknown("Z3 proved it, but the second solver could not confirm that".into());
        while let Ok((i, text)) = rx.recv_timeout((deadline + Duration::from_secs(1)).saturating_duration_since(Instant::now())) {
            let (enc, script) = &scripts[i];
            match text.lines().next().unwrap_or("").trim() {
                "unsat" => {
                    if let Some(c) = &second.cache {
                        let _ = std::fs::write(c.file(script), "");
                    }
                    answer = Answer::Unsat(by);
                    break;
                }
                // The other encoding allows more than what is real, so a solution there says nothing.
                "sat" if *enc == by || *enc == Encoding::Bits => {
                    answer = Answer::Unknown("the two solvers contradict each other, so one of them has a bug. Please report this".into());
                    break;
                }
                _ => {}
            }
        }
        drop(children);
        answer
    }

    fn start(&self, enc: Encoding, script: &Script, timeout: Duration) -> Result<Process, String> {
        let mut text = script.text.clone();
        text.push_str("(check-sat)\n");
        let asked: Vec<&str> = script.reads.iter().flat_map(|r| r.2.iter().map(String::as_str)).collect();
        if !asked.is_empty() {
            text.push_str(&format!("(get-value ({}))\n", asked.join(" ")));
        }
        if let Some(dir) = &self.dump {
            static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let _ = std::fs::write(dir.join(format!("query-{n}-{enc:?}.smt2")), &text);
        }
        let mut c = sys::command(&self.z3);
        c.args(["-in", "-smt2", &format!("-T:{}", timeout.as_secs().max(1)), &format!("-memory:{}", self.memory_mb)])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        // It keeps to its own limit.
        let mut child = sys::start(&mut c, 0).map_err(|e| format!("can't start the solver: {e}"))?;
        let mut stdin = child.child.stdin.take().expect("piped");
        // A solver that has already given up closes the pipe, which its output will explain.
        let _ = stdin.write_all(text.as_bytes());
        Ok(child)
    }
}

impl Second {
    fn start(&self, script: &Script, timeout: Duration, memory_mb: u32) -> Result<Process, String> {
        // Only the options differ between the two: these are about how Z3 prints numbers.
        let own = script.text.lines().filter(|l| !l.starts_with("(set-option :pp."));
        let text: String = ["(set-logic ALL)"].into_iter().chain(own).chain(["(check-sat)"]).flat_map(|l| [l, "\n"]).collect();
        let mut c = sys::command(&self.cvc5);
        c.args(["--lang=smt2", "--quiet", &format!("--tlimit={}", timeout.as_millis())]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        // cvc5 has no memory limit of its own.
        let mut child = sys::start(&mut c, memory_mb.into()).map_err(|e| format!("can't start the second solver: {e}"))?;
        let _ = child.child.stdin.take().expect("piped").write_all(text.as_bytes());
        Ok(child)
    }

    pub fn version(cvc5: &Path) -> Result<String, String> {
        let out = sys::command(cvc5).arg("--version").output().map_err(|e| format!("can't run {}: {e}", cvc5.display()))?;
        let text = String::from_utf8_lossy(&out.stdout).lines().next().unwrap_or("").to_owned();
        if out.status.success() && text.contains("cvc5") { Ok(text) } else { Err(format!("{} is not cvc5", cvc5.display())) }
    }
}

impl Script {
    /// The symbols' values from `sat` followed by the reply to `get-value`.
    fn read(&self, reply: &str) -> Option<Model> {
        let body = reply.trim_start().strip_prefix("sat")?.trim();
        let mut values = Vec::new();
        if !self.reads.is_empty() {
            let inner = body.strip_prefix('(')?.strip_suffix(')')?;
            for pair in split(inner) {
                let parts = split(pair.strip_prefix('(')?.strip_suffix(')')?);
                values.push(parts.get(1)?.clone());
            }
        }
        let mut it = values.into_iter();
        let mut model = Model::new();
        for (name, read, terms) in &self.reads {
            let vals: Vec<String> = it.by_ref().take(terms.len()).collect();
            model.push((name.clone(), value(read, &vals)?));
        }
        Some(model)
    }
}

fn value(read: &Read, v: &[String]) -> Option<Value> {
    let first = v.first()?.as_str();
    Some(match read {
        Read::Bool => Value::Bool(first == "true"),
        Read::Int | Read::BvAsInt(_) => {
            let (n, d) = parse_number(first)?;
            let n: BigInt = n / d;
            match read {
                Read::BvAsInt(bits) => Value::Bv(mask(n.to_i128()? as u64, *bits)),
                _ => Value::Int(n),
            }
        }
        Read::Real => {
            let [nan, pinf, ninf, nz, val] = v else { return None };
            let on = |s: &String| s == "true";
            Value::F64(if on(nan) {
                f64::NAN
            } else if on(pinf) {
                f64::INFINITY
            } else if on(ninf) {
                f64::NEG_INFINITY
            } else if on(nz) {
                -0.0
            } else {
                let (n, d) = parse_number(val)?;
                ratio_to_f64(&n, &d) + 0.0
            })
        }
        Read::Fp => Value::F64(fp(first)?),
        Read::WholeBv(w) => Value::F64(vir::bv_value(raw(first)?, *w, true) as f64),
        Read::IntBv => Value::Int((raw(first)? as i64).into()),
        Read::Bv => Value::Bv(raw(first)?),
    })
}

fn raw(s: &str) -> Option<u64> {
    if let Some(h) = s.strip_prefix("#x") {
        return u64::from_str_radix(h, 16).ok();
    }
    if let Some(b) = s.strip_prefix("#b") {
        return u64::from_str_radix(b, 2).ok();
    }
    s.strip_prefix("(_ bv")?.split(' ').next()?.parse().ok()
}

fn fp(s: &str) -> Option<f64> {
    if let Some(name) = s.strip_prefix("(_ ") {
        return Some(match name.split(' ').next()? {
            "NaN" => f64::NAN,
            "+oo" => f64::INFINITY,
            "-oo" => f64::NEG_INFINITY,
            "+zero" => 0.0,
            "-zero" => -0.0,
            _ => return None,
        });
    }
    let parts = split(s.strip_prefix("(fp ")?.strip_suffix(')')?);
    let [sign, exp, frac] = parts.as_slice() else { return None };
    Some(f64::from_bits(raw(sign)? << 63 | raw(exp)? << 52 | raw(frac)?))
}
