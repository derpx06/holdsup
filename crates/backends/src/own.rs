//! Whether the code that is proven is the code that the user compiles. `#if` and macros can make something else of the same file: after the
//! lines of the proof file, after holdsup's own headers, with another standard, or with another option.
//! So every file is preprocessed once more like its compiler would do it, and must give the same.

use crate::look::Refused;
use crate::text::{Files, Visit, marker, tokens, visits};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub enum Read {
    Text(String),
    /// What the compiler says about it.
    Not(String),
    /// This compiler doesn't have the option.
    NoOption,
}

pub struct Own<'a> {
    /// holdsup's headers, and what the names in them start with.
    pub headers: &'a Path,
    pub key: &'a str,
    pub cpp: bool,
    /// What the proof file asks for: -I, -D, -U and -std.
    pub flags: &'a [String],
    pub root: &'a Path,
    pub work: &'a Path,
    /// Preprocesses a file with these options, and with an `assert` that has no meaning.
    pub read: &'a (dyn Fn(&Path, &[String]) -> Result<Read, String> + Sync),
}

/// holdsup's own macros that make a contract weaker, or let it go, if they are gone.
const PARTS: &[&str] = &["CONTRACT", "INT", "BOOL", "DOUBLE", "ANY_DOUBLE", "INTS", "DOUBLES", "REQUIRES", "CALL", "CALL_VOID", "ENSURES", "UNROLL", "SECONDS"];

/// Macros that an option of the compiler sets, so that no other option than -D and -U is named in a proof file.
const OPTIONS: &[&str] = &[
    "__OPTIMIZE", "__NO_INLINE__", "__AVX", "__SSE", "__SSSE", "__MMX", "__3dNOW", "__FMA", "__BMI", "__POPCNT", "__LZCNT", "__ABM", "__TBM", "__AES", "__VAES", "__SHA", "__F16C",
    "__PCLMUL", "__VPCLMUL", "__GFNI", "__RDRND", "__RDSEED", "__ADX", "__XOP", "__FSGSBASE", "__CRC32", "__AMX", "__ARM_FEATURE", "__ARM_NEON", "__ARM_FP", "__ARM_SVE", "__ALTIVEC",
    "__VSX", "__FAST_MATH", "__FINITE_MATH", "__NO_MATH_ERRNO", "__ASSOCIATIVE_MATH", "__RECIPROCAL_MATH", "__NO_SIGNED_ZEROS", "__NO_TRAPPING_MATH", "__ROUNDING_MATH", "__SUPPORT_SNAN",
    "__FP_FAST", "__GCC_IEC_559", "__STDC_IEC", "__FLT_EVAL_METHOD", "__CHAR_UNSIGNED", "__WCHAR_UNSIGNED", "__PIC", "__pic", "__PIE", "__pie", "__SANITIZE", "__SSP", "_OPENMP",
    "_OPENACC", "_REENTRANT", "_FORTIFY_SOURCE", "__EXCEPTIONS", "__cpp_exceptions", "__GXX_RTTI", "__cpp_rtti", "__cpp_sized", "__SHSTK", "__CET", "__INCLUDE_LEVEL",
];

/// Words of C and C++ that a macro can give another meaning. `inline` and the like are in `PLACES`.
const WORDS: &[&str] = &[
    "if", "else", "for", "while", "do", "switch", "case", "default", "break", "continue", "goto", "return", "sizeof", "_Alignof", "alignof", "typeof", "__typeof__", "_Generic", "int", "long",
    "short", "char", "float", "double", "unsigned", "signed", "void", "_Bool", "const", "volatile", "struct", "union", "enum", "typedef", "assert", "true", "false", "nullptr",
];
const WORDS_CPP: &[&str] = &[
    "bool", "wchar_t", "char8_t", "char16_t", "char32_t", "class", "new", "delete", "this", "operator", "throw", "try", "catch", "using", "namespace", "template", "typename", "decltype", "auto", "constexpr",
    "static_cast", "const_cast", "reinterpret_cast", "dynamic_cast", "noexcept", "explicit", "virtual", "public", "private", "protected", "friend", "mutable", "and", "or", "not", "xor", "bitand", "bitor",
    "compl", "and_eq", "or_eq", "xor_eq", "not_eq",
];
const PLACES: &[&str] = &["static", "inline", "extern", "register", "__inline", "__inline__", "__extension__"];

