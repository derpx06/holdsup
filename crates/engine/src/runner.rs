//! Talks to a program that runs the user's real code. One JSON object per line each way; see `protocol/PROTOCOL.md`.
//!
//! The program is separate, gets a time limit and no environment beyond what it needs to start. That is not a sandbox.

use serde_json::{Value as Json, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct RunnerCommand {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    /// Variables to pass on top of the bare minimum.
    pub env: Vec<(String, String)>,
    pub timeout: Duration,
    /// Sent once to every new process, before anything else.
    pub setup: Option<Json>,
    /// Limit how much memory it can write to. Not for programs that limit themselves, such as C with a sanitizer, which
    /// reserves far more than it uses.
    pub limit_memory: bool,
    /// The program opens the files that `HOLDSUP_REQUESTS` and `HOLDSUP_REPLIES` name, and its standard output is only for what the
    /// user's code prints. For languages that can't swap their streams themselves.
    pub apart: bool,
}

/// Something that runs the function under test.
pub trait Program {
    fn call(&mut self, contract: &str, inputs: &Json) -> Result<Real, RunError>;
    /// Forgets everything that earlier calls left behind.
    fn restart(&mut self) {}
}

pub struct Runner {
    cmd: RunnerCommand,
    live: Option<Live>,
    /// Why the project can't be loaded. It won't load the next time either.
    unusable: Option<RunError>,
}
struct Live {
    process: sys::Process,
    requests: Box<dyn Write + Send>,
    lines: Receiver<String>,
    /// The end of what it printed to standard error.
    noise: Arc<Mutex<Vec<u8>>>,
}

/// What the real function did with one input.
#[derive(Clone, Debug, PartialEq)]
pub struct Real {
    /// Every `requires` accepted the input.
    pub allowed: bool,
    pub returned: Option<Json>,
    pub threw: Option<String>,
    /// Whether the contract lets the function fail for this input.
    pub may_fail: bool,
    /// Each rule's name and whether it held. A rule that itself failed did not hold.
    pub rules: Vec<(String, bool)>,
    /// Rules that gave neither yes nor no, such as one that failed itself. They count as not held, but blame nobody.
    pub unsure: Vec<String>,
    /// The result as a person would write it, if `returned` has another form, such as a text that is sent as a list of letters. Only for messages.
    pub shown: Option<Json>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RunError {
    /// The function did not finish in time.
    Timeout,
    /// It ran out of memory. holdsup sets the limit, so that says nothing about the function.
    Memory,
    /// The process died, for example by running out of stack.
    Died(String),
    /// The program doesn't follow the protocol.
    Protocol(String),
}

impl std::fmt::Display for RunError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RunError::Timeout => write!(f, "it did not finish in time"),
            RunError::Memory => write!(f, "it ran out of memory. holdsup allows {} GB", MEMORY_MB >> 10),
            RunError::Died(m) => write!(f, "the process running it stopped: {m}"),
            RunError::Protocol(m) => write!(f, "{m}"),
        }
    }
}

/// Loading the user's project can mean compiling it.
const SETUP_TIME: Duration = Duration::from_secs(120);

/// Enough for a compiler or a virtual machine, and too little to bring the computer to a stop.
pub const MEMORY_MB: u64 = 3 << 10;

/// Whether the last words of a program say that it had no memory left.
fn no_memory(said: &str) -> bool {
    ["ut of memory", "ut Of Memory", "OutOfMemory", "MemoryError", "ot enough memory", "annot allocate memory", "Allowed memory size", "eap exhausted", "memory allocation of "].iter().any(|w| said.contains(w))
}

/// The same for an error that the program caught. Only the kind of error counts, or the whole message where the language has no kinds: a message
/// of the user's can be about the memory of something else.
fn caught_no_memory(threw: &str) -> bool {
    // The whole name, because `shop.NoMemoryError` is an error of the user's.
    let kind = threw.split([':', '(', ' ']).next().unwrap_or_default();
    let kind = kind.strip_prefix("java.lang.").or(kind.strip_prefix("System.")).unwrap_or(kind);
    ["MemoryError", "NoMemoryError", "OutOfMemoryError", "OutOfMemoryException", "Out_of_memory"].contains(&kind)
        || ["not enough memory", "Out of Memory"].contains(&threw.trim())
        || threw.contains("rror: cannot allocate vector of size ")
}

impl Runner {
    pub fn new(cmd: RunnerCommand) -> Self {
        Self { cmd, live: None, unusable: None }
    }

