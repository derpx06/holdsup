//! Reports as text for people.

use engine::texts::{in_line, lines};
use engine::{Report, Verdict};
use serde_json::Value as Json;
use std::fmt::Write;
use std::io::IsTerminal;

#[derive(Clone, Copy)]
pub struct Style {
    pub color: bool,
}

impl Style {
    pub fn detect() -> Self {
        Self { color: std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none() && sys::colors() }
    }
    fn paint(self, code: &str, s: &str) -> String {
        if self.color { format!("\x1b[{code}m{s}\x1b[0m") } else { s.to_owned() }
    }
    pub fn bold(self, s: &str) -> String {
        self.paint("1", s)
    }
    pub fn dim(self, s: &str) -> String {
        self.paint("2", s)
    }
    pub fn verdict(self, v: Verdict, s: &str) -> String {
        self.paint(
            match v {
                Verdict::Proven => "32",
                Verdict::Broken | Verdict::Error | Verdict::Vacuous => "31;1",
                _ => "33",
            },
            s,
        )
    }
}

fn mark(v: Verdict) -> &'static str {
    match v {
        Verdict::Proven => "✓",
        Verdict::Broken | Verdict::Error | Verdict::Vacuous => "✗",
        Verdict::Bounded | Verdict::Tested => "~",
        Verdict::Unknown => "?",
    }
}

pub fn value(j: &Json) -> String {
    match j {
        Json::Object(o) => format!("{{{}}}", o.iter().map(|(k, v)| format!("{k}: {}", value(v))).collect::<Vec<_>>().join(", ")),
        Json::Array(xs) => format!("[{}]", xs.iter().map(value).collect::<Vec<_>>().join(", ")),
        // `undefined`, `None` or `nil`: each language has its own word, some have two, and all of them are sent like this.
        Json::Null => "nothing".into(),
        // Numbers that JSON can't hold are sent as text.
        Json::String(s) if ["NaN", "Infinity", "-Infinity", "-0"].contains(&s.as_str()) => s.clone(),
        Json::String(s) => engine::check::shown(s),
        other => other.to_string(),
    }
}

/// `f(price: 0, off: 1) returned -1`
pub fn what_happened(r: &Report) -> Option<String> {
    let input = r.readable.as_ref().or(r.input.as_ref())?.as_object()?;
    let args = input.iter().map(|(k, v)| format!("{k}: {}", value(v))).collect::<Vec<_>>().join(", ");
    let end = match (&r.failure, &r.actual) {
        (Some(f), _) => format!("failed with {f}"),
        (None, Some(a)) => format!("returned {}", value(a)),
        _ => "failed".into(),
    };
    Some(format!("{}({args}) {end}", r.function))
}

/// One result as plain text, for a test that fails or passes with it.
pub fn message(r: &Report) -> String {
    let at = format!("{}:{}", in_line(&r.file), r.line);
    match (what_happened(r), r.verdict) {
        (Some(w), _) => format!("BROKEN: {}\n  expected {}\n  {at}, confirmed by running your code", lines(&w), lines(&r.expected)),
        (None, Verdict::Proven) => format!("PROVEN, assuming {}", lines(&r.assumptions.join("; "))),
        (None, v) => format!("{}: {}\n  {at}", v.name(), lines(r.reason.as_deref().unwrap_or(""))),
    }
}

pub fn reports(rs: &[Report], st: Style) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < rs.len() {
        let n = rs[i..].iter().take_while(|r| r.contract == rs[i].contract).count();
        contract(&rs[i..i + n], st, &mut out);
        i += n;
    }
    out
}

fn contract(rs: &[Report], st: Style, out: &mut String) {
    let file = rs[0].contract.split('#').next().unwrap_or("");
    let _ = writeln!(out, "{}  {}", st.bold(&in_line(&rs[0].function)), st.dim(&in_line(file)));
    // One reason that stops the whole contract is said once.
    let same = rs.iter().all(|r| r.verdict == rs[0].verdict && r.reason == rs[0].reason && r.reason.is_some() && r.input.is_none());
    if same {
        let r = &rs[0];
        let _ = writeln!(out, "  {} {}", st.verdict(r.verdict, &format!("{} {}", mark(r.verdict), r.verdict.name())), lines(r.reason.as_deref().unwrap_or("")));
        let _ = writeln!(out, "      {}\n", st.dim(&format!("{}:{}", in_line(&r.file), r.line)));
        return;
    }
    for r in rs {
        let _ = writeln!(out, "  {} {}", st.verdict(r.verdict, &format!("{} {:<7}", mark(r.verdict), r.verdict.name())), in_line(&r.rule));
        if let Some(w) = what_happened(r) {
            let _ = writeln!(out, "      {}", lines(&w));
            let _ = writeln!(out, "      {} {}", st.dim("expected"), lines(&r.expected));
            let _ = writeln!(out, "      {}", st.dim(&format!("{}:{}, confirmed by running your code", in_line(&r.file), r.line)));
        } else if r.verdict != Verdict::Proven {
            let _ = writeln!(out, "      {}", lines(r.reason.as_deref().unwrap_or("")));
            if r.verdict == Verdict::Unknown {
                let _ = writeln!(out, "      {}", st.dim(&format!("{}:{}", in_line(&r.file), r.line)));
            }
        }
    }
    let mut given: Vec<&String> = rs.iter().filter(|r| matches!(r.verdict, Verdict::Proven | Verdict::Bounded)).flat_map(|r| &r.assumptions).collect();
    given.dedup();
    given.sort();
    given.dedup();
    for (i, a) in given.iter().enumerate() {
        let _ = writeln!(out, "  {}", st.dim(&format!("{} {}", if i == 0 { "assuming" } else { "        " }, lines(a))));
    }
    out.push('\n');
}

pub fn summary(rs: &[Report], errors: usize, seconds: f64, st: Style) -> String {
    use Verdict::*;
    let mut parts = Vec::new();
    for v in [Broken, Error, Vacuous, Unknown, Bounded, Tested, Proven] {
        let n = rs.iter().filter(|r| r.verdict == v).count() + if v == Error { errors } else { 0 };
        if n > 0 {
            parts.push(st.verdict(v, &format!("{n} {}", v.name().to_lowercase())));
        }
    }
    format!("{}  {}", parts.join(", "), st.dim(&format!("in {seconds:.1}s")))
}
