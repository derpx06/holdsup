//! CBMC reads some brackets in C++ as casts, and finds names that a compiler doesn't see. This takes the first away and finds the second.

use crate::look::{kids, kind, name, span, start};
use serde_json::Value as Json;
use std::collections::{BTreeMap, BTreeSet};

/// Every name in a program that stands for a type, and every name that stands for something else.
#[derive(Default)]
pub struct Names {
    types: BTreeSet<String>,
    values: BTreeSet<String>,
}

impl Names {
    pub fn of(ast: &Json) -> Self {
        let mut names = Names::default();
        names.collect(ast);
        names
    }
    fn collect(&mut self, n: &Json) {
        if let (Some(name), Some(kind)) = (n["name"].as_str(), n["kind"].as_str()) {
            let is_type = matches!(kind, "TypedefDecl" | "TypeAliasDecl" | "RecordDecl" | "CXXRecordDecl" | "EnumDecl" | "TemplateTypeParmDecl" | "ClassTemplateDecl");
            if is_type { &mut self.types } else { &mut self.values }.insert(name.to_owned());
        }
        crate::look::kids(n).for_each(|k| self.collect(k));
    }
}

/// CBMC reads `2 * (a) - b` as `2 * ((a)(-b))`, a cast, whatever `a` is. Brackets around a name or an item of a list mean nothing, so this
/// takes them away where an operator follows. An `Err` is a name that could be both a type and a value.
pub fn without_brackets(text: &str, names: &Names) -> Result<String, String> {
    let mut out = text.as_bytes().to_vec();
    let b = text.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let skip = |mut i: usize| {
        while i < b.len() && (b[i].is_ascii_whitespace() || b[i] == b'#' && (i == 0 || b[i - 1] == b'\n')) {
            if b[i] == b'#' {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            } else {
                i += 1;
            }
        }
        i
    };
    // The token before the current one.
    let mut before = "";
    let mut i = 0;
    loop {
        i = skip(i);
        if i >= b.len() {
            return String::from_utf8(out).map_err(|e| e.to_string());
        }
        let start = i;
        if b[i] == b'"' || b[i] == b'\'' {
            i += 1;
            while i < b.len() && b[i] != b[start] {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i += 1;
        } else if word(b[i]) {
            // With the quotes of `1'000`.
            while i < b.len() && (word(b[i]) || b[i] == b'\'' && b[start].is_ascii_digit()) {
                i += 1;
            }
        } else {
            i += 1;
        }
        let token = text.get(start..i.min(b.len())).unwrap_or("?");
        let operand = !before.ends_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | ']' | '>')) || matches!(before, "return" | "case" | "else" | "do" | "throw");
        if token == "(" && operand {
            // `( a :: b )`
            let mut end = skip(i);
            let from = end;
            while end < b.len() && (word(b[end]) || b[end] == b':') {
                end += 1;
            }
            // `(list[i])` as well
            while b.get(end) == Some(&b'[') {
                let mut depth = 0;
                while end < b.len() {
                    depth += i32::from(b[end] == b'[') - i32::from(b[end] == b']');
                    end += 1;
                    if depth == 0 {
                        break;
                    }
                }
            }
            let close = skip(end);
            let name = &text[from..end];
            let next = skip(close + 1);
            if !name.is_empty() && !name.starts_with(|c: char| c.is_ascii_digit()) && b.get(close) == Some(&b')') && matches!(b.get(next), Some(b'-' | b'+' | b'*' | b'&')) {
                let last = name.split('[').next().unwrap_or(name).rsplit("::").next().unwrap_or(name);
                match (names.types.contains(last), names.values.contains(last)) {
                    (true, true) => return Err(last.to_owned()),
                    (false, true) => (out[start], out[close]) = (b' ', b' '),
                    // `int`, or a type of the user's.
                    _ => {}
                }
            }
        }
        before = token;
    }
}

