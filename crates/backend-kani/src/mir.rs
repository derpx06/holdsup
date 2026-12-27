//! Reads the compiler's own notation of a program, MIR, where all macros, methods and types are resolved.

use crate::trace;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

/// Crates whose functions the compiler brings along.
pub const OWN: &[&str] = &["std", "core", "alloc", "kani", "holdsup"];

/// Tells the functions of these crates from the user's.
#[derive(Clone, Copy)]
struct Own<'a> {
    crates: &'a [&'a str],
    /// `alloc::Width` if the user's crate has a module `alloc` with a `Width`, or `alloc` if nobody knows what is in there.
    taken: &'a [String],
}

const ALL: Own = Own { crates: OWN, taken: &[] };

impl Own<'_> {
    fn has(&self, path: &str) -> bool {
        let mut parts = path.split(|c: char| c != '_' && c != ':' && !c.is_alphanumeric()).next().unwrap_or("").split("::");
        let (first, second) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
        self.crates.contains(&first) && !self.taken.iter().any(|t| t == first || t.split_once("::") == Some((first, second)))
    }
}

pub fn words(l: &str) -> impl Iterator<Item = &str> {
    l.split(|c: char| c != '_' && !c.is_alphanumeric()).filter(|w| !w.is_empty())
}

/// The text before the bracket that closes `s`, which ends with `)` or `>`.
fn before_last(s: &str, open: char, close: char) -> Option<&str> {
    let mut depth = 0;
    for (i, c) in s.char_indices().rev() {
        // Not the arrow in `fn() -> u8`.
        if c == close && !(c == '>' && s[..i].ends_with(['-', '='])) {
            depth += 1;
        } else if c == open {
            depth -= 1;
        }
        if depth == 0 {
            return Some(&s[..i]);
        }
    }
    None
}

/// Where the bracket that opens `s` closes.
pub fn closes(s: &str, open: char, close: char) -> Option<usize> {
    let mut depth = 0;
    s.char_indices().find(|(i, c)| {
        if *c == open {
            depth += 1;
        } else if *c == close && !(close == '>' && s[..*i].ends_with(['-', '='])) {
            depth -= 1;
        }
        depth == 0
    }).map(|(i, _)| i)
}

/// The function in `_1 = name(arguments) -> [return: bb1]`, and its arguments.
fn call(line: &str) -> Option<(&str, &str)> {
    let value = line.split_once(" = ").filter(|(p, _)| p.starts_with(['_', '('])).map_or(line, |v| v.1);
    let end = value.rfind(" -> [").or_else(|| value.rfind(" -> unwind"))?;
    let value = value[..end].trim_end();
    let name = value.ends_with(')').then(|| before_last(value, '(', ')'))??;
    (!name.is_empty() && !["assert", "drop", "switchInt", "move", "copy"].contains(&name.split([' ', '(']).next()?)).then(|| (name, &value[name.len()..]))
}

// ---------------------------------------------------------------------------------------------------------------------------------------
// Whether two compilers made the same of a crate.

/// What a function does, as far as different versions of the compiler say it in the same words: which functions from outside of the
/// standard library it calls, its constants, its types and how it calculates.
type Facts = BTreeMap<String, usize>;

/// All functions, constants and statics of a crate, by name.
struct Items<'a> {
    all: BTreeMap<String, Item<'a>>,
    /// `TABLE` for `alloc4`.
    statics: HashMap<&'a str, &'a str>,
}

/// A macro can make several with the same name.
#[derive(Default)]
struct Item<'a> {
    facts: Facts,
    /// The first line of each, and the others.
    bodies: Vec<(&'a str, Vec<&'a str>)>,
    /// A `const fn`. The compiler can call it too, and then the program only has the result.
    is_const: bool,
}

impl Items<'_> {
    /// `a::f` for `const a::f::promoted`, which only matters to a program that has `f`. Everything else that starts with `const ` can have
    /// left its value anywhere, and so can a `const fn`: `const fn a::f`.
    fn matters(&self, name: &str) -> String {
        let plain = name.trim_start_matches("const ");
        let function = plain.trim_end_matches("::promoted");
        match self.all.get(function) {
            Some(f) if f.is_const => format!("const fn {function}"),
            Some(_) => plain.to_owned(),
            None => name.to_owned(),
        }
    }
}

/// Two versions of Rust translate a loop or `vec!` differently, but not `x.width()` or `7`.
/// Returns the functions that differ, each with one difference, and constants as `const NAME`. `real` is from the user's compiler, `kani` from
/// Kani's. `contract` says which contract a function belongs to, if any. Those are different, but have to call the same functions.
/// `dir` is where the compiler was started.
pub fn differences(real: &str, kani: &str, dir: &Path, taken: &[String], contract: &dyn Fn(&str) -> Option<String>) -> Vec<(String, String)> {
    // The user's compiler knows nothing of Kani.
    let without: Vec<&str> = OWN.iter().filter(|o| **o != "kani").copied().collect();
    let (a, b) = (items(real, Own { crates: &without, taken }, Some(dir)), items(kani, Own { crates: OWN, taken }, Some(dir)));
    let calls = |all: &Items| {
        let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (name, Item { facts, .. }) in &all.all {
            if let Some(c) = contract(name.trim_start_matches("const ")) {
                // What the contract itself consists of is in here too.
                let inside = |f: &str| f.split_once('`').is_some_and(|(_, p)| contract(p).as_ref() == Some(&c));
                let foreign: Vec<String> = facts.keys().filter(|f| is_foreign(f, taken) && !inside(f)).cloned().collect();
                out.entry(c).or_default().extend(foreign);
            }
        }
        out
    };
    let (x, mut y) = (calls(&a), calls(&b));
    // These are in every proof, and look like the user's own if there is a module `kani`.
    let of_macro = |f: &String| ["any", "assume", "assert", "cover"].iter().any(|m| f.strip_prefix("a call of `kani::").and_then(|f| f.strip_prefix(m)).is_some_and(|r| r == "`" || r.starts_with("::<")));
    y.values_mut().for_each(|calls| calls.retain(|f| !of_macro(f)));
    let mut out = compare(&a, &b, &|n| contract(n).is_some(), false);
    for name in x.keys().chain(y.keys()).collect::<BTreeSet<_>>() {
        let of = |all: &BTreeMap<String, BTreeSet<String>>| all.get(name).cloned().unwrap_or_default();
        if let Some(d) = of(&x).symmetric_difference(&of(&y)).next() {
            out.push((name.clone(), format!("only one of the two has {d}")));
        }
    }
    out
}

/// What is different in another build of the same crate with the same compiler.
pub fn changes(real: &str, other: &str, taken: &[String], skip: &dyn Fn(&str) -> bool) -> Vec<(String, String)> {
    let own = Own { crates: OWN, taken };
    compare(&items(real, own, None), &items(other, own, None), skip, true)
}

