//! What the compilers' preprocessor writes: where each line comes from, and what it is made of.

use std::collections::BTreeSet;
use std::path::Path;

/// One line of preprocessed text that comes from the user.
pub struct Line<'a> {
    pub file: String,
    pub line: u32,
    pub text: &'a str,
    /// Where it starts in the preprocessed text.
    pub start: usize,
}

/// `# 12 "file.h" 1 3`: where the lines after it come from.
pub struct Marker {
    line: u32,
    pub file: String,
    pub enters: bool,
    leaves: bool,
    pub system: bool,
}

pub fn marker(line: &str) -> Option<Marker> {
    let (number, rest) = line.strip_prefix("# ")?.split_once(" \"")?;
    let number = number.parse().ok()?;
    let (mut file, mut rest) = (Vec::new(), rest.as_bytes());
    loop {
        match rest {
            [b'"', after @ ..] => {
                let has = |flag: &str| String::from_utf8_lossy(after).split(' ').any(|f| f == flag);
                return Some(Marker { line: number, file: String::from_utf8_lossy(&file).into_owned(), enters: has("1"), leaves: has("2"), system: has("3") });
            }
            [b'\\', a @ b'0'..=b'3', b @ b'0'..=b'7', c @ b'0'..=b'7', after @ ..] => {
                file.push((a - b'0') * 64 + (b - b'0') * 8 + (c - b'0'));
                rest = after;
            }
            [b'\\', c, after @ ..] | [c, after @ ..] => {
                file.push(*c);
                rest = after;
            }
            [] => return None,
        }
    }
}

/// Follows the markers, and knows whether the current file is the user's.
pub struct Files {
    from_user: Vec<bool>,
}

impl Files {
    pub fn new() -> Self {
        Files { from_user: vec![true] }
    }
    pub fn go(&mut self, m: &Marker) {
        if m.enters {
            self.from_user.push(!m.system && !m.file.starts_with('<'));
        } else if m.leaves && self.from_user.len() > 1 {
            self.from_user.pop();
        }
    }
    pub fn user(&self) -> bool {
        self.from_user.last() == Some(&true)
    }
}

/// Code that calls itself part of the system, which `user_lines` leaves out. Real system headers say so from their first line on.
pub fn unseen(text: &str, root: &Path) -> Option<(String, u32, String)> {
    let no = |file: &str, line| Some((file.to_owned(), line, "this file is marked as a system header, so holdsup can't check what it does".to_owned()));
    let mut files = BTreeSet::new();
    let mut files_at = Files::new();
    let (mut at, mut as_system) = (String::new(), false);
    for m in text.lines().filter_map(marker) {
        let special = m.file.starts_with('<');
        // Macros from the system also count as system, but only up to their end.
        if (m.enters || m.leaves) && as_system && files_at.user() {
            return no(&at, 1);
        }
        files_at.go(&m);
        if files_at.user() && !m.system && !special {
            files.insert(m.file.clone());
        }
        (at, as_system) = (m.file, m.system);
    }
    if as_system && files_at.user() {
        return no(&at, 1);
    }
    files.into_iter().find_map(|f| match std::fs::read(root.join(&f)) {
        Ok(t) => renames(&String::from_utf8_lossy(&t)).map(|line| (f, line, "`#line` is not supported, because it hides where code comes from".to_owned())),
        Err(e) => Some((f, 1, format!("holdsup can't read this file, so it can't check what it does: {e}"))),
    })
}

/// The line of a `#line 5 "file"` or `# 5 "file"`, in any spelling. Rather finds one too many, for example in a comment.
fn renames(text: &str) -> Option<u32> {
    let mut whole = String::new();
    // A backslash joins lines, also with spaces after it.
    for l in text.replace("\r\n", "\n").replace("??=", "#").replace("??/", "\\").split_inclusive(['\n', '\r']) {
        match l.trim_end().strip_suffix('\\') {
            Some(start) => whole += start,
            None => whole += l,
        }
    }
    whole.split(['\n', '\r']).zip(1..).find_map(|(l, n)| {
        let hit = l.match_indices(['#', '%']).any(|(i, c)| {
            let before = l[..i].trim_end();
            let Some(mut after) = l[i + 1..].strip_prefix(if c == "%" { ":" } else { "" }).map(str::trim_start) else { return false };
            while let Some((_, rest)) = after.strip_prefix("/*").and_then(|a| a.split_once("*/")) {
                after = rest.trim_start();
            }
            (before.is_empty() || before.ends_with("*/")) && (after.starts_with(|c: char| c.is_ascii_digit()) || after.starts_with("line") || after.starts_with("/*"))
        });
        hit.then_some(n)
    })
}