    fn start(&mut self) -> Result<(), RunError> {
        if self.live.is_none() {
            let mut c = sys::clean(&self.cmd.program, &[]);
            c.args(&self.cmd.args).current_dir(&self.cmd.cwd).envs(self.cmd.env.iter().map(|(k, v)| (k, v)));
            let failed = |e| RunError::Died(format!("can't start {}: {e}", self.cmd.program.display()));
            let link = if self.cmd.apart { Some(sys::Link::new(&mut c).map_err(failed)?) } else { None };
            let (mut err, theirs) = std::io::pipe().map_err(failed)?;
            if self.cmd.apart {
                c.stdin(sys::no_input()).stdout(theirs.try_clone().map_err(failed)?);
            } else {
                c.stdin(Stdio::piped()).stdout(Stdio::piped());
            }
            let mut process = sys::start(c.stderr(theirs), if self.cmd.limit_memory { MEMORY_MB } else { 0 }).map_err(failed)?;
            // Our copies of its ends of the pipes. While they are open, reading would not notice that the program is gone.
            drop(c);
            // Always read, or a program that prints a lot would stop and wait.
            let noise = Arc::new(Mutex::new(Vec::new()));
            let sink = noise.clone();
            std::thread::spawn(move || {
                let mut chunk = [0; 4096];
                while let Ok(n @ 1..) = err.read(&mut chunk) {
                    let mut all = sink.lock().expect("no panic");
                    all.extend_from_slice(&chunk[..n]);
                    let extra = all.len().saturating_sub(4096);
                    all.drain(..extra);
                }
            });
            let (requests, replies): (Box<dyn Write + Send>, Box<dyn Read + Send>) = match link.map(|l| l.open(&mut process, SETUP_TIME)) {
                None => (Box::new(process.child.stdin.take().expect("piped")), Box::new(process.child.stdout.take().expect("piped"))),
                Some(Some(both)) => both,
                // It never got that far. Asking it anything says why.
                Some(None) => (Box::new(std::io::Cursor::new([0; 0])), Box::new(std::io::empty())),
            };
            let (tx, lines) = channel();
            std::thread::spawn(move || {
                for line in BufReader::new(replies).lines() {
                    if line.is_err() || tx.send(line.unwrap_or_default()).is_err() {
                        break;
                    }
                }
            });
            self.live = Some(Live { process, requests, lines, noise });
            if let Some(setup) = self.cmd.setup.clone() {
                let e = match self.exchange(&setup, SETUP_TIME) {
                    Ok(r) => r.get("error").map(|e| e.as_str().unwrap_or("unknown error").to_owned()),
                    Err(e) => Some(e.to_string()),
                };
                self.unusable = e.map(RunError::Protocol);
            }
        }
        if let Some(e) = &self.unusable {
            return Err(e.clone());
        }
        Ok(())
    }

    fn stop(&mut self) -> String {
        let Some(mut l) = self.live.take() else { return String::new() };
        l.process.stop();
        // The reader may still be busy with the last words.
        std::thread::sleep(Duration::from_millis(20));
        String::from_utf8_lossy(&l.noise.lock().expect("no panic")).trim().to_owned()
    }

    fn ask(&mut self, request: &Json) -> Result<Json, RunError> {
        self.start()?;
        self.exchange(request, self.cmd.timeout)
    }

    fn exchange(&mut self, request: &Json, timeout: Duration) -> Result<Json, RunError> {
        let live = self.live.as_mut().expect("started");
        let sent = writeln!(live.requests, "{request}").and_then(|_| live.requests.flush());
        let reply = if sent.is_ok() { live.lines.recv_timeout(timeout) } else { Err(RecvTimeoutError::Disconnected) };
        match reply {
            Ok(line) => serde_json::from_str(&line).map_err(|_| RunError::Protocol(line.chars().take(300).collect())),
            Err(RecvTimeoutError::Timeout) => {
                self.stop();
                Err(RunError::Timeout)
            }
            Err(RecvTimeoutError::Disconnected) => {
                let killed = self.live.as_mut().is_some_and(|l| l.process.killed());
                let said = self.stop();
                Err(if self.cmd.limit_memory && (killed || no_memory(&said)) { RunError::Memory } else { RunError::Died(said) })
            }
        }
    }

    /// The contracts the program declares, for languages that holdsup can only test.
    pub fn describe(&mut self) -> Result<Json, RunError> {
        self.ask(&json!({"op": "describe"}))
    }
}

impl Program for Runner {
    fn restart(&mut self) {
        self.stop();
    }
    fn call(&mut self, contract: &str, inputs: &Json) -> Result<Real, RunError> {
        let r = self.ask(&json!({"op": "call", "contract": contract, "inputs": inputs}))?;
        let odd = || RunError::Protocol(r.to_string().chars().take(300).collect());
        if let Some(e) = r.get("error") {
            return Err(RunError::Protocol(e.as_str().unwrap_or("unknown error").to_owned()));
        }
        let allowed = r.get("allowed").and_then(Json::as_bool).ok_or_else(odd)?;
        let threw = r.get("threw").and_then(Json::as_str).map(str::to_owned);
        if self.cmd.limit_memory && threw.as_deref().is_some_and(caught_no_memory) {
            return Err(RunError::Memory);
        }
        let returned = r.get("returned").cloned();
        if allowed && threw.is_some() == returned.is_some() {
            return Err(odd());
        }
        let mut rules = Vec::new();
        if let Some(o) = r.get("rules").and_then(Json::as_object) {
            rules.extend(o.iter().map(|(k, v)| (k.clone(), *v == json!(true))));
        }
        let unsure = r.get("unsure").and_then(Json::as_array).into_iter().flatten().filter_map(|n| n.as_str().map(str::to_owned)).collect();
        Ok(Real { allowed, returned, threw, may_fail: r.get("may_fail") == Some(&json!(true)), rules, unsure, shown: r.get("shown").cloned() })
    }
}

impl Drop for Runner {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Runs the model in place of the real code, for functions that only exist as a model.
pub struct ModelProgram<'a>(pub &'a vir::Module);

impl Program for ModelProgram<'_> {
    fn call(&mut self, id: &str, inputs: &Json) -> Result<Real, RunError> {
        crate::check::simulate(self.0, id, inputs).ok_or_else(|| RunError::Protocol("the model can't follow this input".into()))
    }
}