const TYPE_OF: &[&str] = &["sizeof", "typeof", "__typeof__", "__typeof", "typeof_unqual", "_Generic"];

/// A file's lines without comments, and as the compiler joins them. Each has the line where it starts.
fn whole_lines(text: &str) -> Vec<(u32, String)> {
    let mut out = vec![(1, String::new())];
    let (mut line, mut quote, mut rest) = (1, None, text.char_indices().peekable());
    while let Some((i, c)) = rest.next() {
        let after = &text[i + c.len_utf8()..];
        let last = |out: &mut Vec<(u32, String)>, c| out.last_mut().unwrap().1.push(c);
        match c {
            '\\' if after.trim_start_matches([' ', '\t', '\r']).starts_with('\n') => {
                while rest.next().is_some_and(|c| c.1 != '\n') {}
                line += 1;
            }
            '\\' if quote.is_some() => {
                last(&mut out, c);
                rest.next().inspect(|c| last(&mut out, c.1));
            }
            '\n' => {
                line += 1;
                quote = None;
                out.push((line, String::new()));
            }
            _ if quote.is_some() => {
                last(&mut out, c);
                quote = quote.filter(|q| *q != c);
            }
            '/' if after.starts_with('/') => {
                while let Some(c) = rest.next_if(|c| c.1 != '\n') {
                    if c.1 == '\\' && rest.next_if(|c| c.1 == '\n').is_some() {
                        line += 1;
                    }
                }
            }
            '/' if after.starts_with('*') => {
                rest.next();
                while let Some((i, c)) = rest.next() {
                    line += u32::from(c == '\n');
                    if text[i..].starts_with("*/") {
                        rest.next();
                        break;
                    }
                }
                last(&mut out, ' ');
            }
            '"' if ["R", "LR", "uR", "UR", "u8R"].contains(&out.last().unwrap().1.rsplit(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).next().unwrap_or("")) => {
                // R"end(text)end", which can have anything in it.
                let end = after.split_once('(').map_or(String::new(), |(end, _)| format!("){end}\""));
                let length = after.find(&end).map_or(after.len(), |n| n + end.len());
                line += after[..length].matches('\n').count() as u32;
                while rest.next_if(|c| c.0 <= i + length).is_some() {}
                out.last_mut().unwrap().1 += "\"\"";
            }
            _ => {
                // `1'000` is a number.
                let word = out.last().unwrap().1.rsplit(|c: char| !(c.is_ascii_alphanumeric() || c == '\'')).next().unwrap_or("");
                quote = Some(c).filter(|c| *c == '"' || *c == '\'' && !word.starts_with(|c: char| c.is_ascii_digit()));
                last(&mut out, c);
            }
        }
    }
    out
}

/// `#if`, `#define` and the like, with what comes after that.
fn directive(line: &str) -> Option<(&str, &str)> {
    let l = line.trim_start();
    let l = l.strip_prefix('#').or_else(|| l.strip_prefix("%:"))?.trim_start();
    Some(l.split_at(l.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(l.len())))
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    tokens(text).into_iter().map(|t| t.1).filter(|t| t.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_'))
}

struct Macro<'t> {
    name: &'t str,
    /// Whether it only means something before a `(`.
    call: bool,
    /// Whether it puts a `(` after something that it gets, as in `#define APPLY(f, x) f(x)`.
    calls: bool,
    body: Vec<(usize, &'t str)>,
    /// Not from the system.
    user: bool,
    file: String,
}

/// The words of some code that a macro could stand for, and whether a `(` follows.
fn uses<'t, 'x>(all: &'x [(usize, &'t str)]) -> impl Iterator<Item = (&'t str, bool)> + 'x {
    all.iter().enumerate().map(|(i, t)| (t.1, all.get(i + 1).is_some_and(|n| n.1 == "(")))
}

/// All macros in some files, with the words in what they stand for.
fn macros<'t>(files: impl Iterator<Item = &'t Vec<(u32, String)>>) -> BTreeMap<&'t str, BTreeSet<&'t str>> {
    let mut out = BTreeMap::<&str, BTreeSet<&str>>::new();
    for (_, l) in files.flatten() {
        if let Some(("define", rest)) = directive(l) {
            let mut all = words(rest);
            if let Some(name) = all.next() {
                out.entry(name).or_default().extend(all);
            }
        }
    }
    out
}