/// Names in one file, by the namespace or class that they belong to. A path is `::shop::` or, outside of all, `::`.
#[derive(Default)]
pub struct Scopes<'a> {
    /// Each time that a namespace or class is opened: its path, from where to where, and whether it is a class. The outer ones come first.
    open: Vec<(String, (usize, usize), bool)>,
    names: BTreeMap<&'a str, Vec<Named>>,
    /// Variables, parameters and the like, with the place from which they count and where their block ends.
    local: BTreeMap<&'a str, Vec<(usize, usize)>>,
    bodies: Vec<(usize, usize)>,
    /// `using namespace shop;`, with where it is, and where that ends if it is inside a function.
    using: Vec<(String, usize, Option<usize>, &'a str)>,
    /// The path of what has this id in clang's tree.
    home: BTreeMap<&'a str, String>,
    uses: Vec<&'a Json>,
}

struct Named {
    path: String,
    at: usize,
    function: bool,
}

impl<'a> Scopes<'a> {
    pub fn of(ast: &'a Json) -> Self {
        let mut s = Scopes::default();
        s.walk(ast, "::", None);
        s
    }

    /// The path of something with this id, if it is not inside a function.
    pub fn home(&self, id: &Json) -> Option<&str> {
        self.home.get(id.as_str()?).map(String::as_str)
    }

    /// `end` is that of the block, inside a function.
    fn walk(&mut self, n: &'a Json, path: &str, end: Option<usize>) {
        for d in kids(n).filter(|d| d["isImplicit"] != true) {
            let ((from, to), at, called) = (span(d), start(d), name(d));
            match kind(d) {
                "NamespaceDecl" if called.is_empty() || d["isInline"] == true => self.walk(d, path, end),
                "UsingDirectiveDecl" => self.using.extend(d["nominatedNamespace"]["name"].as_str().map(|of| (path.to_owned(), at, end, of))),
                "CompoundStmt" => {
                    self.bodies.extend(end.is_none().then_some((from, to)));
                    self.walk(d, path, Some(to));
                }
                "ForStmt" => self.walk(d, path, Some(to)),
                "DeclRefExpr" => self.uses.push(d),
                k if k.ends_with("Decl") => {
                    let called = called.rsplit("::").next().unwrap_or(called);
                    let function = ["FunctionDecl", "CXXMethodDecl", "CXXConstructorDecl"].contains(&k);
                    if end.is_some() || k == "ParmVarDecl" {
                        self.local.entry(called).or_default().push((at, end.unwrap_or(to)));
                    } else if k != "CXXConstructorDecl" {
                        self.names.entry(called).or_default().push(Named { path: path.to_owned(), at, function });
                        self.home.extend(d["id"].as_str().map(|id| (id, path.to_owned())));
                    }
                    let record = k.ends_with("RecordDecl");
                    if end.is_none() && (k == "NamespaceDecl" || record) {
                        let inner = format!("{path}{called}::");
                        self.open.push((inner.clone(), (from, to), record));
                        self.walk(d, &inner, None);
                    } else if function {
                        // Parameters count up to the end of the function, and its body is a block of its own.
                        for p in kids(d).filter(|p| p["kind"] == "ParmVarDecl") {
                            self.local.entry(name(p)).or_default().push((start(p), to));
                        }
                        self.walk(d, path, end);
                    } else if d["scopedEnumTag"].is_null() {
                        self.walk(d, path, end);
                    }
                }
                _ => self.walk(d, path, end),
            }
        }
    }

