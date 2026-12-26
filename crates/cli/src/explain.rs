//! `holdsup explain`: what a result means and what to do about it, for someone who has never used a tool like this.

use crate::show::{Style, what_happened};
use engine::texts::{in_line, lines};
use engine::{Report, Verdict};

pub fn text(r: &Report, st: Style) -> String {
    let mut out = format!("{} {}: \"{}\"\n\n", st.verdict(r.verdict, r.verdict.name()), st.bold(&in_line(&r.function)), in_line(&r.rule));
    let mut say = |s: &str| {
        out.push_str(s);
        out.push_str("\n\n");
    };
    let reason = lines(r.reason.as_deref().unwrap_or(""));
    match r.verdict {
        Verdict::Proven => {
            say("This rule holds for every input that the contract allows. holdsup did not just try examples: it looked at all of them at once, and also ran your real function to see that it behaves as expected.");
            say("What this does not cover: inputs outside the contract, and anything the contract doesn't ask for. `holdsup strength` shows which mistakes the contract would miss.");
        }
        Verdict::Broken => {
            say("There is an input that the contract allows and for which this rule is wrong. holdsup ran your real function with it, so this is not a guess.");
            if let Some(w) = what_happened(r) {
                say(&format!("  {}\n  expected: {}", lines(&w), lines(&r.expected)));
            }
            say("What to do: if the function should handle this input, fix the function. If nobody can ever pass this input, narrow `inputs` or add a `requires` rule, and make sure that callers really respect it. Don't loosen the rule only to get a pass.");
        }
        Verdict::Vacuous => {
            say("There is no case that this rule could be about, so it can't be wrong, but it says nothing either. This counts as a failure.");
            say(&format!("Why: {reason}"));
            say("What to do: look for `inputs` and `requires` rules that contradict each other, or for a function that fails for every input that the contract allows.");
        }
        Verdict::Bounded => {
            say("No input breaks this rule as far as holdsup looked, but it did not look at everything. A longer loop or a larger list could still break it.");
            say(&format!("How far: {reason}"));
            say("What to do: raise `unroll`, or limit the size of the inputs, until every loop is covered.");
        }
        Verdict::Tested => {
            say("holdsup ran the function on many inputs, and the rule held each time. That is a test and not a proof: an input that was not tried could still break it.");
            say(&format!("How much: {reason}"));
        }
        Verdict::Unknown => {
            say("holdsup can't tell whether this rule holds. It says so instead of guessing. Nothing is known to be wrong with your code.");
            say(&format!("Why: {reason}"));
            say("What to do: if the reason names a line that holdsup can't read, move the part you want to prove into a function without it. If it ran out of time, make the ranges smaller or raise `--timeout`.");
        }
        Verdict::Error => {
            say("The check itself did not work, so this says nothing about your code.");
            say(&format!("Why: {reason}"));
            say("What to do: run `holdsup doctor`.");
        }
    }
    if !r.assumptions.is_empty() {
        say(&format!("It takes for granted:\n  - {}", r.assumptions.iter().map(|a| lines(a)).collect::<Vec<_>>().join("\n  - ")));
    }
    out.push_str(&st.dim(&format!("{}:{}  {}\n", in_line(&r.file), r.line, in_line(&r.id))));
    out
}