/// The functions that use something from another crate with one of these names. The compiler writes `rates::cut` for what stands behind
/// `pub use quick::cut;` in `rates`, and also if that is `exact::cut` in another build.
pub fn mentions(mir: &str, names: &BTreeSet<String>, skip: &dyn Fn(&str) -> bool) -> Vec<(String, String)> {
    let items = items(mir, ALL, None);
    let named = |l: &str| l.match_indices("::").find_map(|(i, _)| {
        let from = l[..i].rfind(|c: char| c != '_' && c != ':' && !c.is_alphanumeric()).map_or(0, |i| i + 1);
        let word = words(&l[i..]).next().filter(|w| l[i + 2..].starts_with(w) && names.contains(*w))?;
        (!ALL.has(&l[from..])).then(|| word.to_owned())
    });
    let of = |i: &Item| i.bodies.iter().flat_map(|(head, lines)| std::iter::once(head).chain(lines)).filter(|l| !l.trim_start().starts_with("debug ")).find_map(|l| named(l));
    items.all.iter().filter(|(name, _)| !skip(name.trim_start_matches("const "))).filter_map(|(name, i)| Some((items.matters(name), format!("`{}` is something else there", of(i)?)))).collect()
}

/// Leaves out the constants that only the other build has, because nothing uses them. `added` has the names of the ones that an `impl` has that
/// is there in both: they can take the place of what a trait says.
pub fn without_new(real: &str, added: &BTreeSet<String>, all: Vec<(String, String)>) -> Vec<(String, String)> {
    let known = items(real, ALL, None).all;
    let is_new = |n: &str| n.starts_with("const ") && !known.contains_key(n.trim_start_matches("const fn ")) && !(n.contains("<impl ") && added.contains(n.rsplit("::").next().unwrap_or("")));
    all.into_iter().filter(|(n, _)| !is_new(n)).collect()
}

fn compare(a: &Items, b: &Items, skip: &dyn Fn(&str) -> bool, same_compiler: bool) -> Vec<(String, String)> {
    let mut out = vec![];
    for name in a.all.keys().chain(b.all.keys()).collect::<BTreeSet<_>>() {
        if skip(name.trim_start_matches("const ")) {
            continue;
        }
        let matters = || Some(a.matters(name)).filter(|m| m != name).unwrap_or_else(|| b.matters(name));
        match (a.all.get(name), b.all.get(name)) {
            (Some(x), Some(y)) => {
                // Variables that only one of the two has are from macros of the standard library, such as `pin!`, or the compiler's own.
                let variable = |k: &str| k.strip_prefix("the type `").and_then(|k| Some(k.rsplit_once("` of `")?.1.to_owned()));
                let only_here = |k: &str, y: &Facts| variable(k).is_some_and(|v| !y.keys().any(|k| variable(k).is_some_and(|o| o == v)));
                let more = |x: &Facts, y: &Facts| x.iter().find(|(k, n)| y.get(*k).unwrap_or(&0) < *n && !only_here(k, y)).map(|(k, _)| k.clone());
                let (one, other) = if same_compiler { ("one of them", "the other") } else { ("the real one", "Kani's") };
                if let Some(d) = more(&x.facts, &y.facts).map(|d| format!("only {one} has {d}")).or_else(|| more(&y.facts, &x.facts).map(|d| format!("only {other} has {d}"))) {
                    out.push((matters(), d));
                } else if let Some(d) = if same_compiler { differ(&exact(x), &exact(y)) } else { differ(&steps(x, &a.statics), &steps(y, &b.statics)) } {
                    out.push((matters(), d));
                }
            }
            // New functions change nothing for the old ones, unless a type gets them from a trait: then they can take the place of others.
            (None, Some(_)) if same_compiler && !name.contains("<impl ") => {}
            // `Drop` is never called by name, so nothing shows who uses it.
            _ if name.ends_with("::drop") => out.push((String::new(), format!("only one of the two has `{name}`"))),
            _ => out.push((matters(), "only one of the two has it".into())),
        }
    }
    out
}

/// The first thing that isn't the same in two lists.
fn differ(a: &[String], b: &[String]) -> Option<String> {
    let i = (0..a.len().max(b.len())).find(|i| a.get(*i) != b.get(*i))?;
    let show = |l: &[String]| l.get(i).map_or("nothing".to_owned(), |s| format!("`{}`", s.chars().take(100).collect::<String>()));
    Some(format!("{} in one of the two, and {} in the other", show(a), show(b)))
}

/// Everything that a function consists of, step by step.
fn steps(item: &Item, statics: &HashMap<&str, &str>) -> Vec<String> {
    // Kani has its own `assert!` and `panic!` for code with `#[macro_use] extern crate std;`.
    if item.bodies.iter().flat_map(|b| &b.1).any(|l| l.contains("kani::assert(") || l.contains("kani::panic(")) {
        return vec!["a macro of Kani's".into()];
    }
    item.bodies.iter().flat_map(|(head, lines)| trace::steps(head, lines, statics)).collect()
}

/// The same text for the same code, if the same compiler wrote it.
fn exact(item: &Item) -> Vec<String> {
    let mut seen: Vec<String> = vec![];
    let mut line = |l: &str| {
        let mut l = trace::without_ids(&without_places(l));
        // Memory is numbered through the whole crate.
        let mut from = 0;
        while let Some(i) = l[from..].find("alloc").map(|i| i + from + 5) {
            let n = l[i..].bytes().take_while(u8::is_ascii_digit).count();
            if n > 0 {
                let id = l[i..i + n].to_owned();
                let at = seen.iter().position(|s| *s == id).unwrap_or_else(|| {
                    seen.push(id);
                    seen.len() - 1
                });
                l.replace_range(i..i + n, &format!("#{at}"));
            }
            from = i;
        }
        l
    };
    item.bodies.iter().flat_map(|(head, lines)| std::iter::once(head).chain(lines)).map(|l| line(l)).collect()
}

/// Whether this fact names something that is neither from the standard library nor from a trait in there.
fn is_foreign(fact: &str, taken: &[String]) -> bool {
    let own = Own { crates: OWN, taken };
    let Some(path) = ["a call of `", "the constant `"].iter().find_map(|p| fact.strip_prefix(p)).and_then(|f| f.strip_suffix('`')) else { return false };
    if !path.contains("::") && !fact.starts_with("a call") || path.contains(['"', '\'']) && !path.starts_with('<') {
        return false;
    }
    match path.strip_prefix('<').and_then(|_| path[1..closes(path, '<', '>')?].rsplit_once(" as ")) {
        Some((_, of)) => !own.has(of),
        None => !is_own(path, own),
    }
}

