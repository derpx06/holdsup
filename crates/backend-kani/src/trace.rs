//! What a function does, step by step, in words that two versions of the compiler agree on.
//!
//! The names of variables without a name are replaced by what is in them, so `a - b` reads `Sub(arg_1, arg_2)` however the compiler gets
//! there. Then the function is followed from its start, always the same branch first. Over 13,000 functions of 59 published crates read the
//! same in Rust 1.93 and in Kani's version. The few things that these two write down differently are listed in `tidy`, `described` and
//! `steps`.

use crate::mir::{closes, parameters, same_names, without_places};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

struct Function<'a> {
    blocks: HashMap<usize, Vec<String>>,
    /// The user's names for variables.
    names: HashMap<&'a str, &'a str>,
    parameters: Vec<&'a str>,
    /// Everything that is stored in a variable as a whole.
    values: HashMap<String, Vec<String>>,
    /// Variables that can have more than one value. When these are read counts too.
    change: HashSet<String>,
    /// What stands for a variable.
    known: RefCell<HashMap<String, String>>,
}

/// `lines` is everything between the head of a function and its end. `statics` are the names of memory such as `alloc4`.
pub fn steps(head: &str, lines: &[&str], statics: &HashMap<&str, &str>) -> Vec<String> {
    let mut f = Function { blocks: HashMap::new(), names: HashMap::new(), parameters: if head.starts_with("fn ") { parameters(head).into_keys().collect() } else { vec![] }, values: HashMap::new(), change: HashSet::new(), known: RefCell::default() };
    let mut now = None;
    for l in lines.iter().map(|l| l.trim_start()) {
        if let Some(n) = l.strip_prefix("bb").and_then(|l| l.strip_suffix(" {")?.split(' ').next()?.trim_end_matches(':').parse().ok()) {
            f.blocks.insert(n, vec![]);
            now = Some(n);
        } else if l == "}" {
            now = None;
        } else if let Some(block) = now.and_then(|n| f.blocks.get_mut(&n)) {
            if !["Storage", "nop", "ConstEvalCounter", "Coverage"].iter().any(|p| l.starts_with(p)) {
                block.push(tidy(l, statics));
            }
        } else if let Some((name, v)) = l.strip_prefix("debug ").and_then(|l| l.strip_suffix(';')?.rsplit_once(" => ")).filter(|(name, v)| is_variable(v) && !name.starts_with("__")) {
            // Names that start with `__` are from macros. Only some versions write them down for derived code.
            f.names.insert(v, name);
        }
    }
    for (to, value) in f.blocks.values().flatten().filter_map(|l| l.split_once(" = ")).filter(|(to, _)| is_variable(to)) {
        f.values.entry(to.to_owned()).or_default().push(value.to_owned());
    }
    let first = |s: &str| s.split(|c: char| c != '_' && !c.is_alphanumeric()).find(|w| is_variable(w)).map(str::to_owned);
    for (to, value) in f.blocks.values().flatten().filter_map(|l| l.split_once(" = ")) {
        let is_again = !is_variable(to) || f.parameters.contains(&to) || f.values[to].len() > 1;
        f.change.extend(first(to).filter(|_| is_again));
        f.change.extend(["&mut ", "&raw mut "].iter().find_map(|p| first(value.strip_prefix(p)?)));
    }
    f.follow()
}

