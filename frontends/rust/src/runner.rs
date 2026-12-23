//! Runs contracts on the real functions, as `protocol/PROTOCOL.md` describes.

use crate::json::{quote, Json};
use std::cell::RefCell;
use std::fmt::Debug;
use std::io::{BufRead, Write};
use std::panic::{catch_unwind, set_hook, AssertUnwindSafe};

/// Made by [`contract!`](crate::contract).
pub struct Contract {
    pub name: &'static str,
    pub path: &'static str,
    pub file: &'static str,
    pub line: u32,
    pub requires: Vec<(&'static str, &'static str)>,
    pub ensures: Vec<(&'static str, &'static str)>,
    pub may_panic: Option<&'static str>,
    pub unwind: u32,
    pub timeout: u32,
    /// Runs the function with these inputs, or describes them.
    pub run: fn(Option<&Json>) -> Result<Reply, String>,
}

pub enum Reply {
    /// Each input's name and range.
    Inputs(Vec<(&'static str, String)>),
    /// The contract says nothing about these inputs.
    NotAllowed,
    Returned { returned: String, rules: Vec<(&'static str, bool)> },
    Panicked(String),
}

thread_local!(static PANIC: RefCell<String> = const { RefCell::new(String::new()) });

/// Runs `f`, or says how it panicked.
pub fn fails<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|_| PANIC.take())
}

/// The result of one more call with the same inputs, for the next rule. crates/backend-kani knows the first words of the error.
pub fn again<R>(result: Result<(R, String), String>, before: &str) -> Result<R, String> {
    match result {
        Ok((r, returned)) if returned == before => Ok(r),
        _ => Err("not the same: the function does not always do the same with the same input. It remembers something between calls, or is not deterministic".into()),
    }
}

/// A rule about the inputs. If it panics, the contract is wrong and not the function.
pub fn holds(name: &str, rule: impl FnOnce() -> bool) -> Result<bool, String> {
    fails(rule).map_err(|how| format!("the rule {name:?} about the inputs fails itself: {how}"))
}

impl Contract {
    fn id(&self) -> String {
        format!("{}#{}", self.file, self.name)
    }

    fn describe(&self) -> String {
        let Ok(Reply::Inputs(inputs)) = (self.run)(None) else { unreachable!("the macro does it") };
        let rules = |rs: &[(&str, &str)]| rs.iter().map(|(n, t)| format!(r#"{{"name":{},"text":{}}}"#, quote(n), quote(t))).collect::<Vec<_>>().join(",");
        let inputs = inputs.iter().map(|(n, d)| format!("[{},{d}]", quote(n))).collect::<Vec<_>>().join(",");
        format!(
            r#"{{"id":{},"label":{},"file":{},"line":{},"inputs":[{inputs}],"requires":[{}],"ensures":[{}],"may_fail":{},"path":{},"unwind":{},"timeout":{}}}"#,
            quote(&self.id()),
            quote(self.name),
            quote(self.file),
            self.line,
            rules(&self.requires),
            rules(&self.ensures),
            self.may_panic.map_or("null".into(), quote),
            quote(self.path),
            self.unwind,
            self.timeout,
        )
    }
}

fn answer(contracts: &[Contract], request: &Json) -> Result<String, String> {
    match request.get("op").as_str() {
        "describe" => {
            let all: Vec<String> = contracts.iter().map(Contract::describe).collect();
            Ok(format!(r#"{{"protocol":1,"language":"rust","contracts":[{}]}}"#, all.join(",")))
        }
        "call" => {
            let id = request.get("contract").as_str();
            let c = contracts.iter().find(|c| c.id() == id).ok_or_else(|| format!("there is no contract {id}"))?;
            Ok(match (c.run)(Some(request.get("inputs")))? {
                Reply::Inputs(_) => unreachable!("only without inputs"),
                Reply::NotAllowed => r#"{"allowed":false}"#.into(),
                Reply::Panicked(how) => format!(r#"{{"allowed":true,"threw":{},"may_fail":false}}"#, quote(&how)),
                Reply::Returned { returned, rules } => {
                    let rules: Vec<String> = rules.iter().map(|(n, ok)| format!("{}:{ok}", quote(n))).collect();
                    format!(r#"{{"allowed":true,"returned":{returned},"rules":{{{}}}}}"#, rules.join(","))
                }
            })
        }
        other => Err(format!("unknown request {other:?}")),
    }
}

/// Answers requests until the input ends. holdsup names two files for that, because the code under test may use standard input and output.
pub fn serve(contracts: &[Contract]) {
    set_hook(Box::new(|info| {
        let text = info.payload().downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| info.payload().downcast_ref::<String>().cloned());
        let place = info.location().map(|l| format!(" ({}:{})", l.file(), l.line())).unwrap_or_default();
        PANIC.set(format!("a panic: {}{place}", text.unwrap_or_else(|| "no message".into())));
    }));
    let name = |var: &str| std::env::var_os(var).expect("this program is only for holdsup to start");
    let requests = std::fs::File::open(name("HOLDSUP_REQUESTS")).expect("holdsup made it");
    let mut out = std::fs::OpenOptions::new().write(true).open(name("HOLDSUP_REPLIES")).expect("holdsup made it");
    for line in std::io::BufReader::new(requests).lines().map_while(Result::ok) {
        let reply = Json::read(&line).ok_or("not a request".to_owned()).and_then(|r| answer(contracts, &r));
        let reply = reply.unwrap_or_else(|e| format!(r#"{{"error":{}}}"#, quote(&e)));
        writeln!(out, "{reply}").expect("holdsup is listening");
    }
}

/// What a function returned, as JSON for people to read. Types that have no form in the protocol are shown as `{:?}` shows them.
pub struct Text<'a, T>(pub &'a T);

/// The better of the two. Rust prefers it, because it takes one `&` less.
pub trait TextOfValue {
    fn json(&self) -> String;
}
pub trait TextOfDebug {
    fn json(&self) -> String;
}
impl<T: Value> TextOfValue for Text<'_, T> {
    fn json(&self) -> String {
        self.0.json()
    }
}
impl<T: Debug> TextOfDebug for &Text<'_, T> {
    fn json(&self) -> String {
        quote(&format!("{:?}", self.0))
    }
}

pub trait Value {
    fn json(&self) -> String;
}
macro_rules! integers {
    ($($t:ident)*) => {$(
        impl Value for $t {
            fn json(&self) -> String {
                // JSON readers may keep numbers as doubles.
                let exact = i64::try_from(*self).is_ok_and(|n| n.unsigned_abs() <= 1 << 53);
                if exact { self.to_string() } else { format!("\"{self}\"") }
            }
        }
    )*};
}
integers!(i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize);
impl Value for f64 {
    fn json(&self) -> String {
        match *self {
            x if x.is_nan() => "\"NaN\"".into(),
            x if x.is_infinite() => (if x > 0.0 { "\"Infinity\"" } else { "\"-Infinity\"" }).into(),
            x if x == 0.0 && x.is_sign_negative() => "\"-0\"".into(),
            x => format!("{x:?}"),
        }
    }
}
impl Value for f32 {
    fn json(&self) -> String {
        f64::from(*self).json()
    }
}
impl Value for bool {
    fn json(&self) -> String {
        self.to_string()
    }
}
impl Value for () {
    fn json(&self) -> String {
        "null".into()
    }
}
impl Value for String {
    fn json(&self) -> String {
        quote(self)
    }
}
impl<T: Value> Value for Option<T> {
    fn json(&self) -> String {
        self.as_ref().map_or("null".into(), T::json)
    }
}
impl<T: Value> Value for Vec<T> {
    fn json(&self) -> String {
        format!("[{}]", self.iter().map(T::json).collect::<Vec<_>>().join(","))
    }
}
impl<T: Value, const N: usize> Value for [T; N] {
    fn json(&self) -> String {
        format!("[{}]", self.iter().map(T::json).collect::<Vec<_>>().join(","))
    }
}
impl<A: Value, B: Value> Value for (A, B) {
    fn json(&self) -> String {
        format!("[{},{}]", self.0.json(), self.1.json())
    }
}