/// `dir` leaves out what is derived, for two versions of the compiler.
fn items<'a>(text: &'a str, own: Own, dir: Option<&Path>) -> Items<'a> {
    let mut out: BTreeMap<String, Item> = BTreeMap::new();
    // Memory is written down after the function that it belongs to.
    let mut last = String::new();
    let mut now: Option<String> = None;
    let mut types: HashMap<&str, &str> = HashMap::new();
    let mut is_const = false;
    // `alloc4 (static: TABLE, size: 8, align: 4) {`
    let statics: HashMap<&str, &str> = text.lines().filter_map(|l| l.split_once(" (static: ")).map(|(n, l)| (n, l.split([',', ')']).next().unwrap_or(""))).collect();
    for l in text.lines().filter(|l| !l.is_empty()) {
        if let Some((_, lines)) = out.get_mut(&last).and_then(|i| i.bodies.last_mut()).filter(|_| l.starts_with([' ', '}']) || l.starts_with("alloc")) {
            lines.push(l);
        }
        if l.starts_with(char::is_whitespace) {
            let Some(f) = now.as_ref().and_then(|n| out.get_mut(n)).map(|i| &mut i.facts) else { continue };
            let l = l.trim_start();
            // `let mut _3: u8;` and `debug price => _3;`. Newer versions wrap the variable inside of `pin!`.
            if let Some((local, t)) = l.strip_prefix("let ").and_then(|l| l.trim_start_matches("mut ").strip_suffix(';')?.split_once(": ")) {
                types.insert(local, t);
            } else if let Some((name, t)) = l.strip_prefix("debug ").and_then(|l| l.strip_suffix(';')?.split_once(" => ")).and_then(|(n, l)| Some((n, types.get(l)?))) {
                add(f, format!("the type `{}` of `{name}`", without_places(t.strip_prefix("std::pin::PinMacroHelper<").and_then(|t| t.strip_suffix('>')).unwrap_or(t))));
            }
            facts(l, own, &statics, f);
            continue;
        }
        types.clear();
        // `fn name(_1: u32) -> u32 {`, `const NAME: u32 = {` or `const NAME: u32 = const 2_u32;`
        now = l.strip_prefix("fn ").map(|r| r.find("(_1: ").or_else(|| r.find("()")).map_or(r, |i| &r[..i])).or_else(|| {
            let r = ["const ", "static mut ", "static "].iter().find_map(|p| l.strip_prefix(p))?;
            // Also `const <impl at src/lib.rs:4:1: 4:9>::K: u32 = {`
            let at = r.rfind(">::").unwrap_or(0);
            Some(r[at..].find(": ").map_or(r, |i| &r[..at + i]))
        }).filter(|n| !dir.is_some_and(|d| is_derived(n, d))).map(|n| if l.starts_with("fn ") { plain_name(n) } else { format!("const {}", plain_name(n)) });
        if !l.starts_with(['}', 'a']) {
            last.clear();
        }
        if let Some(n) = &now {
            let item = out.entry(n.clone()).or_default();
            item.bodies.push((l, vec![]));
            item.is_const |= is_const;
            let f = &mut item.facts;
            last.clone_from(n);
            if l.starts_with("fn ") {
                types = parameters(l);
                if let Some((_, t)) = l.trim_end_matches(" {").rsplit_once(") -> ") {
                    add(f, format!("the type `{}` of the result", without_places(t)));
                }
            }
            if let Some((_, value)) = l.split_once(" = ").filter(|_| !l.starts_with("fn ")) {
                facts(value, own, &statics, f);
            }
        }
        is_const = l == "// MIR FOR CTFE";
    }
    Items { all: out, statics }
}

fn add(to: &mut Facts, fact: String) {
    *to.entry(same_names(&fact)).or_default() += 1;
}

/// Things move from `std` to `core` over time, and `AtomicU8` is another name for `Atomic<u8>` now.
pub fn same_names(s: &str) -> String {
    let mut fact = with_std(s, &["alloc", "core"]).replace("std::collections::Bound<", "std::ops::Bound<");
    if fact.contains("::Atomic") {
        for t in ["bool", "usize", "isize", "u8", "u16", "u32", "u64", "i8", "i16", "i32", "i64"] {
            fact = fact.replace(&format!("::Atomic{}{}", t[..1].to_uppercase(), &t[1..]), &format!("::Atomic<{t}>"));
        }
        fact = fact.replace("::AtomicPtr::<", "::Atomic::<*mut ").replace("::AtomicPtr<", "::Atomic<*mut ");
    }
    fact
}

/// The names and types of the parameters in `fn name(_1: u32, _2: &mut T) -> u32 {`.
pub fn parameters(head: &str) -> HashMap<&str, &str> {
    let starts = head.match_indices("_").filter(|(i, _)| head[..*i].ends_with(['(', ' ']));
    starts.filter_map(|(i, _)| head[i..].split_once(": ")).filter(|(n, _)| n[1..].bytes().all(|b| b.is_ascii_digit())).map(|(n, t)| (n, parameter(t))).collect()
}

/// Without numbers that count something: `f::promoted[1]`.
fn plain_name(n: &str) -> String {
    let mut out = n.to_owned();
    while let Some(i) = out.find("promoted[") {
        let end = out[i..].find(']').map_or(out.len(), |e| i + e + 1);
        out.replace_range(i..end, "promoted");
    }
    out
}

/// `#[derive(Eq)]`, `#[derive(PartialOrd)]` and `#[derive(Debug)]` make different code in newer versions. Their place is the word in the
/// list, `<impl at src/lib.rs:4:10: 4:12>`, and the one of other code starts with `impl`.
fn is_derived(name: &str, dir: &Path) -> bool {
    let derived = || {
        let (at, method) = name.rsplit_once("<impl at ")?.1.rsplit_once(">::")?;
        let mut place = at.rsplitn(5, ':').map(str::trim);
        let mut number = || place.next()?.parse::<usize>().ok();
        let (c2, l2, c1, l1) = (number()?, number()?, number()?, number()?);
        let text = std::fs::read_to_string(dir.join(place.next()?)).ok()?;
        let word: String = text.lines().nth(l1.checked_sub(1)?)?.chars().take(c2.checked_sub(1)?).skip(c1.checked_sub(1)?).collect();
        let method = method.split("::").next()?;
        Some(l1 == l2 && match &*word {
            "Eq" => method.starts_with("assert_"),
            "PartialOrd" => method == "partial_cmp",
            "Debug" => method == "fmt",
            _ => false,
        })
    };
    derived().unwrap_or(false)
}

fn facts(l: &str, own: Own, statics: &HashMap<&str, &str>, out: &mut Facts) {
    const NOT: &[&str] = &["Storage", "assert(", "let ", "scope ", "debug ", "}", "bb", "goto", "return", "drop(", "unreachable", "resume", "nop", "coverage", "unwind"];
    if NOT.iter().any(|p| l.starts_with(p)) {
        return;
    }
    let mut add = |f: String| add(out, f);
    let l = trace::letters(trace::without_ids(&without_places(l)));
    let rest = match call(&l) {
        Some((name, args)) => {
            let known = is_own(name, own);
            if !known {
                add(format!("a call of `{name}`"));
            } else if ["panic", "fmt::", "kani::", "assert_failed"].iter().any(|w| name.contains(w)) {
                // Texts of errors, which Kani leaves out or changes.
                return;
            }
            args
        }
        None => {
            const OPS: &[&str] = &["Add", "Sub", "Mul", "Div", "Rem", "BitXor", "BitAnd", "BitOr", "Shl", "Shr", "Eq", "Ne", "Lt", "Le", "Gt", "Ge", "Cmp", "Neg", "Not"];
            let value = l.split_once(" = ").map_or(&*l, |v| v.1);
            // `move _2 as u8 (IntToInt);`
            if let Some((to, _)) = value.rsplit_once(" as ").and_then(|(_, t)| t.split_once(" (")).filter(|(t, _)| is_plain(t)) {
                add(format!("a cast to `{to}`"));
            }
            let op = value.split('(').next().unwrap_or("");
            let op = op.trim_end_matches("WithOverflow").trim_end_matches("Unchecked");
            if OPS.contains(&op) {
                add(format!("`{op}`"));
            }
            if value.starts_with("switchInt") {
                // `match x { 7 => ... }`. 0 and 1 are often `false` and `true`, and Kani's `assert!` has none.
                let cases = value.split_once("-> [").map_or("", |v| v.1).split(", ").filter_map(|c| c.split(':').next()?.parse::<u128>().ok());
                cases.filter(|n| *n > 1).for_each(|n| add(format!("the case `{n}`")));
            }
            value
        }
    };
    for c in constants(rest) {
        // `{alloc4: &[u32; 2]}`, where the number says nothing. And texts with `{}`, which every version writes down differently.
        if let Some(a) = c.strip_prefix('{').and_then(|c| c.split(':').next()).filter(|a| a.starts_with("alloc")) {
            add(format!("the static `{}`", statics.get(a).unwrap_or(&"without a name")));
            continue;
        } else if c.starts_with("b\"") && c.ends_with("\\x00\"") || c.contains("::mem::SizedTypeProperties>::") || (c == "ZeroSized:" && (l.contains("::Global") || l.contains("::PhantomData<"))) {
            // The last two are about the memory for `vec!`.
            continue;
        }
        let path = c.starts_with(|c: char| c.is_alphabetic() || c == '<' || c == '_') && !["true", "false"].contains(&c) && !c.starts_with("b\"");
        if !path || !is_own(c, own) {
            add(format!("the constant `{}`", plain_name(c)));
        }
    }
}