    /// Where CBMC would take another thing for a name than the compiler does, and the name. It looks for names in a function when it has read
    /// all of the file, so it also finds what is declared after the function.
    pub fn misread(&self, tokens: &[(usize, &'a str)]) -> Vec<(usize, &'a str)> {
        let mut out = Vec::new();
        let several = |w: &str| self.names.get(w).is_some_and(|all| all.iter().any(|d| d.path != all[0].path || d.function != all[0].function));
        let inside = |p: usize, (from, to): (usize, usize)| (from..to).contains(&p);
        for (i, &(p, w)) in tokens.iter().enumerate().filter(|(_, t)| several(t.1)) {
            let before = |n: usize| i.checked_sub(n).map_or("", |i| tokens[i].1);
            if before(1) == "." || before(1) == ">" && before(2) == "-" {
                continue;
            }
            let chain = if before(1) == ":" && before(2) == ":" {
                let of = format!("::{}::", before(3));
                let named: Vec<&str> = self.open.iter().map(|o| o.0.as_str()).filter(|o| o.ends_with(&of)).collect();
                if named.is_empty() { vec!["::"] } else { named }
            } else if self.local.get(w).is_some_and(|all| all.iter().any(|l| inside(p, *l))) {
                continue;
            } else {
                self.around(p)
            };
            if self.other(w, p, &chain) {
                out.push((p, w));
            }
        }
        // What clang found, for the rules that look elsewhere, such as in the namespace of an argument.
        for u in &self.uses {
            let (d, p) = (&u["referencedDecl"], span(u).0);
            let (called, Some(home)) = (name(d), self.home(&d["id"])) else { continue };
            let plain = called.starts_with("operator") || tokens.binary_search_by_key(&p, |t| t.0).is_ok_and(|i| tokens[i].1 == called);
            if !plain || u["foundReferencedDecl"]["kind"] == "UsingShadowDecl" {
                continue;
            }
            let all = self.names.get_key_value(called);
            let first = all.and_then(|(_, all)| self.around(p).into_iter().find(|s| all.iter().any(|d| d.path == *s)));
            if let (Some((called, _)), true) = (all, first.is_some_and(|f| f != home)) {
                out.push((p, called));
            }
        }
        out
    }

    /// The namespaces and classes around a place, from the inside to the outside.
    fn around(&self, p: usize) -> Vec<&str> {
        self.open.iter().filter(|o| (o.1.0..o.1.1).contains(&p)).map(|o| o.0.as_str()).rev().chain(["::"]).collect()
    }

    fn other(&self, w: &str, p: usize, chain: &[&str]) -> bool {
        let there = |path: &str| self.names[w].iter().filter(move |d| d.path == path).collect::<Vec<_>>();
        let through = |of: &str| self.names[w].iter().any(|d| d.path.ends_with(&format!("::{of}::")));
        let outside = |from: usize| chain[from..].iter().any(|s| !there(s).is_empty());
        if self.using.iter().any(|(_, at, end, of)| end.is_some_and(|end| (*at..end).contains(&p)) && through(of)) && outside(0) {
            return true;
        }
        for (i, s) in chain.iter().enumerate() {
            let all = there(s);
            // In a function of a class, all of its members count.
            let whole = self.open.iter().any(|o| o.0 == *s && o.2) && self.bodies.iter().any(|b| (b.0..b.1).contains(&p));
            if let Some(seen) = all.iter().find(|d| whole || d.at <= p) {
                return all.iter().any(|d| d.at > p && d.function != seen.function);
            }
            if !all.is_empty() {
                return true;
            }
            if self.using.iter().any(|(path, _, end, of)| end.is_none() && path == s && through(of)) {
                return outside(i + 1);
            }
        }
        false
    }
}

#[test]
fn brackets_around_a_name() {
    let set = |xs: &[&str]| xs.iter().map(|x| (*x).to_owned()).collect();
    let names = Names { types: set(&["K", "both"]), values: set(&["a", "b", "C", "f", "both"]) };
    for (from, to) in [
        ("2*(a)-b", "2* a -b"),
        ("(int)(a) - b", "(int) a  - b"),
        ("2 * (a[b[1]]) - b", "2 *  a[b[1]]  - b"),
        ("x - ( n::C )\n+ 1", "x -   n::C  \n+ 1"),
        ("return (a) * b", "return  a  * b"),
        ("f(a) - b", "f(a) - b"),
        ("(K) - b", "(K) - b"),
        ("(int) - b", "(int) - b"),
        ("if (a) -b;", "if (a) -b;"),
        ("static_cast<int>(a) - b", "static_cast<int>(a) - b"),
        ("(a) / b", "(a) / b"),
        ("\"(a) - b\"", "\"(a) - b\""),
        ("1'0 '(' (a)-b", "1'0 '('  a -b"),
    ] {
        assert_eq!(without_brackets(from, &names).as_deref(), Ok(to), "{from}");
    }
    assert!(without_brackets("(both) - b", &names).is_err());
}