/// Whether this is `_12`.
fn is_variable(s: &str) -> bool {
    s.strip_prefix('_').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// `static(TABLE))` for `static(DefId(0:101 ~ shop[0a04]::TABLE))`.
pub fn without_ids(l: &str) -> String {
    let mut s = l.to_owned();
    while let Some(i) = s.find("DefId(") {
        let end = s[i..].find("]::").map_or(i + 6, |e| i + e + 3);
        s.replace_range(i..end, "");
    }
    s
}

/// Some letters are only written as `\u{ff9e}` in one of the two.
pub fn letters(mut s: String) -> String {
    while let Some(i) = s.find("\\u{") {
        let Some((n, c)) = s[i + 3..].find('}').and_then(|e| Some((e, char::from_u32(u32::from_str_radix(&s[i + 3..i + 3 + e], 16).ok()?)?))) else { break };
        s.replace_range(i..i + n + 4, &c.to_string());
    }
    s
}

/// One line of a function without what is different in every version.
fn tidy(l: &str, statics: &HashMap<&str, &str>) -> String {
    let mut s = without_ids(&same_names(&without_places(l)).replace("::Atomic::<", "::Atomic<"));
    // `{alloc4: &[u32; 3]}`
    let mut from = 0;
    while let Some(i) = s[from..].find("{alloc").map(|i| i + from + 1) {
        let end = s[i..].find(':').map_or(s.len(), |e| i + e);
        let name = statics.get(&s[i..end]).copied().unwrap_or("memory");
        s.replace_range(i..end, name);
        from = i;
    }
    s = letters(s);
    // What is in a `Box`.
    if let Some((before, t)) = s.split_once(".0: std::ptr::NonNull<").filter(|(b, _)| b.contains("std::ptr::Unique<")).and_then(|(b, r)| Some((b, r.split_once(") as *const ")?.1.strip_suffix(" (Transmute);")?))) {
        // One bracket belongs to the part that goes away.
        let at = before.rfind(" = ").map_or(0, |i| i + 3);
        let place = before[at..].trim_start_matches("copy ").trim_start_matches("move ").strip_prefix('(').map(str::to_owned);
        if let Some(p) = place {
            s = format!("{}copy {p} as *const {t} (BoxDerefTransmute);", &before[..at]);
        }
    }
    // `pin!`
    if let Some((before, value)) = s.split_once("std::pin::PinMacroHelper::<").and_then(|(b, r)| Some((b, r.split_once("> { value: ")?.1.strip_suffix(" };")?))) {
        s = format!("{before}{value};");
    }
    if let Some((before, rest)) = s.split_once("std::pin::pin_new_unchecked_in_helper::<") {
        s = format!("{before}std::pin::Pin::<&mut {}", rest.replacen(">(", ">::new_unchecked(", 1));
    }
    s
}

/// The end of a line that goes on somewhere else: `-> [return: bb1, unwind unreachable];`
fn split(l: &str) -> Option<(&str, &str)> {
    let i = l.rfind(" -> [").filter(|_| l.ends_with("];")).or_else(|| l.rfind(" -> unwind"))?;
    Some((&l[..i], &l[i + 4..]))
}

/// The block behind `name` in the end of a line.
fn target(end: &str, name: &str) -> Option<usize> {
    end.trim_matches(['[', ']', ';']).split(", ").find_map(|t| t.strip_prefix(name)?.strip_prefix(": bb")?.parse().ok())
}

/// Whether this value is the new memory for `vec![...]`.
fn is_new_box(s: &str) -> bool {
    s.contains("std::exchange_malloc(") || s.contains("::new_uninit()")
}

/// Whether this call makes a list of that memory.
fn makes_vec(s: &str) -> bool {
    let name = &s[..s.find('(').unwrap_or(s.len())];
    is_new_box(s) && (name.ends_with("::into_vec::<std::Global>") || name.starts_with("std::box_assume_init_into_vec_unsafe::<"))
}

/// Without the modules of the standard library, because things move there: `std::collections::Bound` is `std::ops::Bound` now.
fn without_modules(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find("std::") {
        let mut is_module = !rest[..i].ends_with(|c: char| c == '_' || c == ':' || c.is_alphanumeric());
        out += &rest[..i + 5];
        rest = &rest[i + 5..];
        while is_module {
            let n = rest.find(|c: char| !(c == '_' || c.is_ascii_digit() || c.is_ascii_lowercase())).unwrap_or(rest.len());
            match rest[n..].strip_prefix("::") {
                Some(r) if n > 0 && (r.starts_with("<impl ") || r.starts_with(|c: char| c == '_' || c.is_alphabetic())) => rest = r,
                _ => is_module = false,
            }
        }
        // `std::<impl u32>::pow`
        if let Some(e) = rest.strip_prefix("<impl ").and_then(|_| closes(rest, '<', '>')) {
            out.truncate(out.len() - 5);
            out += &without_modules(&rest[6..e]);
            rest = &rest[e + 1..];
        }
    }
    out + rest
}

/// `&(*x)` is `x`, and one version writes down more of them. The same goes for `*&x`.
fn without_borrows(s: String) -> String {
    let mut s = s;
    for (before, open) in [("&(*", 1), ("&mut (*", 5), ("(*&", 0)] {
        let mut from = 0;
        while let Some(i) = s[from..].find(before).map(|i| i + from) {
            match closes(&s[i + open..], '(', ')').map(|e| i + open + e) {
                Some(e) => {
                    s.remove(e);
                    s.replace_range(i..i + before.len(), "");
                    from = i;
                }
                None => from = i + before.len(),
            }
        }
    }
    s
}

impl Function<'_> {
    /// Whether nothing but the place where it is used shows this variable.
    fn is_hidden(&self, v: &str) -> bool {
        is_variable(v) && v != "_0" && !self.names.contains_key(v) && !self.parameters.contains(&v) && self.values.get(v).is_some_and(|v| v.len() == 1)
    }

    fn name(&self, v: &str) -> String {
        if v == "_0" {
            return "result".into();
        } else if self.parameters.contains(&v) {
            return format!("arg{v}");
        } else if let Some(n) = self.names.get(v) {
            return (*n).to_owned();
        } else if let Some(k) = self.known.borrow().get(v) {
            return k.clone();
        } else if !self.is_hidden(v) {
            return "something".into();
        }
        // A loop can use its own result.
        self.known.borrow_mut().insert(v.to_owned(), "itself".into());
        let value = &self.values[v][0];
        let mut d = self.described(split(value).map_or(value.trim_end_matches(';'), |s| s.0));
        if d.len() > 2000 {
            let mut h = DefaultHasher::new();
            d.hash(&mut h);
            d = format!("{}...{:x}", d.chars().take(100).collect::<String>(), h.finish());
        }
        self.known.borrow_mut().insert(v.to_owned(), d.clone());
        d
    }

    /// Part of a line with the values of all variables in it.
    fn described(&self, s: &str) -> String {
        let mut out = String::new();
        let mut rest = s;
        let mut quote = false;
        while let Some(c) = rest.chars().next() {
            let end = rest.find(|c: char| c != '_' && !c.is_alphanumeric()).unwrap_or(rest.len()).max(c.len_utf8());
            let word = &rest[..end];
            rest = &rest[end..];
            if !quote && c == '\'' && rest.starts_with("\"'") {
                // The letter `"`.
                out += "'\"'";
                rest = &rest[2..];
            } else if quote || c == '"' {
                out += word;
                // Until the quote that no `\` belongs to.
                if quote && c == '\\' && !rest.is_empty() {
                    let n = rest.chars().next().map_or(0, char::len_utf8);
                    out += &rest[..n];
                    rest = &rest[n..];
                } else if c == '"' {
                    quote = !quote;
                }
            } else if (word == "copy" || word == "move") && rest.starts_with(' ') {
                rest = &rest[1..];
            } else if is_variable(word) {
                out += &self.name(word);
            } else {
                out += word;
            }
        }
        let s = without_modules(&without_borrows(out));
        if makes_vec(&s) { "vec!".into() } else { s }
    }

    /// Whether this value needs a variable that can change. Which variant an `enum` has is only written down where it is used, see `behind`.
    fn reads(&self, value: &str) -> bool {
        !value.starts_with("discriminant(") && value.split(|c: char| c != '_' && !c.is_alphanumeric()).any(|w| self.change.contains(w) && !self.is_hidden(w))
    }

    /// The lines of a block that do something themselves.
    fn lines(&self, b: usize) -> impl Iterator<Item = &String> {
        self.blocks.get(&b).into_iter().flatten().filter(|l| self.only_keeps(l).is_none())
    }

    /// The value, if this line only gives it a name of the compiler's own.
    fn only_keeps<'l>(&self, l: &'l str) -> Option<&'l str> {
        l.split_once(" = ").filter(|(to, v)| split(l).is_none() && (*v == "const ();" || self.is_hidden(to))).map(|(_, v)| v)
    }

    /// Skips blocks that only lead to another one, or drop something on the way. Whether something still has to be dropped is a variable of
    /// the compiler's own, and only one of the two versions makes one where it isn't needed.
    fn behind(&self, b: usize) -> usize {
        let mut b = b;
        for _ in 0..100 {
            let next = self.lines(b).next().and_then(|l| l.strip_prefix("goto -> bb").and_then(|n| n.strip_suffix(';')?.parse().ok()).or_else(|| target(split(l).filter(|s| s.0.starts_with("drop("))?.1, "return")));
            let Some(n) = next else { break };
            b = n;
        }
        b
    }

    /// Whether the compiler knows that no value leads here, such as the last arm for an `enum`.
    fn is_dead(&self, b: usize) -> bool {
        self.blocks.get(&b).is_some_and(|l| l.last().is_some_and(|l| l == "unreachable;") && !l.iter().any(|l| split(l).is_some()))
    }

    fn follow(&self) -> Vec<String> {
        enum Step {
            Does(String),
            /// Goes on where another way went before.
            To(usize),
        }
        let mut out: Vec<Step> = vec![];
        let mut started: HashMap<usize, usize> = HashMap::new();
        let mut todo = vec![0];
        while let Some(b) = todo.pop() {
            if started.contains_key(&b) {
                out.push(Step::To(b));
                continue;
            }
            started.insert(b, out.len());
            let mut does = |s: String| {
                // Kani leaves out what `println!` prints, see `tells` for the rest of it.
                let printed = ["std::_print(", "std::_eprint(", "std::Arguments::"].iter().any(|p| s.starts_with(p));
                if !printed && !(is_new_box(&s) && (s.starts_with("std::exchange_malloc(") || s.starts_with("std::Box::<"))) {
                    out.push(Step::Does(s));
                }
            };
            for l in self.blocks.get(&b).into_iter().flatten() {
                if let Some(value) = self.only_keeps(l) {
                    if self.reads(value) {
                        does(format!("reads {}", self.described(value.trim_end_matches(';'))));
                    }
                    continue;
                }
                if let Some(n) = l.strip_prefix("goto -> bb").and_then(|n| n.strip_suffix(';')?.parse().ok()) {
                    todo.push(n);
                    break;
                }
                let Some((what, end)) = split(l) else {
                    match l.split_once(" = ") {
                        Some((to, value)) => {
                            let (to, value) = (self.described(to), self.described(value.trim_end_matches(';')));
                            // The compiler's own variable in every `async fn`.
                            if to != value && to != "_task_context" {
                                does(format!("{} = {value}", if is_new_box(&to) { "vec!" } else { &to }));
                            }
                        }
                        None if l == "unreachable;" => {}
                        None => does(self.described(l)),
                    }
                    continue;
                };
                if let Some(of) = what.strip_prefix("switchInt(") {
                    let ways = end.trim_matches(['[', ']', ';']).split(", ").filter_map(|w| w.split_once(": bb")).filter_map(|(v, b)| Some((v, b.parse::<usize>().ok()?)));
                    let ways: Vec<(&str, usize)> = ways.filter(|w| !self.is_dead(w.1)).collect();
                    let first = ways.first().map(|w| self.behind(w.1));
                    if ways.iter().all(|w| Some(self.behind(w.1)) == first) {
                        todo.extend(first);
                    } else {
                        let mut values: Vec<&str> = ways.iter().map(|w| w.0).collect();
                        *values.last_mut().expect("at least two") = "otherwise";
                        does(format!("switch {} {values:?}", self.described(of.strip_suffix(')').unwrap_or(of))));
                        todo.extend(ways.iter().rev().map(|w| w.1));
                    }
                    break;
                }
                match what.split_once(" = ").filter(|(to, _)| to.starts_with(['_', '('])) {
                    Some((to, value)) => {
                        let value = self.described(value);
                        does(value.clone());
                        if !self.is_hidden(to) {
                            does(format!("{} = {value}", self.described(to)));
                        }
                    }
                    None => does(self.described(what)),
                }
                todo.extend(target(end, "return").or_else(|| target(end, "success")));
                break;
            }
        }
        out.into_iter().map(|s| match s { Step::Does(s) => s, Step::To(b) => format!("goes on at step {}", started[&b]) }).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A newer compiler writes a derived `==` without the variables that the older one names.
    #[test]
    fn names_of_derived_code() {
        let head = "fn eq(_1: &Size, _2: &Size) -> bool {";
        let body = ["bb0: {", "_3 = discriminant((*_1));", "_4 = discriminant((*_2));", "_0 = Eq(copy _3, copy _4);", "return;", "}"];
        let named: Vec<&str> = ["debug __self_discr => _3;", "debug __arg1_discr => _4;"].into_iter().chain(body).collect();
        assert_eq!(steps(head, &named, &HashMap::new()), steps(head, &body, &HashMap::new()));
    }
}