/// Closures and others are named by their place, which can be written in two ways.
pub fn without_places(l: &str) -> String {
    let mut out = l.replace("no_retag ", "");
    for kind in ["{closure@", "{coroutine@", "{async block@", "{async closure@", "{async closure body@", "{gen block@", "{async gen block@"] {
        let mut from = 0;
        while let Some(i) = out[from..].find(kind).map(|i| i + from) {
            let end = closes(&out[i..], '{', '}').map_or(out.len(), |e| i + e);
            from = i + kind.len() - 1;
            out.replace_range(from..end, "");
        }
    }
    out
}

/// What stands behind each `const ` in a list of arguments.
fn constants(s: &str) -> Vec<&str> {
    let mut out = vec![];
    let mut from = 0;
    while let Some(i) = s[from..].find("const ").map(|i| i + from) {
        from = i + 6;
        if i > 0 && !s[..i].ends_with([' ', '(', '[', ',', '{']) || s[..i].ends_with("raw ") {
            continue;
        }
        let v = &s[from..];
        let (mut depth, mut quote, mut escaped) = (0, None, false);
        let end = v.char_indices().find(|(at, c)| {
            if let Some(q) = quote {
                if escaped { escaped = false } else if *c == '\\' { escaped = true } else if *c == q { quote = None }
                return false;
            }
            match c {
                '"' => quote = Some('"'),
                // Not a lifetime.
                '\'' if v[*at..].starts_with("'\\") || v[*at..].chars().nth(2) == Some('\'') => quote = Some('\''),
                '(' | '[' | '{' | '<' => depth += 1,
                '>' if v[..*at].ends_with(['-', '=']) => {}
                ')' | ']' | '}' | '>' if depth == 0 => return true,
                ')' | ']' | '}' | '>' => depth -= 1,
                ',' | ';' | ' ' if depth == 0 => return true,
                _ => {}
            }
            false
        });
        let v = &v[..end.map_or(v.len(), |e| e.0)];
        from += v.len();
        out.push(v);
    }
    out
}

/// Whether a path such as `core::num::<impl u32>::pow` or `<u32 as core::ops::Add>::add` belongs to `own`, for a type that does so too.
fn is_own(path: &str, own: Own) -> bool {
    if let Some(inner) = path.strip_prefix('<').and_then(|_| Some(&path[1..closes(path, '<', '>')?])) {
        return match inner.rsplit_once(" as ") {
            Some((t, of)) => is_own(of, own) && of_own_type(t, own),
            None => of_own_type(inner, own),
        };
    }
    own.has(path)
}

/// Whether nothing in this type is from somewhere else.
fn of_own_type(t: &str, own: Own) -> bool {
    let paths = t.split(|c: char| c != '_' && c != ':' && !c.is_alphanumeric()).filter(|w| w.starts_with(|c: char| c.is_alphabetic() || c == '_'));
    paths.into_iter().all(|p| ["mut", "const", "dyn", "fn", "for", "str", "closure", "unsafe", "extern", "impl", "_"].contains(&p) || is_basic(p) || own.has(p))
}

/// Numbers, `bool`, `char`, and arrays of them.
pub fn is_plain(t: &str) -> bool {
    !t.contains(['*', '&', '(', '<', ':']) && words(t).count() > 0 && words(t).all(is_basic)
}

pub fn is_basic(w: &str) -> bool {
    const BASIC: &[&str] = &["bool", "char", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize", "f16", "f32", "f64", "f128"];
    BASIC.contains(&w) || w.bytes().all(|b| b.is_ascii_digit())
}

// ---------------------------------------------------------------------------------------------------------------------------------------
// What a proof gets to.

/// The first function that uses a field whose size and place only show while the program runs, and the type of that. Kani 0.68 doesn't leave the
/// space that some types need in front of them. In the standard library it does no harm, because other fields fill that space, unless the
/// type needs a lot, or because Kani then finds a wrong address itself.
pub fn behind_dyn<'a>(all: &[Reached<'a>], program: &str, aligned: bool) -> Option<(&'a str, &'a str)> {
    const HOLDS: &[&str] = &["Cell", "RefCell", "UnsafeCell", "SyncUnsafeCell", "OnceCell", "Mutex", "RwLock", "ManuallyDrop", "MaybeDangling", "RcInner", "ArcInner"];
    let by = callers(program);
    fn head(t: &str) -> &str {
        t.split('<').next().unwrap_or("")
    }
    // Not `Box<dyn Price>`, which is a pointer. A closure and what is in a list always have a known size.
    let has_dyn = |t: &str| t.split_once('<').is_some_and(|(_, inside)| inside.split(", ").any(|t| t.starts_with("dyn ")) || inside.contains("<dyn ")) && !["*", "&", "(", "[", "{"].iter().any(|p| t.starts_with(p));
    let is_open = |t: &str| t.starts_with("dyn ") || has_dyn(t) && (!is_own(head(t), ALL) || HOLDS.contains(&head(t).rsplit("::").next().unwrap_or("")));
    all.iter().filter(|r| by.contains_key(r.symbol)).find_map(|r| {
        let types = r.types();
        r.body.lines().filter(|l| l.contains("dyn ") && !l.trim_start().starts_with("let ")).flat_map(|l| l.match_indices(": ").map(move |(i, _)| (l, i))).find_map(|(l, i)| {
            // `((*_1).1: dyn shop::Price)`
            let place = l[..i].trim_end_matches(|c: char| c.is_ascii_digit());
            let t = parameter(&l[i + 2..]);
            if place.len() == i || !place.ends_with('.') || !is_open(t) {
                return None;
            }
            let local = place[place.rfind('_')?..].split(|c: char| c != '_' && !c.is_alphanumeric()).next()?;
            let owner = types.get(local).map_or("", |t| t.trim_start_matches(['&', '*']).trim_start_matches("mut ").trim_start_matches("const "));
            (aligned || !is_own(head(owner), ALL) || !t.starts_with("dyn ") && !is_own(head(t), ALL)).then_some((r.name, t))
        })
    })
}

