//! What a check found, and how it is written as JSON. The JSON is versioned and other tools rely on it.

use serde_json::{Map, Value as Json, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Proven,
    Bounded,
    Tested,
    Broken,
    Unknown,
    Vacuous,
    Error,
}

impl Verdict {
    pub fn name(self) -> &'static str {
        match self {
            Verdict::Proven => "PROVEN",
            Verdict::Bounded => "BOUNDED",
            Verdict::Tested => "TESTED",
            Verdict::Broken => "BROKEN",
            Verdict::Unknown => "UNKNOWN",
            Verdict::Vacuous => "VACUOUS",
            Verdict::Error => "ERROR",
        }
    }
    pub fn exit_code(self) -> i32 {
        match self {
            Verdict::Proven => 0,
            Verdict::Broken | Verdict::Vacuous => 1,
            Verdict::Bounded | Verdict::Tested | Verdict::Unknown => 2,
            Verdict::Error => 3,
        }
    }
}

/// The exit code for a whole run: the first of 3, 1, 2, 0 that applies.
pub fn exit_code(verdicts: impl IntoIterator<Item = Verdict>) -> i32 {
    let codes: Vec<i32> = verdicts.into_iter().map(Verdict::exit_code).collect();
    [3, 1, 2].into_iter().find(|c| codes.contains(c)).unwrap_or(0)
}

#[derive(Clone, Debug)]
pub struct Report {
    /// `file#function/rule-slug`
    pub id: String,
    pub contract: String,
    pub function: String,
    pub rule: String,
    pub expected: String,
    pub verdict: Verdict,
    pub file: String,
    pub line: u32,
    /// Inputs by name.
    pub input: Option<Json>,
    /// The same for messages, where the numbers of a text are the text, in quotes.
    pub readable: Option<Json>,
    /// What the function returned, if it did.
    pub actual: Option<Json>,
    /// How it failed, if it did.
    pub failure: Option<String>,
    /// The failing input was confirmed by running the real function.
    pub replayed: bool,
    /// Why the verdict isn't `PROVEN`, in plain words.
    pub reason: Option<String>,
    pub assumptions: Vec<String>,
    pub time_ms: u64,
    /// Details for a bug report when holdsup's model and the real program disagree.
    pub tool_bug: Option<Json>,
}

impl Report {
    pub fn to_json(&self) -> Json {
        let mut o = Map::new();
        o.insert("schema".into(), json!(1));
        o.insert("id".into(), json!(self.id));
        o.insert("function".into(), json!(self.function));
        o.insert("rule".into(), json!(self.rule));
        o.insert("verdict".into(), json!(self.verdict.name()));
        o.insert("location".into(), json!({"file": self.file, "line": self.line}));
        o.insert("expected".into(), json!(self.expected));
        if let Some(i) = &self.input {
            o.insert("input".into(), i.clone());
        }
        if let Some(a) = &self.actual {
            o.insert("actual".into(), a.clone());
        }
        if let Some(f) = &self.failure {
            o.insert("failure".into(), json!(f));
        }
        o.insert("replayed".into(), json!(self.replayed));
        if let Some(r) = &self.reason {
            o.insert("reason".into(), json!(r));
        }
        if let Some(b) = &self.tool_bug {
            o.insert("tool_bug".into(), b.clone());
        }
        o.insert("assumptions".into(), json!(self.assumptions));
        o.insert("time_ms".into(), json!(self.time_ms));
        Json::Object(o)
    }
}

/// Text that is safe in an id: lower-case words joined by `-`.
pub fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_owned()
}

/// The last part of the id of each rule of one contract. Different names can have the same slug, such as `n >= 0` and `n <= 0`. Which of
/// them gets which number depends on their names only: if the order in the file decided, two rules could trade their approved verdicts.
pub fn rule_ids<'a>(names: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let names: Vec<&str> = names.into_iter().collect();
    let mut order: Vec<usize> = (0..names.len()).collect();
    order.sort_by_key(|&i| (names[i] != "never fails", names[i]));
    let mut seen = std::collections::BTreeMap::new();
    let mut out = vec![String::new(); names.len()];
    for i in order {
        let s = slug(names[i]);
        let n = seen.entry(s.clone()).and_modify(|n| *n += 1).or_insert(1);
        out[i] = if *n == 1 { s } else { format!("{s}.{n}") };
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exit_codes_rank_by_severity() {
        use Verdict::*;
        assert_eq!(exit_code([Proven, Proven]), 0);
        assert_eq!(exit_code([Proven, Unknown]), 2);
        assert_eq!(exit_code([Unknown, Broken, Proven]), 1);
        assert_eq!(exit_code([Broken, Error]), 3);
        assert_eq!(exit_code([Tested, Vacuous]), 1);
        assert_eq!(slug("Never above the original price!"), "never-above-the-original-price");
        assert_eq!(rule_ids(["n >= 0", "n <= 0", "other", "n 0 2", "n = 0"]), ["n-0.3", "n-0", "other", "n-0-2", "n-0.2"]);
        // The order in the file doesn't matter, or two rules could trade what a person approved for each of them.
        assert_eq!(rule_ids(["n = 0", "n <= 0", "n >= 0"]), ["n-0.2", "n-0", "n-0.3"]);
        // The one that every contract has stays the first.
        assert_eq!(rule_ids(["never fails", "Never fails", "never fails"]), ["never-fails", "never-fails.3", "never-fails.2"]);
    }
}