/// One visit of the preprocessor to a file of the user, with what it left of it.
pub struct Visit<'a> {
    pub file: String,
    /// The visit that this one is a part of.
    pub within: Option<usize>,
    /// Each with its line. Signs that touch are one, such as the `++` in `a++ + b`.
    pub tokens: Vec<(u32, &'a str)>,
    /// Whether it starts in the middle of something, such as a list of numbers.
    pub middle: bool,
}

impl Visit<'_> {
    pub fn inside(&self, other: &Visit, all: &[Visit]) -> bool {
        self.within.is_some_and(|i| std::ptr::eq(&all[i], other) || all[i].inside(other, all))
    }
}

/// Every file of the user in some preprocessed text, as often as something includes it.
pub fn visits<'a>(text: &'a str, own: &Path) -> Vec<Visit<'a>> {
    let mut out: Vec<Visit> = Vec::new();
    // The visits around the current line. `None` for a file of the system or of holdsup.
    let mut around: Vec<Option<usize>> = Vec::new();
    let mut line = 0;
    // The open brackets, each with whether it only belongs to an `extern "C"`.
    let (mut open, mut last): (Vec<bool>, &str) = (vec![], ";");
    for t in text.lines() {
        let Some(m) = marker(t) else {
            let sign = |t: &str| t.len() == 1 && "+-*/%<>=!&|^:.#".contains(t);
            let mut all: Vec<(usize, &str)> = Vec::new();
            for (at, w) in tokens(t) {
                match w {
                    _ if t.starts_with('#') => {}
                    "(" | "[" | "{" => open.push(last.starts_with('"')),
                    ")" | "]" | "}" => _ = open.pop(),
                    _ => {}
                }
                if !t.starts_with('#') {
                    last = w;
                }
                match all.last_mut() {
                    Some(l) if sign(w) && l.0 + l.1.len() == at && l.1.chars().all(|c| sign(&c.to_string())) => l.1 = &t[l.0..=at],
                    _ => all.push((at, w)),
                }
            }
            if let Some(Some(v)) = around.last() {
                out[*v].tokens.extend(all.into_iter().map(|t| (line, t.1)));
            }
            line += 1;
            continue;
        };
        line = m.line;
        if m.leaves && around.len() > 1 {
            around.pop();
        } else if m.enters || around.is_empty() {
            let ours = m.system || m.file.starts_with('<') && !around.is_empty() || Path::new(&m.file).starts_with(own);
            let within = around.iter().rev().find_map(|v| *v);
            around.push((!ours).then_some(out.len()));
            if !ours {
                out.push(Visit { file: m.file, within, tokens: vec![], middle: open.contains(&false) || ![";", "}"].contains(&last) && open.is_empty() });
            }
        }
    }
    out
}

/// The lines of preprocessed text that are neither from the system's files nor from holdsup. What the system's macros made of the
/// user's code is the user's.
pub fn user_lines<'a>(text: &'a str, own: &Path) -> Vec<Line<'a>> {
    let mut out = Vec::new();
    let mut files = Files::new();
    let (mut file, mut line, mut ours, mut start) = (String::new(), 0, true, 0);
    for t in text.split_inclusive('\n') {
        let here = start;
        start += t.len();
        let t = t.trim_end();
        if let Some(m) = marker(t) {
            files.go(&m);
            (line, ours) = (m.line, !files.user() || m.file.starts_with('<') || Path::new(&m.file).starts_with(own));
            file = m.file;
            continue;
        }
        if !ours && !t.is_empty() {
            out.push(Line { file: file.clone(), line, text: t, start: here });
        }
        line += 1;
    }
    out
}

/// The same text without what switches off warnings: `#pragma GCC diagnostic`, and the mark that a macro of the system made a line.
pub fn loud(text: &str) -> String {
    let mut files = Files::new();
    let mut out = String::with_capacity(text.len());
    for t in text.split_inclusive('\n') {
        let line = t.trim_end();
        if let Some(m) = marker(line) {
            files.go(&m);
            if files.user() && m.system && !m.enters && !m.leaves {
                out += line[..=line.rfind('"').unwrap_or(line.len() - 1)].trim_end();
                out.push('\n');
                continue;
            }
        } else if line.trim_start().strip_prefix("#pragma").is_some_and(|p| ["GCC diagnostic", "clang diagnostic"].iter().any(|d| p.split_whitespace().collect::<Vec<_>>().join(" ").starts_with(d))) {
            out.push('\n');
            continue;
        }
        out += t;
    }
    out
}