/// The first function that does more with a `TypeId` than to compare two of them.
pub fn orders_types<'a>(all: &[Reached<'a>], program: &str) -> Option<&'a str> {
    let by = callers(program);
    let same = ["Clone", "PartialEq"].map(|t| format!("<std::any::TypeId as std::{}::{t}>", if t == "Clone" { "clone" } else { "cmp" }));
    all.iter().find(|r| r.path.starts_with("<std::any::TypeId as ") && !same.iter().any(|s| r.path.starts_with(s)) && by.contains_key(r.symbol)).map(|r| r.name)
}

/// One function with its types filled in, as Kani's compiler lists all that a proof can get to.
pub struct Reached<'a> {
    /// `std::ptr::const_ptr::<impl *const u8>::addr`
    name: &'a str,
    /// The same without the types that it is made for, and with `std` for all crates of the standard library.
    path: String,
    /// The name in the compiled program, which says which crate it is from.
    symbol: &'a str,
    body: &'a str,
}

/// Reads a file that ends with `.kani.mir`.
pub fn reached(text: &str) -> Vec<Reached<'_>> {
    let items: Vec<(&str, &str, &str)> = text.split("// Item: ").skip(1).filter_map(|i| {
        let (head, body) = i.split_once('\n')?;
        let (name, symbol) = head.strip_suffix(')')?.rsplit_once(" (")?;
        Some((name, symbol, body))
    }).collect();
    // After `extern crate alloc;` in `shop`, what is in there is called `shop::alloc::vec::Vec`. A module of `shop` with functions of its
    // own isn't such a name.
    let (mut std, mut other) = (BTreeSet::from(["core", "alloc"]), BTreeSet::new());
    for (name, symbol, _) in &items {
        let Some((at, _)) = name.match_indices("::").nth(1).filter(|_| !name.starts_with('<')) else { continue };
        let is_std = crate_of(symbol).is_some_and(|c| ["std", "core", "alloc"].contains(&c));
        if !is_std {
            other.insert(&name[..at]);
        } else if !is_own(name, ALL) {
            std.insert(&name[..at]);
        }
    }
    let std: Vec<&str> = std.difference(&other).copied().collect();
    items.into_iter().map(|(name, symbol, body)| Reached { name, path: bare(&with_std(name, &std)), symbol, body }).collect()
}

/// `core` in `_RNvMs_NtCs8xvirJzNMvV_4core3ptr4addr`: where the function was written.
fn crate_of(symbol: &str) -> Option<&str> {
    symbol.match_indices("Cs").find_map(|(i, _)| {
        let (id, rest) = symbol[i + 2..].split_once('_')?;
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        rest[digits..].get(..rest[..digits].parse().ok()?).filter(|_| id.bytes().all(|b| b.is_ascii_alphanumeric()))
    })
}

/// Writes `std` for each path in `name` that starts with one of these.
pub fn with_std(name: &str, these: &[&str]) -> String {
    let mut out = String::new();
    let mut rest = name;
    while let Some(c) = rest.chars().next() {
        let starts = !out.ends_with(|c: char| c == '_' || c == ':' || c.is_alphanumeric());
        let found = these.iter().find(|t| starts && rest.strip_prefix(**t).is_some_and(|r| r.starts_with("::")));
        out += found.map_or(&rest[..c.len_utf8()], |_| "std");
        rest = &rest[found.map_or(c.len_utf8(), |t| t.len())..];
    }
    out
}

/// A path without what stands between `<` and `>`, except in `<T as Trait>`, where the trait counts.
fn bare(name: &str) -> String {
    let mut out = String::new();
    let mut rest = name;
    while let Some(i) = rest.find('<') {
        out += &rest[..i];
        let end = closes(&rest[i..], '<', '>').map_or(rest.len(), |e| i + e);
        if let Some((t, of)) = rest[i + 1..end].rsplit_once(" as ").filter(|_| i == 0 && out.is_empty()) {
            out += &format!("<{} as {}>", bare(t), bare(of));
        }
        rest = rest.get(end + 1..).unwrap_or("");
    }
    (out + rest).replace("::::", "::")
}

fn is_pointer(t: &str) -> bool {
    let t = t.trim_start_matches('&').trim_start_matches("mut ");
    ["*const ", "*mut ", "fn(", "unsafe fn(", "extern ", "unsafe extern "].iter().any(|p| t.starts_with(p)) && !t.ends_with('}')
}

impl Reached<'_> {
    pub fn is_own(&self) -> bool {
        // `std::ptr::drop_glue::<shop::Order>` is made by the compiler.
        is_own(&self.path, ALL)
    }

    /// The types of all local variables.
    fn types(&self) -> HashMap<&str, &str> {
        let mut lines = self.body.lines();
        let mut types = parameters(lines.next().unwrap_or(""));
        types.extend(lines.filter_map(|l| l.trim_start().strip_prefix("let ")?.trim_start().trim_start_matches("mut ").trim_end_matches(';').split_once(": ")));
        types
    }

    /// Whether it has `a < b` for two `bool`s, or another way to order them.
    fn orders_bools(&self) -> bool {
        let types = self.types();
        self.body.lines().filter_map(|l| l.split_once(" = ")).filter_map(|(_, v)| ["Lt(", "Le(", "Gt(", "Ge("].iter().find_map(|o| v.strip_prefix(o))).any(|args| {
            args.trim_end_matches(");").split(", ").any(|x| {
                let x = x.trim_start_matches("move ").trim_start_matches("copy ");
                let is_bool = |t: &str| t.trim_start_matches(['&', '*']).trim_start_matches("mut ").trim_start_matches("const ") == "bool";
                ["const true", "const false"].contains(&x) || x.ends_with(": bool)") || types.get(x.trim_matches(['(', ')', '*'])).is_some_and(|t| is_bool(t))
            })
        })
    }

    /// Whether this looks at an address: it makes a number of a pointer, or compares two.
    fn looks_at_address(&self) -> bool {
        let types = self.types();
        let lines: Vec<&str> = self.body.lines().map(str::trim_start).filter(|l| !l.starts_with("Storage") && !l.starts_with("let ")).collect();
        lines.iter().any(|l| {
            let Some((to, value)) = l.split_once(" = ") else { return false };
            // `std::intrinsics::atomic_cxchg::<*mut u8, ...>(...)` compares too, and `atomic_and` calculates with the address.
            if let Some((op, types)) = value.split_once("::intrinsics::atomic_").and_then(|(_, v)| v.split_once("::<")) {
                return is_pointer(types) && !["load", "store", "xchg"].contains(&op);
            }
            let type_of = |x: &str| {
                let x = x.trim().trim_start_matches("move ").trim_start_matches("copy ");
                // `((*_1).0: *const u8)`
                x.rsplit_once(": ").map(|t| t.1.trim_end_matches(')').to_owned()).or_else(|| types.get(x.trim_matches(['(', ')', '*'])).map(|t| (*t).to_owned())).unwrap_or_default()
            };
            if let Some(args) = ["Eq(", "Ne(", "Lt(", "Le(", "Gt(", "Ge(", "Cmp("].iter().find_map(|o| value.strip_prefix(o)) {
                return args.trim_end_matches(");").split(", ").any(|a| is_pointer(&type_of(a)));
            }
            let Some((from, t)) = value.strip_suffix(';').and_then(|v| v.rsplit_once(" as ")).filter(|_| call(l).is_none()) else { return false };
            // The type of a constant isn't written here, but the user's compiler writes down what kind of cast it is, see `tells`.
            let is_place = from.trim_start_matches("move ").trim_start_matches("copy ").trim_start_matches(['(', '*']).starts_with('_');
            is_place && is_plain(t) && may_point(&type_of(from)) && !self.only_asserts(to, &lines)
        })
    }

    /// The compiler itself checks pointers before they are used, and only stops the program with the result.
    fn only_asserts(&self, number: &str, lines: &[&str]) -> bool {
        let mut made = vec![number];
        loop {
            let mut more = vec![];
            for l in lines {
                let (to, value) = l.split_once(" = ").unwrap_or(("", l));
                if made.contains(&to) || !words(value).any(|w| made.contains(&w)) {
                    continue;
                }
                if ["BitAnd(", "Eq(", "Ne(", "Not(", "BitOr("].iter().any(|o| value.starts_with(o)) && to.starts_with('_') {
                    more.push(to);
                } else if !(value.starts_with("assert(") && value.contains("pointer dereference")) {
                    return false;
                }
            }
            if more.is_empty() {
                return made.len() > 1;
            }
            made.extend(more);
        }
    }
}

