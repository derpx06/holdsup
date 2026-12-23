//! Finds every `contract!` in the text of a proof file, compiled or not.

/// The code without comments and what stands in quotes. All lines stay where they are.
fn code(text: &str) -> String {
    let t: Vec<char> = text.chars().collect();
    let at = |i: usize| t.get(i).copied().unwrap_or('\0');
    let is_name = |c: char| c == '_' || c.is_alphanumeric();
    let mut out = String::new();
    let mut i = 0;
    while i < t.len() {
        // How far this comment or text goes.
        let mut end = i;
        if at(i) == '/' && at(i + 1) == '/' {
            while end < t.len() && t[end] != '\n' {
                end += 1;
            }
        } else if at(i) == '/' && at(i + 1) == '*' {
            // They can be inside of each other.
            let mut open = 0;
            loop {
                let step = match (at(end), at(end + 1)) {
                    ('/', '*') => 1,
                    ('*', '/') => -1,
                    _ => 0,
                };
                open += step;
                end += if step == 0 { 1 } else { 2 };
                if open == 0 || end >= t.len() {
                    break;
                }
            }
        } else if at(i) == 'r' && (i == 0 || !is_name(at(i - 1)) || (['b', 'c'].contains(&at(i - 1)) && (i == 1 || !is_name(at(i - 2))))) {
            // `r#"..."#`, but not the name `r#match`.
            let marks = t[i + 1..].iter().take_while(|c| **c == '#').count();
            if at(i + 1 + marks) == '"' {
                end = i + 2 + marks;
                while end < t.len() && !(t[end] == '"' && (1..=marks).all(|m| at(end + m) == '#')) {
                    end += 1;
                }
                end += 1 + marks;
            }
        } else if at(i) == '"' || (at(i) == '\'' && (at(i + 1) == '\\' || at(i + 2) == '\'')) {
            // Not a lifetime.
            end = i + 1;
            while end < t.len() && t[end] != t[i] {
                end += if t[end] == '\\' { 2 } else { 1 };
            }
            end += 1;
        }
        if end == i {
            out.push(t[i]);
            i += 1;
        } else {
            // Something has to stand there, or the words around it become one.
            out.push(' ');
            out.extend(t[i..end.min(t.len())].iter().filter(|c| **c == '\n'));
            i = end;
        }
    }
    out
}

/// The words and signs of some code, with their lines.
fn parts(text: &str) -> Vec<(u64, String)> {
    let mut parts: Vec<(u64, String)> = vec![];
    for (n, l) in code(text).lines().enumerate() {
        let mut word = String::new();
        for c in l.chars().chain([' ']) {
            if c == '_' || c.is_alphanumeric() {
                word.push(c);
                continue;
            }
            if !word.is_empty() {
                parts.push((n as u64 + 1, std::mem::take(&mut word)));
            }
            if !c.is_whitespace() {
                parts.push((n as u64 + 1, c.into()));
            }
        }
    }
    parts
}

/// Macros that stand where a contract could, in a file with parts that are not always compiled.
pub fn hidden(text: &str) -> Vec<(u64, String)> {
    const KNOWN: &[&str] = &["contract", "macro_rules", "thread_local"];
    let parts = parts(text);
    let word = |i: usize| parts.get(i).map_or("", |p| &p.1);
    if !parts.iter().any(|p| p.1 == "cfg" || p.1 == "cfg_attr") {
        return vec![];
    }
    // For each open bracket, whether it is one of a `mod name {`.
    let (mut open, mut out): (Vec<bool>, Vec<(u64, String)>) = (vec![], vec![]);
    for i in 0..parts.len() {
        match word(i) {
            "{" | "(" | "[" => open.push(word(i) == "{" && i >= 2 && word(i - 2) == "mod"),
            "}" | ")" | "]" => drop(open.pop()),
            "!" if i > 0 && ["{", "(", "["].contains(&word(i + 1)) && open.iter().all(|m| *m) => {
                // Not `#![allow(unused)]`, and not a value: `const A: u8 = one!();`
                let name = word(i - 1);
                let start = (0..i).rev().find(|j| [";", "}", "{", "]"].contains(&word(*j))).map_or(0, |j| j + 1);
                if name != "#" && !KNOWN.contains(&name) && !(start..i).any(|j| ["=", "const", "static", "let"].contains(&word(j))) {
                    out.push((parts[start].0, name.to_owned()));
                }
            }
            _ => {}
        }
    }
    out
}

/// The line of each `contract!`, with what is wrong if it can't be one.
pub fn contracts(text: &str) -> Vec<(u64, Option<String>)> {
    let mut out = vec![];
    let parts = parts(text);
    for i in (0..parts.len()).filter(|i| parts[*i].1 == "contract") {
        let next = parts.get(i + 1).map_or("", |p| &p.1);
        // `line!()` is where the path starts: `holdsup::contract!`.
        let mut start = i;
        while start >= 2 && parts[start - 1].1 == ":" && parts[start - 2].1 == ":" {
            start -= 2 + usize::from(start >= 3 && parts[start - 3].1.starts_with(|c: char| c == '_' || c.is_alphanumeric()));
        }
        if next == "!" {
            out.push((parts[start].0, None));
        } else if next == "as" {
            out.push((parts[i].0, Some("`contract!` needs its own name here, or a contract that isn't compiled would not be noticed".into())));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_macros_that_could_hide_a_contract() {
        let text = "#![allow(unused)]\nuse super::*;\ncontract!(a, {});\n#[cfg(test)]\nown!(b);\nfn f() { println!(\"\"); }\nmod m {\n    crate::own! { c }\n}\nconst A: u8 = one!();\nmacro_rules! x { () => {} }";
        assert_eq!(hidden(text), [(5, "own".to_owned()), (8, "own".to_owned())]);
        assert_eq!(hidden(&text.replace("#[cfg(test)]", "")), []);
    }

    #[test]
    fn finds_every_contract() {
        let text = "// contract!(a)\n/* /* contract! */\ncontract! */ use holdsup::contract;\n#[cfg(test)]\ncontract!(b, {});\nholdsup::contract! (r#match, { \"contract!(\": x, 'c': '\\'' });\nfn f<'a>(x: &'a str) { r#\"\"contract!(\"#; }\n::holdsup::contract\n!(c); b\"\\\"contract!\"; contract!(d);\nuse holdsup::contract as other;";
        let found = contracts(text);
        assert_eq!(found.iter().map(|f| f.0).collect::<Vec<_>>(), [5, 6, 8, 9, 10]);
        assert_eq!(found.iter().filter(|f| f.1.is_some()).count(), 1);
    }
}