/// What `#if` asks for in these lines, also through macros, and where.
fn asked<'t>(lines: &'t [(u32, String)], macros: &BTreeMap<&'t str, BTreeSet<&'t str>>) -> BTreeMap<&'t str, u32> {
    let (mut out, mut followed) = (BTreeMap::new(), BTreeSet::new());
    for (n, l) in lines {
        let Some((what, rest)) = directive(l).filter(|d| d.0.starts_with("if") || d.0.starts_with("elif")) else { continue };
        let mut todo: Vec<&str> = words(rest).collect();
        while let Some(w) = todo.pop() {
            if w != "defined" && !w.starts_with("__has_") {
                out.entry(w).or_insert(*n);
                // `#ifdef` only asks for the name itself.
                if !what.ends_with("def") && followed.insert(w) {
                    todo.extend(macros.get(w).into_iter().flatten());
                }
            }
        }
    }
    out
}

/// Runs some at a time, because each is a process of its own.
fn all<T: Sync, R: Send>(xs: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let f = &f;
    xs.chunks(4).flat_map(|some| std::thread::scope(|s| some.iter().map(|x| s.spawn(move || f(x))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect::<Vec<_>>())).collect()
}

impl Own<'_> {
    /// The same names for the same things in all standards.
    fn same<'t>(&self, t: &'t str) -> &'t str {
        match t {
            "bool" if !self.cpp => "_Bool",
            "true" if !self.cpp => "1",
            "false" if !self.cpp => "0",
            "static_assert" if !self.cpp => "_Static_assert",
            t => t,
        }
    }

    /// The first place where two readings of one file differ.
    fn differ(&self, a: &Visit, b: &Visit) -> Option<(u32, String, String)> {
        // `true` is an `int` in one standard of C and a `bool` in another one, which matters where only the type counts.
        let for_type = |i: usize| {
            let mut depth = 0;
            for j in (0..i).rev() {
                match a.tokens.get(j).map_or("", |t| t.1) {
                    t if TYPE_OF.contains(&t) && depth <= 0 => return true,
                    ")" => depth += 1,
                    "(" => depth -= 1,
                    ";" | "{" | "}" => return false,
                    _ => {}
                }
            }
            false
        };
        let end = |v: &Visit| (v.tokens.last().map_or(1, |t| t.0), "nothing");
        (0..a.tokens.len().max(b.tokens.len())).find_map(|i| {
            let get = |v: &Visit| v.tokens.get(i).map_or(end(v), |t| (t.0, "")).0;
            let (x, y) = (a.tokens.get(i).map_or("", |t| self.same(t.1)), b.tokens.get(i).map_or("", |t| self.same(t.1)));
            let show = |t: &str| if t.is_empty() { "nothing".to_owned() } else { format!("`{}`", t.chars().take(40).collect::<String>().replace(self.key, "")) };
            let odd = ["true", "false"].iter().any(|t| [a, b].iter().filter(|v| v.tokens.get(i).is_some_and(|w| w.1 == *t)).count() == 1) && for_type(i);
            (x != y || odd).then(|| (if x.is_empty() { get(b) } else { get(a) }, show(if odd { a.tokens[i].1 } else { x }), show(if odd { b.tokens[i].1 } else { y })))
        })
    }

    fn visits<'t>(&self, text: &'t str) -> Vec<Visit<'t>> {
        visits(text, self.headers)
    }

    fn raw(&self, file: &str) -> Vec<(u32, String)> {
        std::fs::read(self.root.join(file)).map(|t| whole_lines(&String::from_utf8_lossy(&t))).unwrap_or_default()
    }

    /// A part of a contract that is in the file but not in the program. The texts are those of all units, before holdsup's names get a meaning.
    pub fn missing(&self, texts: &[String]) -> Option<(String, u32, String)> {
        for text in texts.iter().enumerate().filter(|(i, t)| *i == 0 || t.contains(self.key)).map(|t| t.1) {
            let seen = self.visits(text);
            let files: BTreeSet<&str> = seen.iter().map(|v| v.file.as_str()).collect();
            let raw: BTreeMap<&str, Vec<(u32, String)>> = files.iter().map(|f| (*f, self.raw(f))).collect();
            let macros = macros(raw.values());
            for (file, lines) in &raw {
                if let Some((part, line)) = asked(lines, &macros).into_iter().find(|(w, _)| ["HOLDSUP_H", "CONTRACT", "REQUIRES", "ENSURES"].contains(w)) {
                    return Some(((*file).to_owned(), line, format!("an `#if` asks for `{part}`, which only a proof has, so that this file is other code without it. Put the contracts into a file of their own, and take the `#if` out")));
                }
            }
            // The user's own macros that have a part of a contract in them.
            let mut wraps: BTreeSet<&str> = BTreeSet::new();
            loop {
                let more: Vec<&str> = macros.iter().filter(|(n, body)| !wraps.contains(*n) && !PARTS.contains(n) && body.iter().any(|w| PARTS.contains(w) || wraps.contains(w))).map(|m| *m.0).collect();
                if more.is_empty() {
                    break;
                }
                wraps.extend(more);
            }
            // Those that lead to one part.
            let with = |part: &str| {
                let mut all = BTreeSet::from([part.to_owned()]);
                while let Some(n) = macros.iter().find(|(n, body)| !all.contains(**n) && body.iter().any(|w| all.contains(*w))) {
                    all.insert((*n.0).to_owned());
                }
                all
            };
            let (starts, rules) = (with("CONTRACT"), with("ENSURES"));
            for (file, lines) in &raw {
                let code = || lines.iter().filter(|l| directive(&l.1).is_none());
                if !code().any(|l| words(&l.1).any(|w| w == "CONTRACT" || wraps.contains(w))) {
                    continue;
                }
                let mut there = BTreeMap::<u32, Vec<&str>>::new();
                for (n, t) in seen.iter().filter(|v| v.file == *file).flat_map(|v| &v.tokens) {
                    there.entry(*n).or_default().extend(t.strip_prefix(self.key));
                }
                // Something inside the brackets of a macro is where that starts.
                let (mut depth, mut outer) = (0, 0);
                for (n, l) in code() {
                    let all = tokens(l);
                    for (i, (_, w)) in all.iter().enumerate() {
                        match *w {
                            "(" => depth += 1,
                            ")" => depth -= 1,
                            w if (PARTS.contains(&w) || wraps.contains(w)) && all.get(i + 1).is_some_and(|t| t.1 == "(") => {
                                let at = there.entry(if depth > 0 { outer } else { *n }).or_default();
                                let hit = if PARTS.contains(&w) { at.iter().position(|t| *t == w) } else { (!at.is_empty()).then_some(usize::MAX) };
                                match hit {
                                    Some(usize::MAX) => {}
                                    Some(i) => _ = at.swap_remove(i),
                                    None => {
                                        let what = all.get(i + 2).map_or("", |t| t.1);
                                        return Some(((*file).to_owned(), *n, format!("`{w}({what}` in line {n} is not part of the program that would be checked, because of an `#if` or because something defines `{w}` again")));
                                    }
                                }
                            }
                            _ => {}
                        }
                        if depth == 0 {
                            outer = *n;
                        }
                    }
                }
                // The real program answers by name, and nobody would know which of two it means. A loop or a macro has the name only once.
                let all: Vec<(u32, &str)> = code().flat_map(|(n, l)| tokens(l).into_iter().map(|t| (*n, t.1))).collect();
                let (mut contract, mut names) = ("", BTreeSet::new());
                for w in all.windows(3).filter(|w| w[1].1 == "(") {
                    if starts.contains(w[0].1) {
                        (contract, names) = (w[2].1, BTreeSet::new());
                    } else if rules.contains(w[0].1) && w[2].1.starts_with('"') && !names.insert(w[2].1) {
                        return Some(((*file).to_owned(), w[0].0, format!("two rules of `{contract}` are called `{}`. Give each its own name", w[2].1.trim_matches('"'))));
                    }
                }
            }
        }
        None
    }

    /// A macro of the user that changes what a file of the system says, or one that stands for something else than what a contract names. `declared`
    /// has the names in the program, and whether they are the user's.
    fn hides(&self, sources: &[PathBuf], declared: &BTreeMap<&str, bool>) -> Result<Option<Refused>, String> {
        for source in sources {
            let Read::Text(text) = (self.read)(source, &["-dD".into()])? else { return Err("the compiler can't list the macros".into()) };
            let mut all: Vec<Macro> = Vec::new();
            let mut now: BTreeMap<&str, usize> = BTreeMap::new();
            // Those that mean something somewhere in a file of the user.
            let mut there: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
            let (mut files, mut file) = (Files::new(), String::new());
            for l in text.lines() {
                if let Some(m) = marker(l) {
                    files.go(&m);
                    file = m.file;
                    let own = Path::new(&file).starts_with(self.headers);
                    if m.enters && !files.user() && !own && !file.starts_with('<') && now.values().any(|i| all[*i].user) {
                        let raw = self.raw(&file);
                        let code: Vec<(usize, &str)> = raw.iter().filter(|l| directive(&l.1).is_none()).flat_map(|l| tokens(&l.1)).collect();
                        let hit = uses(&code).find_map(|(w, call)| now.get(w).map(|i| &all[*i]).filter(|m| m.user && (call || !m.call)));
                        if let Some(m) = hit {
                            return Ok(Some(Refused { file: m.file.clone(), line: 1, reason: format!("the macro `{}` changes what `{file}` says, which is included after it. Include that first", m.name) }));
                        }
                    }
                } else if let Some((what @ ("define" | "undef"), rest)) = directive(l) {
                    let rest = rest.trim_start();
                    let end = rest.find(|c: char| c.is_whitespace() || c == '(').unwrap_or(rest.len());
                    let (name, rest) = rest.split_at(end);
                    now.remove(name);
                    let own = Path::new(&file).starts_with(self.headers);
                    let user = !own && (files.user() && !file.starts_with('<') || file.starts_with("<command"));
                    if what == "define" && (user || !own && declared.get(name) == Some(&true)) {
                        let call = rest.starts_with('(');
                        let (inputs, body) = if call { rest.split_once(')').unwrap_or((rest, "")) } else { ("", rest) };
                        let body = tokens(body);
                        let calls = body.windows(2).any(|t| t[1].1 == "(" && words(inputs).any(|w| w == t[0].1));
                        now.insert(name, all.len());
                        all.push(Macro { name, call, calls, body, user, file: file.clone() });
                    }
                } else {
                    continue;
                }
                if files.user() && !file.starts_with('<') {
                    there.entry(file.clone()).or_default().extend(now.values());
                }
            }
            for (file, macros) in &there {
                let raw = self.raw(file);
                let code: Vec<(usize, u32, &str)> = raw.iter().filter(|l| directive(&l.1).is_none()).flat_map(|(n, l)| tokens(l).into_iter().map(|t| (t.0, *n, t.1))).collect();
                if !(file.as_str() == sources[0].as_os_str() || code.iter().any(|t| t.2 == "CONTRACT")) {
                    continue;
                }
                let words: Vec<(usize, &str)> = code.iter().map(|t| (t.0, t.2)).collect();
                let mut todo: Vec<(&str, bool, u32)> = uses(&words).zip(&code).map(|((w, call), t)| (w, call, t.1)).collect();
                let mut done = BTreeSet::new();
                let calls = macros.iter().any(|i| all[*i].calls);
                while let Some((w, call, line)) = todo.pop() {
                    let call = call || calls;
                    for i in macros.iter().filter(|i| all[**i].name == w && (call || !all[**i].call)) {
                        let m = &all[*i];
                        let body: Vec<&str> = m.body.iter().map(|t| t.1).collect();
                        let value = body.concat().replace(['(', ')'], "");
                        let same = body == [w] || !self.cpp && (w == "true" && ["1", "!0"].contains(&&*value) || w == "false" && ["0", "!1"].contains(&&*value));
                        let word = WORDS.contains(&w) || self.cpp && WORDS_CPP.contains(&w) || PLACES.contains(&w) && !body.iter().all(|b| PLACES.contains(b));
                        // A name that `##` puts together can be any of them.
                        let glued = body.windows(2).any(|b| b == ["#", "#"]) && macros.iter().any(|i| declared.contains_key(all[*i].name));
                        if !same && (word || declared.contains_key(w) || glued) {
                            let what = if word { format!("`{w}` is a word of the language") } else if glued { format!("`{w}` puts names together with `##`") } else { format!("`{w}` is something else in the program, too") };
                            let how = if m.call && !word { format!(" Write `({w})(...)` for the function.") } else { String::new() };
                            return Ok(Some(Refused { file: file.clone(), line, reason: format!("{what}, and a macro in `{}` gives it another meaning in this file. Only the macro would be checked, and other files can get the other one.{how}", crate::relative(Path::new(&m.file), self.root)) }));
                        }
                        if done.insert(*i) {
                            // What comes after the macro can be a `(`.
                            todo.extend(uses(&m.body).enumerate().map(|(n, (w, call))| (w, call || n + 1 == m.body.len(), line)));
                        }
                    }
                }
            }
        }
        Ok(None)
    }

    /// Compares all files with what their compiler makes of them. Returns what has to be assumed. `sources` starts with the proof file.
    pub fn compare(&self, sources: &[PathBuf], declared: &BTreeMap<&str, bool>) -> Result<Result<Vec<String>, Refused>, String> {
        if let Some(r) = self.hides(sources, declared)? {
            return Ok(Err(r));
        }
        let refused = |file: &str, line, reason: String| Ok(Err(Refused { file: file.to_owned(), line, reason }));
        let name = |file: &str| crate::relative(Path::new(file), self.root);
        let proof = match (self.read)(&sources[0], &[])? {
            Read::Text(t) => t,
            _ => return refused(&sources[0].display().to_string(), 1, "it can't be read without a meaning for `assert`".into()),
        };
        let here = self.visits(&proof);
        // C and C++ give the same text another meaning.
        let foreign = if self.cpp { &["c"][..] } else { &["cpp", "cc", "cxx", "C", "hpp", "hh", "hxx"][..] };
        let mut files: Vec<PathBuf> = sources[1..].to_vec();
        // A file with contracts is a part of the proof. What such files include are the user's programs.
        let mut proofs: Vec<bool> = Vec::new();
        for v in &here {
            let outer = v.within.is_none_or(|w| proofs[w]);
            let proof = outer && (v.within.is_none() || v.tokens.iter().any(|t| t.1.starts_with(self.key)));
            proofs.push(proof);
        }
        let top = |v: &Visit| v.within.is_some_and(|w| proofs[w]) && !here.iter().zip(&proofs).any(|(x, p)| *p && std::ptr::eq(x, v));
        for v in here.iter().filter(|v| top(v) && here.iter().any(|w| (std::ptr::eq(w, *v) || w.inside(v, &here)) && !w.tokens.is_empty())) {
            if !files.iter().any(|f| f.as_os_str() == v.file.as_str()) {
                files.push(PathBuf::from(&v.file));
            }
        }
        if let Some(f) = files.iter().find(|f| f.extension().is_some_and(|e| foreign.iter().any(|x| e == *x))) {
            let (is, reads, other) = if self.cpp { ("C", "C++", "c") } else { ("C++", "C", "cpp") };
            return refused(&f.display().to_string(), 1, format!("`{}` is {is}, and this proof file would read it as {reads}. Write its contracts in a `.proof.{other}` file", name(&f.display().to_string())));
        }

        // As they are after the lines of the proof file, and on their own.
        let mut alone: Vec<(PathBuf, String)> = Vec::new();
        for (f, t) in files.iter().zip(all(&files, |f| (self.read)(f, &[]))) {
            match t? {
                Read::Text(t) => alone.push((f.clone(), t)),
                Read::Not(why) => return refused(&f.display().to_string(), 1, format!("a compiler can't read this file on its own, but only after the lines before it in the proof file: {why}")),
                Read::NoOption => return Err("the compiler doesn't know its own options".into()),
            }
        }
        for (f, t) in &alone[sources.len() - 1..] {
            let own = self.visits(t);
            let tops: Vec<usize> = (0..here.len()).filter(|i| top(&here[*i]) && f.as_os_str() == here[*i].file.as_str()).collect();
            let used: Vec<&Visit> = here.iter().enumerate().filter(|(i, v)| tops.contains(i) || tops.iter().any(|t| v.inside(&here[*t], &here))).map(|v| v.1).collect();
            let full = |v: &&Visit| !v.tokens.is_empty();
            // A header can have been read before. In the middle of something, it has to be there itself.
            let inside = used.clone();
            let there = |v: &Visit| if v.middle { inside.clone() } else { here.iter().collect() };
            let pairs = used.iter().copied().filter(full).map(|v| (v, own.iter().collect::<Vec<_>>(), true)).chain(own.iter().filter(full).map(|v| (v, there(v), false)));
            for (v, others, proven) in pairs {
                let others: Vec<&Visit> = others.into_iter().filter(|o| o.file == v.file).collect();
                if others.iter().any(|o| self.differ(v, o).is_none()) {
                    continue;
                }
                let empty = Visit { file: v.file.clone(), within: None, tokens: vec![], middle: false };
                let (line, a, b) = self.differ(v, others.iter().find(|o| full(o)).unwrap_or(&&empty)).unwrap_or_default();
                let (a, b) = if proven { (a, b) } else { (b, a) };
                return refused(&v.file, line, format!("this line is other code when `{}` is compiled on its own: {b} instead of {a}, which it is here, after `#include <holdsup.h>` and the other lines of the proof file. Only the one here would be checked. Let the file include what it needs, or put what it depends on into a `// holdsup:` comment, with -D, -U or -std", name(&f.display().to_string())));
            }
        }

        // With other options.
        let fixed = self.flags.iter().find(|f| f.starts_with("-std="));
        // Each with the name that older compilers have for it.
        let stds = if self.cpp { [("-std=gnu++20", "-std=gnu++2a"), ("-std=gnu++23", "-std=gnu++2b")] } else { [("-std=gnu17", "-std=gnu18"), ("-std=gnu23", "-std=gnu2x")] };
        let mut settings: Vec<(Vec<String>, u8)> = vec![(vec!["-DNDEBUG".into()], 0), (["-O2", "-fPIC", "-fsanitize=address"].map(str::to_owned).to_vec(), 1), (vec!["-Os".into()], 1)];
        let mut compared = vec![if self.cpp { "-std=gnu++17" } else { "-std=gnu11" }];
        let mut unknown = Vec::new();
        for (new, old) in stds.into_iter().filter(|_| fixed.is_none()) {
            // Only whether the compiler has it. What it makes of the code comes later.
            let mut known = None;
            for s in [new, old] {
                if known.is_none() && !matches!((self.read)(&sources[0], &[s.to_owned()])?, Read::NoOption) {
                    known = Some(s);
                }
            }
            match known {
                Some(s) => {
                    compared.push(s);
                    settings.push((vec![s.to_owned()], 2));
                }
                None => unknown.push(new),
            }
        }
        let mut undefined: BTreeSet<String> = BTreeSet::new();
        let mut named = false;
        let programs: Vec<(PathBuf, String)> = [(sources[0].clone(), proof.clone())].into_iter().chain(alone).collect();
        for (f, plain) in &programs {
            let plain = self.visits(plain);
            let raw: Vec<Vec<(u32, String)>> = plain.iter().map(|v| v.file.as_str()).collect::<BTreeSet<_>>().into_iter().map(|f| self.raw(f)).collect();
            let macros = macros(raw.iter());
            let mut names: BTreeSet<&str> = raw.iter().flat_map(|r| asked(r, &macros).into_keys()).collect();
            named |= raw.iter().flatten().any(|l| words(&l.1).any(|w| ["__FILE__", "__FILE_NAME__", "__BASE_FILE__"].contains(&w)));
            // A macro can also find out what is defined without an `#if`.
            names.extend(raw.iter().flatten().flat_map(|l| words(&l.1)).filter(|w| OPTIONS.iter().any(|o| w.starts_with(o))));
            let mut settings = settings.clone();
            let mut open: Vec<&str> = Vec::new();
            let example = names.iter().find(|n| OPTIONS.iter().any(|o| n.starts_with(o))).unwrap_or(&"__OPTIMIZE__").to_string();
            for n in names {
                if OPTIONS.iter().any(|o| n.starts_with(o)) {
                    settings.extend([format!("-U{n}"), format!("-D{n}=1"), format!("-D{n}=999999")].map(|o| (vec![o], 3)));
                } else if !macros.contains_key(n) && !(fixed.is_none() && ["__cplusplus", "__STDC_VERSION__"].contains(&n)) {
                    open.push(n);
                }
            }
            for ((options, sort), t) in settings.iter().zip(all(&settings, |s| (self.read)(f, &s.0))) {
                let option = options.iter().filter(|o| !o.starts_with("-fs") && *o != "-fPIC").map(|o| format!("`{o}`")).collect::<String>();
                let found = match t? {
                    Read::Text(t) => {
                        let other = self.visits(&t);
                        let empty = Visit { file: String::new(), within: None, tokens: vec![], middle: false };
                        (0..plain.len().max(other.len())).find_map(|i| {
                            let (a, b) = (plain.get(i).unwrap_or(&empty), other.get(i).unwrap_or(&empty));
                            let file = if a.file.is_empty() { &b.file } else { &a.file };
                            if a.file == b.file { self.differ(a, b) } else { Some((1, "this file".to_owned(), "something else".to_owned())) }.map(|d| (file.clone(), d))
                        })
                    }
                    Read::Not(why) => Some((f.display().to_string(), (1, "this file".to_owned(), format!("an error ({why})")))),
                    Read::NoOption => return refused(&f.display().to_string(), 1, format!("your compiler doesn't know {option}, so holdsup can't say whether this is the same code with it")),
                };
                let Some((file, (line, a, b))) = found else { continue };
                let how = match sort {
                    0 => {
                        undefined.insert("NDEBUG".into());
                        continue;
                    }
                    2 => format!("Say which standard you use in a comment in the proof file, such as `// holdsup: {}`", options[0]),
                    _ => format!("Say which one you use in a comment in the proof file, with the name that the `#if` asks for, such as `// holdsup: -U{example}` or `// holdsup: -D{example}=1`"),
                };
                return refused(&file, line, format!("this line is other code with {option}: {b} instead of {a}. Only one of them would be checked. {how}"));
            }
            if !open.is_empty() {
                let probe = self.work.join(if self.cpp { "asks.cpp" } else { "asks.c" });
                let asks: String = open.iter().map(|n| format!("#ifndef {n}\n{}no {n}\n#endif\n", self.key)).collect();
                std::fs::write(&probe, format!("#include \"{}\"\n{asks}", f.display())).map_err(|e| e.to_string())?;
                let Read::Text(t) = (self.read)(&probe, &[])? else { return Err("the compiler can't say which macros are defined".into()) };
                let no = format!("{}no ", self.key);
                undefined.extend(t.lines().filter_map(|l| l.trim().strip_prefix(&no)).map(str::to_owned));
            }
        }
        let mut notes = Vec::new();
        let flags = self.flags.iter().map(|f| f.replace(&format!("{}/", self.root.display()), "")).collect::<Vec<_>>().join(" ");
        notes.push(if fixed.is_some() {
            format!("the code is compiled with `{flags}`, as the proof file says, and with no other -D, -U or -I")
        } else {
            let last = compared.pop().unwrap_or_default();
            let which = if compared.is_empty() { last.to_owned() } else { format!("{} or {last}, which all make the same of it", compared.join(", ")) };
            let also = if flags.is_empty() { "with no -D, -U or -I".to_owned() } else { format!("with `{flags}`, as the proof file says, and with no other -D, -U or -I") };
            // The proof can travel to a machine with a newer compiler.
            let not = if unknown.is_empty() { String::new() } else { format!(". It was not compared with {}, which the compiler here doesn't know", unknown.join(" and ")) };
            format!("the code is compiled with {which}, and {also}{not}")
        });
        if named {
            notes.push("the compiler gets the same path for each file. The code has the name of a file in it, through `__FILE__`".to_owned());
        }
        match undefined.len() {
            0 => {}
            1 => notes.push(format!("{} is not defined. The code asks for it, and can be another one with it", undefined.first().unwrap())),
            _ => notes.push(format!("{} are not defined. The code asks for them, and can be another one with them", undefined.into_iter().collect::<Vec<_>>().join(", "))),
        }
        Ok(Ok(notes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_lines_and_drops_comments() {
        let t = "a /* x\ny */ b // c\n#define A \\\n  \"/*\" 'x'\nd";
        assert_eq!(whole_lines(t), [(1, "a   b ".to_owned()), (3, "#define A   \"/*\" 'x'".to_owned()), (5, "d".to_owned())]);
        assert_eq!(whole_lines("R\"x(\n\" // )\" )x\" a\nb"), [(1, "R\"\" a".to_owned()), (3, "b".to_owned())]);
        assert_eq!(whole_lines("L'\"' 1'0'0 /**/'\"' /**/c"), [(1, "L'\"' 1'0'0  '\"'  c".to_owned())]);
        assert_eq!(directive("  # ifdef X"), Some(("ifdef", " X")));
    }

    #[test]
    fn finds_what_if_asks_for() {
        let l = whole_lines("#define FAST (__AVX2__ && LEVEL)\n#ifdef FAST\n#endif\n#if FAST\n#elif defined X\n#endif\n#ifndef GUARD_H\n#define GUARD_H\n#ifndef bool\n#define bool char\n#endif\n");
        let m = macros([&l].into_iter());
        assert_eq!(asked(&l, &m).into_iter().collect::<Vec<_>>(), [("FAST", 2), ("GUARD_H", 7), ("LEVEL", 4), ("X", 5), ("__AVX2__", 4), ("bool", 9)]);
    }
}