/// `_1: T` up to the end of `T` in the head of a function.
fn parameter(t: &str) -> &str {
    let mut open = 0;
    let end = t.find(|c| {
        open += i32::from(c == '(') - i32::from(c == ')');
        open < 0
    });
    t[..end.unwrap_or(t.len())].split(", _").next().unwrap_or(t)
}

/// Everything but numbers and an `enum`, of which the number of the variant can be taken.
fn may_point(t: &str) -> bool {
    !is_plain(t) && (t.is_empty() || is_pointer(t) || t.contains(['*', '&']) || t.contains("fn("))
}

/// Functions of the standard library in Kani's compiler that look at addresses, but give the same result wherever the memory is. For
/// example, the iterator of a slice compares its place with the end. All that isn't listed counts as giving an address away.
/// Found by running this over tests/rust.
const HARMLESS: &[&str] = &[
    "<&mut std::array::drain::Drain as ",
    "<std::array::drain::Drain as ",
    "<std::slice::Iter as ",
    "<std::slice::IterMut as ",
    "<std::vec::Drain as ",
    "<std::vec::IntoIter as ",
    "hashbrown::raw::",
    "std::collections::btree::",
    "std::io::error::os_functions::",
    "std::io::error::repr::",
    "std::ptr::const_ptr::is_null",
    "std::ptr::const_ptr::offset_from",
    "std::ptr::mut_ptr::is_null",
    "std::ptr::mut_ptr::offset_from",
    "std::rc::is_dangling",
    "std::slice::Iter::",
    "std::slice::IterMut::",
    "std::slice::memchr::",
    "std::slice::sort::",
    "std::str::count::",
    "std::str::pattern::",
    "std::str::validations::",
    "std::ub_checks::",
    "std::vec::in_place_collect::",
];

/// Whether pointers are among the types that this is made for. Then what it does with its elements, it does with addresses.
fn of_pointers(name: &str) -> bool {
    // The type of a function itself, `fn(u8) -> u8 {name}`, has no address, and neither has a closure.
    let own_types = name.matches(" {").count() - name.matches(" {closure").count();
    let inside = name.find('<').map_or("", |i| &name[i..]);
    ["*const ", "*mut ", "NonNull<"].iter().any(|p| inside.match_indices(p).any(|(i, _)| !inside[..i].ends_with("<impl "))) || name.matches("fn(").count() > own_types
}

/// The first use of a `Vec`'s own iterator for items without a size. It counts these by the distance of two addresses, and CBMC only has 48 bits
/// for that. The iterator of a slice has the number itself. Every other caller could be one of `HARMLESS`, so the first use counts.
pub fn counts_units<'a>(all: &[Reached<'a>], program: &str) -> Option<&'a str> {
    let by = callers(program);
    // `if T::IS_ZST`, with the value for this type filled in.
    all.iter().find(|r| r.path.starts_with("<std::vec::IntoIter as ") && by.contains_key(r.symbol) && r.body.contains("switchInt(true)")).map(|r| r.name)
}

/// Which functions mention each function in the program that Kani made, by symbol.
fn callers(program: &str) -> HashMap<&str, BTreeSet<&str>> {
    let mut out: HashMap<&str, BTreeSet<&str>> = HashMap::new();
    let mut now = "";
    for l in program.lines() {
        // `shop::price /* _RNvCs1234_4shop5price */`. Texts with several lines also start at the edge.
        if let Some((_, symbol)) = l.strip_suffix(" */").and_then(|l| l.rsplit_once(" /* ")).filter(|_| !l.starts_with(' ')) {
            now = symbol;
        } else if !l.trim_start().starts_with("//") {
            for w in words(l).filter(|w| w.starts_with("_R") && *w != now) {
                out.entry(w).or_default().insert(now);
            }
        }
    }
    out
}

/// Whether a function reads one of the tables about letters. The program fills them all in before it starts, also those that nothing reads.
/// The one for spaces doesn't count, because it stays the same.
pub fn knows_letters(program: &str) -> bool {
    let is_table = |w: &str| w.split_once("12unicode_data").is_some_and(|(_, table)| !table.starts_with("11white_space"));
    callers(program).iter().any(|(w, by)| is_table(w) && by.iter().any(|f| *f != "__CPROVER_initialize"))
}

/// The first function that asks whether overflow is checked in this build. Kani always answers no, so where a debug build panics, it goes on
/// as a release build does. Newer versions of the standard library do this instead of a plain `+`.
pub fn asks_about_overflow<'a>(all: &[Reached<'a>]) -> Option<&'a str> {
    all.iter().find(|r| words(r.body).any(|w| w == "OverflowChecks")).map(|r| r.name)
}

/// The first function outside of the standard library that calls C's `memcmp`. The platform's own can return another number than Kani's.
pub fn compares_memory<'a>(all: &[Reached<'a>]) -> Option<&'a str> {
    all.iter().find(|r| !r.is_own() && words(r.body).any(|w| w == "memcmp")).map(|r| r.name)
}

/// The first function that orders `bool`s. CBMC doesn't calculate that, and takes any answer for possible.
pub fn orders_bools<'a>(all: &[Reached<'a>], program: &str) -> Option<&'a str> {
    let by = callers(program);
    all.iter().find(|r| by.contains_key(r.symbol) && r.orders_bools()).map(|r| r.name)
}