/// Names, numbers, texts and single other characters, and where each starts.
pub fn tokens(text: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let b = text.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut i = 0;
    while i < b.len() {
        let start = i;
        i += 1;
        if b[start].is_ascii_whitespace() {
            continue;
        }
        if b[start] == b'"' || b[start] == b'\'' {
            while i < b.len() && b[i] != b[start] {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i += 1;
        } else if word(b[start]) {
            // With the quotes of `1'000`.
            while i < b.len() && (word(b[i]) || b[i] == b'\'' && b[start].is_ascii_digit() && b.get(i + 1).is_some_and(|c| word(*c))) {
                i += 1;
            }
        }
        i = i.min(b.len());
        while !text.is_char_boundary(i) {
            i += 1;
        }
        out.push((start, &text[start..i]));
    }
    out
}

/// Why a token, with the one right after it, could be read as something else than it looks like.
pub fn odd(w: &str, next: &str) -> Option<String> {
    let c = w.chars().next()?;
    if c == '\\' || c == '$' || c == '`' || c == '@' || !c.is_ascii() {
        return Some(format!("`{c}` outside of a text is not supported"));
    }
    if w.ends_with('R') && next.starts_with('"') {
        return Some("raw texts, such as `R\"(a)\"`, are not supported".into());
    }
    if [("<", ":"), ("<", "%"), ("%", ":"), (":", ">"), ("%", ">")].contains(&(w, next)) {
        return Some(format!("`{w}{next}` is not supported. Put a space between them, or write the sign that it stands for"));
    }
    let sign = w.match_indices("??").any(|(i, _)| w[i + 2..].starts_with(['=', '/', '\'', '(', ')', '!', '<', '>', '-']));
    sign.then(|| "`??` before a sign is not supported, because some compilers replace it".into())
}

/// Whether a number, a character or a text is written in a way that every compiler reads the same.
pub fn plain_literal(s: &str, kind: &str) -> bool {
    let quoted = |s: &str, q: char| -> Option<usize> {
        // How many characters it has.
        let mut n = 0;
        let mut rest = s.strip_prefix(q)?.strip_suffix(q)?.chars().peekable();
        while let Some(c) = rest.next() {
            n += 1;
            if c != '\\' {
                if !(c.is_ascii_graphic() || c == ' ') {
                    return None;
                }
                continue;
            }
            match rest.next()? {
                'n' | 't' | 'r' | 'a' | 'b' | 'f' | 'v' | '\\' | '\'' | '"' => {}
                '0' if !rest.peek().is_some_and(char::is_ascii_digit) => {}
                'x' => {
                    let digits = std::iter::from_fn(|| rest.next_if(char::is_ascii_hexdigit)).count();
                    if digits != 2 {
                        return None;
                    }
                }
                _ => return None,
            }
        }
        Some(n)
    };
    let digits = |s: &str, f: fn(&u8) -> bool| !s.is_empty() && s.as_bytes().iter().all(f);
    match kind {
        "CharacterLiteral" => quoted(s, '\'') == Some(1),
        "StringLiteral" => tokens(s).iter().filter(|t| !t.1.starts_with('#')).all(|t| quoted(t.1, '"').is_some()),
        "IntegerLiteral" => {
            let end = s.find(['u', 'U', 'l', 'L']).unwrap_or(s.len());
            let (number, suffix) = s.split_at(end);
            let suffix_ok = ["", "u", "l", "ul", "lu", "ll", "ull", "llu"].contains(&suffix.to_ascii_lowercase().as_str()) && !suffix.contains("lL") && !suffix.contains("Ll");
            let number_ok = match number.strip_prefix("0x").or_else(|| number.strip_prefix("0X")) {
                Some(hex) => digits(hex, u8::is_ascii_hexdigit),
                None if number.starts_with("0b") || number.starts_with("0B") => digits(&number[2..], |c| matches!(c, b'0' | b'1')),
                None if number.len() > 1 && number.starts_with('0') => digits(number, |c| (b'0'..=b'7').contains(c)),
                // gcc takes a larger one for an `__int128`, and clang for an `unsigned long`.
                None => digits(number, u8::is_ascii_digit) && (suffix.contains(['u', 'U']) || number.parse::<i64>().is_ok()),
            };
            suffix_ok && number_ok
        }
        "FloatingLiteral" => {
            let s = s.strip_suffix(['f', 'F']).unwrap_or(s);
            // CBMC doesn't read all digits of a very long one.
            s.len() <= 60 && s.bytes().all(|c| c.is_ascii_digit() || matches!(c, b'.' | b'e' | b'E' | b'+' | b'-')) && s.parse::<f64>().is_ok()
        }
        _ => false,
    }
}

/// DBL_MAX and its like, which gcc and clang write as a `long double`.
pub fn limit_of_double(s: &str) -> bool {
    s.strip_suffix(['l', 'L']).and_then(|s| s.parse::<f64>().ok()).is_some_and(|x| [f64::MAX, f64::MIN_POSITIVE, f64::EPSILON, 5e-324].contains(&x))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_renamed_lines_in_any_spelling() {
        for t in ["#line 5", "# 5 \"x\"", " # /* a */ line 5", "/* a\n */ # 5", "%:line 5", "??=line 5", "#\\\nline 5", "# /* a\n */ line 5", "/* # */ # 5", "#li\\ \r\nne 5"] {
            assert!(renames(t).is_some(), "{t}");
        }
        for t in ["int x; // #5", "#include <a.h>", "s = \"#line\";", "#define A(x) #x", " * #12", "x\n% 5", "#if 1"] {
            assert_eq!(renames(t), None, "{t}");
        }
        assert_eq!(renames("a\nb\n#line 5"), Some(3));
    }

    #[test]
    fn literals() {
        for s in ["0", "10", "0x7fFFul", "017", "5LLU", "1u", "0b101", "0B1ul"] {
            assert!(plain_literal(s, "IntegerLiteral"), "{s}");
        }
        for s in ["1'000", "0b12", "0b", "08", "", "0x", "5lul", "5lLu"] {
            assert!(!plain_literal(s, "IntegerLiteral"), "{s}");
        }
        for (s, ok) in [("1.5", true), (".5f", true), ("1e-3", true), ("1.5L", false), ("0x1p3", false), ("1.5i", false), ("1'0.5", false)] {
            assert_eq!(plain_literal(s, "FloatingLiteral"), ok, "{s}");
        }
        for (s, ok) in [("'a'", true), ("'\\n'", true), ("'\\0'", true), ("'\\xff'", true), ("'\\e'", false), ("'ab'", false), ("u'a'", false), ("'\\400'", false), ("'\u{e4}'", false)] {
            assert_eq!(plain_literal(s, "CharacterLiteral"), ok, "{s}");
        }
        for (s, ok) in [("\"a\\n\" \"b\"", true), ("\"\\0a\"", true), ("\"\\1234\"", false), ("\"\\012\"", false), ("L\"a\"", false), ("R\"(a)\"", false)] {
            assert_eq!(plain_literal(s, "StringLiteral"), ok, "{s}");
        }
    }

    #[test]
    fn warnings_stay_on() {
        let t = "# 1 \"a.c\"\n#pragma GCC  diagnostic ignored \"-Wx\"\n# 1 \"s.h\" 1 3\nsys;\n# 3 \"a.c\" 2\nint x = \n# 3 \"a.c\" 3 4\n(5)\n";
        assert_eq!(loud(t), "# 1 \"a.c\"\n\n# 1 \"s.h\" 1 3\nsys;\n# 3 \"a.c\" 2\nint x = \n# 3 \"a.c\"\n(5)\n");
        assert_eq!(user_lines(t, Path::new("/own")).iter().map(|l| l.text).collect::<Vec<_>>(), ["#pragma GCC  diagnostic ignored \"-Wx\"", "int x =", "(5)"]);
    }

    #[test]
    fn reads_names_of_files() {
        let m = marker("# 3 \"a\\\"b\\303\\244.h\" 1 3").unwrap();
        assert_eq!((m.line, m.file.as_str(), m.enters, m.leaves, m.system), (3, "a\"b\u{e4}.h", true, false, true));
        assert!(marker("# define A").is_none() && marker("# 3 \"a").is_none());
    }
}
