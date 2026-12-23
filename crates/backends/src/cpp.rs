//! CBMC reads some brackets in C++ as casts. This takes them away.

use serde_json::Value as Json;
use std::collections::BTreeSet;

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