/// The first function outside of the standard library that finds out something about an address, and how.
pub fn address(all: &[Reached], program: &str) -> Option<(String, String)> {
    let by = callers(program);
    let named: HashMap<&str, &Reached> = all.iter().map(|r| (r.symbol, r)).collect();
    let harmless = |r: &Reached| {
        // The first two only calculate with the pointer that they get.
        let always = r.path.contains("precondition_check") || r.path.starts_with("kani::rustc_intrinsics::");
        always || (HARMLESS.iter().any(|h| r.path.starts_with(h)) && !of_pointers(r.name))
    };
    // Kani also lists what is only mentioned in code that it then leaves out.
    let mut todo: Vec<&Reached> = all.iter().filter(|r| by.contains_key(r.symbol) && r.looks_at_address()).collect();
    let mut seen: BTreeSet<&str> = todo.iter().map(|r| r.symbol).collect();
    let mut how = String::new();
    while let Some(r) = todo.pop() {
        if harmless(r) {
            continue;
        }
        if !r.is_own() {
            return Some((r.name.to_owned(), how));
        }
        how = r.path.clone();
        if std::env::var_os("HOLDSUP_DEBUG").is_some() {
            eprintln!("address: {}", r.name);
        }
        for c in by.get(r.symbol).into_iter().flatten().filter(|c| seen.insert(c)) {
            match named.get(c) {
                Some(c) if c.is_own() || harmless(c) => todo.push(c),
                Some(c) => return Some((c.name.to_owned(), how)),
                // It is called through a pointer, by nobody knows whom.
                None => return Some((how.clone(), how)),
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "fn a::f(_1: u32) -> u32 {\n    debug x => _1;\n    bb0: {\n        _2 = Mul(copy _1, const 3_u32);\n        _3 = shop::price(copy _2) -> [return: bb1];\n    }\n\n    bb1: {\n        switchInt(move _3) -> [7: bb2, otherwise: bb3];\n    }\n}\nconst K: u32 = const 5_u32;\n";

    #[test]
    fn notices_every_kind_of_change() {
        let differ = |a: &str, b: &str| differences(BASE, &BASE.replace(a, b), Path::new(""), &[], &|_| None).len();
        assert_eq!(differ("", ""), 0);
        for (a, b) in [("3_u32", "4_u32"), ("Mul(", "Add("), ("Mul(", "MulWithOverflow("), ("shop::price", "shop::cost"), ("[7:", "[8:"), ("5_u32", "6_u32"), ("a::f", "a::g"), ("(copy _2)", "(const 1_u32)"), ("-> u32", "-> u64"), ("(_1: u32", "(_1: u16")] {
            assert!(differ(a, b) > 0, "{a} {b}");
        }
        // What other versions of the compiler do in another way.
        assert_eq!((differ("copy _1", "move _1"), differ("[return: bb1]", "[return: bb1, unwind continue]")), (0, 0));
        assert_eq!(differ("debug x", "debug pinned"), 0);
    }

    #[test]
    fn notices_another_order() {
        let code = "fn pay(_1: i32, _2: i32) -> i32 {
    debug price => _1;
    debug off => _2;
    let mut _3: bool;
    let mut _4: i32;
    let mut _5: i32;
    bb0: {
        _3 = Gt(copy _1, copy _2);
        switchInt(move _3) -> [0: bb2, otherwise: bb1];
    }

    bb1: {
        _4 = Sub(copy _1, copy _2);
        _5 = shop::note(move _4, const \"Sub(_1\\\", _2)\") -> [return: bb3, unwind continue];
    }

    bb2: {
        _4 = Sub(copy _2, copy _1);
        _0 = copy _2;
        _0 = Neg(copy _1);
        goto -> bb3;
    }

    bb3: {
        return;
    }
}
";
        let both = |other: &str| (differences(code, other, Path::new(""), &[], &|_| None).len(), changes(code, other, &[], &|_| false).len());
        assert_eq!(both(code), (0, 0));
        for (a, b) in [
            ("Gt(copy _1, copy _2)", "Gt(copy _2, copy _1)"),
            ("_4 = Sub(copy _1, copy _2);\n        _5", "_4 = Sub(copy _2, copy _1);\n        _5"),
            ("[0: bb2, otherwise: bb1]", "[0: bb1, otherwise: bb2]"),
            ("_0 = copy _2;\n        _0 = Neg(copy _1);", "_0 = Neg(copy _1);\n        _0 = copy _2;"),
        ] {
            assert!(code.contains(a), "{a}");
            assert_eq!(both(&code.replace(a, b)), (1, 1), "{a}");
        }
        // Another compiler has other names for the same.
        let renamed = code.replace("_3", "_9").replace("move _9", "copy _9").replace("bb1", "bb7");
        assert_eq!(differences(code, &renamed, Path::new(""), &[], &|_| None), []);
        // Only the number of the memory is another one.
        let memory = |n: &str| format!("fn a() -> &str {{\n    bb0: {{\n        _0 = const {{alloc{n}: &u8}};\n        return;\n    }}\n}}\n\nalloc{n} (size: 1, align: 1) {{\n    01\n}}\n");
        assert_eq!(changes(&memory("4"), &memory("17"), &[], &|_| false), []);
        assert_eq!(changes(&memory("4"), &memory("4").replace("01", "02"), &[], &|_| false).len(), 1);
    }

    #[test]
    fn knows_whose_function_it_is() {
        for own in ["core::num::<impl u32>::pow", "<u32 as core::ops::Add>::add", "std::vec::Vec::<u8>::push"] {
            assert!(is_own(own, ALL), "{own}");
        }
        for other in ["<u32 as shop::Bits>::bit_width", "<shop::S as core::ops::Add>::add", "shop::f", "<shop::S>::f"] {
            assert!(!is_own(other, ALL), "{other}");
        }
    }

    #[test]
    fn knows_modules_that_are_named_like_a_crate() {
        let taken = ["alloc::Width".to_owned(), "kani".to_owned()];
        let own = Own { crates: OWN, taken: &taken };
        assert!(!is_own("<u32 as alloc::Width>::bit_width", own) && !is_own("kani::assert", own));
        assert!(is_own("alloc::vec::Vec::<u8>::push", own) && is_own("<u32 as std::ops::Add>::add", own));
    }

    #[test]
    fn compares_what_contracts_call() {
        let code = |inside: &str| format!("fn a_proof::f::{inside}::{{closure#0}}(_1: u32) -> u32 {{\n    bb0: {{\n        _0 = CALL(copy _1) -> [return: bb1];\n    }}\n}}\n");
        let taken = ["kani::any".to_owned(), "kani::twice".into()];
        let differ = |a: &str, b: &str| {
            let of = |n: &str| n.starts_with("a_proof::f::").then(|| "a_proof::f".to_owned());
            differences(&code("holdsup").replace("CALL", a), &code("proof").replace("CALL", b), Path::new(""), &taken, &of)
        };
        assert_eq!(differ("<u32 as Width>::bit_width", "<u32 as Width>::bit_width"), []);
        assert_eq!(differ("holdsup::fails::<u32>", "kani::assume"), []);
        assert_eq!(differ("holdsup::fails::<u32>", "kani::any::<u32>"), []);
        assert_eq!(differ("kani::twice", "kani::twice"), []);
        assert_ne!(differ("kani::any::<u32>", "kani::any::<u32>"), []);
        assert_ne!(differ("core::num::<impl u32>::twice", "kani::twice"), []);
        assert_eq!(differ("a_proof::f::holdsup::one", "a_proof::f::proof::two"), []);
        assert_eq!(differ("<u32 as Width>::bit_width", "core::num::<impl u32>::bit_width")[0].0, "a_proof::f");
    }

    #[test]
    fn notices_methods_that_take_the_place_of_others() {
        let with = |more: &str| changes(BASE, &format!("{BASE}fn {more}(_1: &S) -> u32 {{\n}}\n"), &[], &|_| false).into_iter().map(|c| c.0).collect::<Vec<_>>();
        assert_eq!(with("other"), [""; 0]);
        assert_eq!(with("<impl at src/lib.rs:1:1: 1:20>::price"), ["<impl at src/lib.rs:1:1: 1:20>::price"]);
        assert_eq!(with("<impl at src/lib.rs:1:1: 1:20>::drop"), [""]);
    }

    #[test]
    fn finds_fields_behind_others() {
        let of = |t: &str, place: &str, aligned: bool| {
            let mir = format!("// Item: shop::f (_R1)\nfn shop::f(_1: {t}) -> u8 {{\n    let  _2: &dyn shop::Price;\n    bb0: {{\n        _2 = &{place};\n    }}\n}}\n");
            behind_dyn(&reached(&mir), "x /* _R2 */\n        CALL y := _R1(1)\n", aligned).is_some()
        };
        assert!(of("&shop::Tagged<dyn shop::Price>", "((*_1).1: dyn shop::Price)", false));
        assert!(of("*mut shop::Tagged<dyn shop::Price>", "((*_1).1: std::cell::RefCell<dyn shop::Price>)", false));
        assert!(of("*mut std::rc::RcInner<shop::Tagged<dyn shop::Price>>", "((*_1).2: shop::Tagged<dyn shop::Price>)", false));
        assert!(!of("*mut std::rc::RcInner<dyn shop::Price>", "((*_1).2: dyn shop::Price)", false) && of("*mut std::rc::RcInner<dyn shop::Price>", "((*_1).2: dyn shop::Price)", true));
        assert!(!of("&shop::Tagged<std::boxed::Box<dyn shop::Price>>", "((*_1).1: std::boxed::Box<dyn shop::Price>)", true) && !of("&shop::Tagged<u8>", "((*_1).1: u8)", true));
    }

    #[test]
    fn finds_who_knows_letters() {
        let program = |f: &str, table: &str| knows_letters(&format!("{f} /* {f} */\n        // 1 file unicode_data.rs\n        ASSIGN x := _RNv4core7unicode12unicode_data{table}[1]\n     2: END_FUNCTION\n"));
        assert!(program("_R5upper", "9uppercase6BITSET") && !program("_R5space", "11white_space3MAP") && !program("__CPROVER_initialize", "9uppercase6BITSET"));
    }

    #[test]
    fn finds_who_uses_a_name() {
        let of = |line: &str| {
            let code = format!("fn a::f() {{\n    debug cut => _1;\n    {line}\n}}\n// MIR FOR CTFE\nfn a::limit() -> u8 {{\n    _0 = const rates::cut;\n}}\n");
            mentions(&code, &["cut".to_owned()].into(), &|_| false).into_iter().map(|f| f.0).collect::<Vec<_>>()
        };
        assert_eq!(of("_0 = rates::cut(copy _1) -> [return: bb1];"), ["a::f", "const fn a::limit"]);
        assert_eq!(of("_0 = <rates::S as rates::T>::cut(copy _1) -> [return: bb1];").len(), 2);
        assert_eq!(of("_0 = std::cut::<rates::cute>(copy _1) -> [return: bb1];"), ["const fn a::limit"]);
    }

    #[test]
    fn sees_who_asks_about_overflow() {
        let mir = "// Item: shop::f (_R1)\nfn shop::f() {\n}\n// Item: core::range::next (_R2)\nfn core::range::next() {\n        _3 = OverflowChecks;\n}\n";
        assert_eq!(asks_about_overflow(&reached(mir)), Some("core::range::next"));
        assert_eq!(asks_about_overflow(&reached(&mir.replace("OverflowChecks", "UbChecks"))), None);
    }

    #[test]
    fn sees_ordered_bools() {
        let of = |t: &str, code: &str| {
            let mir = format!("// Item: shop::f (_R1)\nfn shop::f(_1: {t}) -> bool {{\n    let  _0: bool;\n    bb0: {{\n        _0 = {code};\n    }}\n}}\n");
            orders_bools(&reached(&mir), "x /* _R2 */\n        CALL y := _R1(1)\n").is_some()
        };
        for (t, code) in [("bool", "Lt(copy _1, move _1)"), ("&bool", "Ge(copy (*_1), copy (*_1))"), ("(bool, u8)", "Gt(copy (_1.0: bool), copy (_1.0: bool))"), ("u8", "Le(const false, move _9)")] {
            assert!(of(t, code), "{code}");
        }
        assert!(!of("u8", "Lt(copy _1, copy _1)") && !of("bool", "Eq(copy _1, copy _1)"));
    }

    #[test]
    fn follows_addresses_to_the_code_that_gets_them() {
        // Each function is called by the next one, and the last one by the proof.
        let found = |all: &[(&str, &str)]| {
            let mir: String = all.iter().enumerate().map(|(i, (name, code))| format!("// Item: {name} (_R{i})\nfn {name}(_1: *const u8) -> usize {{\n    let  _0: usize;\n    bb0: {{\n        {code}\n    }}\n}}\n")).collect();
            let program: String = (0..=all.len()).map(|i| format!("x /* _R{i} */\n        // 1 _R7\n        CALL y := _R{}(1)\n", i.wrapping_sub(1))).collect();
            address(&reached(&mir), &program).map(|f| f.0)
        };
        let addr = ("std::ptr::const_ptr::<impl *const u8>::addr", "_0 = _1 as usize;");
        let through = |f: &str| found(&[addr, (f, "return;"), ("shop::f", "return;")]);
        assert_eq!(through("std::ptr::const_ptr::<impl *const u8>::map_addr"), Some("shop::f".into()));
        assert_eq!(through("<std::slice::Iter<'_, u8> as std::iter::Iterator>::next"), None);
        assert_eq!(through("<std::slice::Iter<'_, *const u8> as std::iter::Iterator>::next"), Some("shop::f".into()));
        assert_eq!(found(&[("shop::f", "_0 = Lt(_1, _1);")]), Some("shop::f".into()));
        assert_eq!(found(&[("shop::f", "_0 = Lt(_2, _2);")]), None);
        assert_eq!(found(&[addr]), Some("std::ptr::const_ptr::addr".into()));
        // In a crate without `std`.
        let core = |f: &str, symbol: &str| {
            let mir = format!("// Item: {f} (_RNvMs2H_NtCs8xvirJ_{symbol}5slice)\nfn f(_1: *const u8) {{\n    _0 = Lt(_1, _1);\n}}\n// Item: shop::f (_RNvCs1_4shop1f)\nfn f() {{\n}}\n");
            address(&reached(&mir), "x /* _RNvCs1_4shop1f */\n CALL _RNvMs2H_NtCs8xvirJ_4core5slice()\n CALL _RNvMs2H_NtCs8xvirJ_4shop5slice()\n").is_none()
        };
        assert!(core("core::slice::Iter::<'_, u8>::next", "4core") && core("shop::other::slice::Iter::<'_, u8>::next", "4core"));
        assert!(!core("shop::other::slice::Iter::<'_, u8>::next", "4shop"));
    }
}
