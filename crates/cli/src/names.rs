//! What a proof file takes from other files, for languages whose rules holdsup can't read.
//!
//! This knows words, brackets, comments and texts, but not the languages. Whatever it isn't sure about counts as a name from elsewhere.

use std::collections::BTreeSet;

/// A proof file without its comments, and with `""` in place of each text.
struct Code {
    text: String,
    /// Where each text is in `text`, and what it says.
    texts: Vec<(usize, String)>,
    /// Texts with code in them, such as `"at most #{MAX}"`.
    mixed: Vec<String>,
}

/// How comments start and end, and what this can't take apart.
fn syntax(dir: &str) -> Option<(&'static str, (&'static str, &'static str), &'static [&'static str])> {
    let none = ("\0", "\0");
    Some(match dir {
        "ruby" => ("#", none, &["\n=begin", "<<~", "<<-", "<<'", "<<\"", "%w", "%W", "%i", "%I", "%q", "%Q", "%r", "%(", "%[", "%{", "`"]),
        "perl" => ("#", none, &["\n=", "<<~", "<<'", "<<\"", "$\"", "$'", "`", "\n__END__", "\n__DATA__"]),
        "php" => ("//", ("/*", "*/"), &["<<<", "?>", "`"]),
        "lua" => ("--", ("--[[", "]]"), &["--[=", "[=["]),
        "elixir" => ("#", none, &["~r", "~R", "~s", "~S", "~w", "~W", "~c", "~C"]),
        "julia" => ("#", ("#=", "=#"), &["`"]),
        "r" => ("#", none, &[]),
        "ocaml" => ("\0", ("(*", "*)"), &["{|"]),
        "haskell" => ("--", ("{-", "-}"), &["-->", "--|", "|--", "#-}\""]),
        "zig" => ("//", none, &["\\\\"]),
        "csharp" => ("//", ("/*", "*/"), &["@\"", "@$\""]),
        "swift" | "rust" => ("//", ("/*", "*/"), &["#\""]),
        "kotlin" | "dart" | "scala" | "c" | "java" => ("//", ("/*", "*/"), &[]),
        _ => return None,
    })
}

const fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || !c.is_ascii()
}

fn read(dir: &str, source: &str) -> Option<Code> {
    let (line, block, odd) = syntax(dir)?;
    let source = source.strip_prefix("<?php").unwrap_or(source).replace("\r\n", "\n");
    if ["\"\"\"", "'''"].iter().chain(odd).any(|o| source.contains(o)) {
        return None;
    }
    // Elsewhere, `'` is around one letter, or part of a name.
    let single = ["ruby", "perl", "php", "lua", "dart", "r", "elixir"].contains(&dir);
    let mut code = Code { text: String::new(), texts: vec![], mixed: vec![] };
    let mut rest = &source[..];
    while let Some(c) = rest.chars().next() {
        if rest.starts_with(block.0) {
            let end = rest[block.0.len()..].find(block.1)?;
            let body = &rest[block.0.len()..][..end];
            // Some languages have comments in comments.
            if body.contains(block.0) {
                return None;
            }
            code.text.push(' ');
            rest = &rest[block.0.len() + end + block.1.len()..];
        } else if (rest.starts_with(line) || dir == "php" && c == '#' && !rest.starts_with("#[")) && !(dir == "perl" && code.text.ends_with('$')) {
            rest = &rest[rest.find('\n').unwrap_or(rest.len())..];
        } else if c == '"' || c == '\'' && single {
            let marked = code.text.ends_with('$');
            // `r"..."` and the like have rules of their own.
            if code.text.ends_with(is_word) && dir != "lua" {
                return None;
            }
            let mut escaped = false;
            let end = rest[1..].char_indices().find(|&(_, x)| {
                let was = std::mem::take(&mut escaped);
                escaped = x == '\\' && !was;
                x == '\n' || !was && x == c
            })?;
            if end.1 == '\n' {
                return None;
            }
            let body = &rest[1..=end.0];
            let holes: &[&str] = match dir {
                "ruby" | "elixir" => &["#{"],
                "perl" => &["$", "@"],
                "php" | "kotlin" | "dart" | "julia" => &["$"],
                "swift" => &["\\("],
                "csharp" if marked => &[""],
                _ => &[],
            };
            if (c == '"' || dir == "dart") && holes.iter().any(|h| body.contains(h)) {
                code.mixed.push(format!("{c}{body}{c}"));
            }
            code.texts.push((code.text.len(), body.to_owned()));
            code.text.push_str("\"\"");
            rest = &rest[end.0 + 2..];
        } else if c == '\'' {
            let letter = if rest[1..].starts_with('\\') { rest.char_indices().skip(3).take(10).find(|x| x.1 == '\'') } else { rest.char_indices().nth(2).filter(|x| x.1 == '\'') };
            if letter.is_some() {
                code.text.push_str("\"\"");
            }
            rest = &rest[letter.map_or(1, |l| l.0 + 1)..];
        } else {
            // A regular expression could have anything in it. After a value, it is a division.
            let value = code.text.trim_end().ends_with(|x: char| is_word(x) || ")]}\"".contains(x));
            if c == '/' && ["ruby", "perl"].contains(&dir) && (!value || code.text.ends_with(' ') && !rest[1..].starts_with(' ')) {
                return None;
            }
            code.text.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    Some(code)
}

/// The start and end of each word. Numbers are none.
fn words(t: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(c) = t[i..].chars().next() {
        let number = c.is_ascii_digit();
        if !is_word(c) {
            i += c.len_utf8();
            continue;
        }
        let end = t[i..].char_indices().find(|&(j, x)| !(is_word(x) || number && x == '.' && t[i + j + 1..].starts_with(|d: char| d.is_ascii_digit()))).map_or(t.len(), |e| i + e.0);
        if !number {
            out.push((i, end));
        }
        i = end;
    }
    out
}

/// Where the bracket that opens at `open` is closed.
fn closing(t: &str, open: usize) -> Option<usize> {
    let mut depth = 0;
    t[open..].char_indices().find_map(|(i, c)| {
        depth += i32::from("([{".contains(c)) - i32::from(")]}".contains(c));
        (depth == 0).then_some(open + i)
    })
}

/// The bracket around the place `at`.
fn around(t: &str, at: usize) -> Option<usize> {
    let mut depth = 0;
    t[..at].char_indices().rev().find_map(|(i, c)| {
        depth += i32::from("([{".contains(c)) - i32::from(")]}".contains(c));
        (depth == 1).then_some(i)
    })
}

/// Words that mean the same in every project: of the languages, of what comes with them, and of holdsup.
const KNOWN: &str = "_ if unless then else elif elsif elseif end and or not xor in is as do of for foreach each while until loop repeat return yield let var val const def fn fun func \
function sub proc lambda my our local static final public private protected internal pub void new this self super true false TRUE FALSE True False nil null NULL none None \
undefined undef missing it match case when switch default break continue begin try catch throw throws rescue raise where with type struct class object enum interface \
extends implements override abstract by inline comptime anytype auto unsigned signed \
int Int int8 int16 int32 int64 i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 isize usize size_t f32 f64 float Float double Double decimal Decimal bool Bool boolean Boolean string String \
char Char byte Byte short long Long number Number integer Integer Numeric BigInt BigInteger BigDecimal Unit \
Math math abs fabs Abs min max Min Max floor Floor ceil Ceil ceiling Ceiling round Round trunc Truncate sqrt Sqrt rem div mod length Length len size Size count Count sum Sum \
all any All Any isNaN is_nan isnan NaN isEmpty is_empty empty contains include includes first last \
contract Contract CONTRACT contracts proofs Proofs proof Proof inputs input requires ensures REQUIRES ENSURES CALL CALL_VOID INT INTS BOOL DOUBLE DOUBLES ANY_DOUBLE UNROLL SECONDS \
unroll seconds may_fail mayFail call returns returned perform name one_of oneOf OneOf array Array arrayOf ArrayOf list List listOf ListOf vec Vec tuple Tuple optional Optional record \
Record timeout Show Range \
INF INFINITY Infinity infinity POSITIVE_INFINITY PHP_INT_MAX PHP_INT_MIN MAX_VALUE MIN_VALUE INT_MAX INT_MIN is_int is_float is_bool is_string is_a zero between to_s toString \
instanceof in_array ifdef ifndef endif define undef namespace template typename sizeof assert std uint32_t int32_t uint64_t int64_t";

/// What a file takes from others, by name, apart from the functions that it is about, which end with `about`. `None` if it can't tell.
// ponytail: goes by how words look. Something of the project that is called like a word in `KNOWN` isn't noticed.
pub fn outside(dir: &str, source: &str, about: &BTreeSet<&str>) -> Option<Vec<String>> {
    let code = read(dir, source)?;
    let t = &code.text[..];
    let is = |list: &[&str]| list.contains(&dir);
    let words = words(t);
    let mut known: BTreeSet<&str> = KNOWN.split_whitespace().collect();
    if dir == "perl" {
        known.extend(["eq", "ne", "lt", "gt", "le", "ge", "cmp", "x", "scalar", "defined", "ref", "keys", "values", "exists"]);
    }

    // Lines that only load something. What comes from holdsup is known, and the rest isn't.
    let mut skip: Vec<(usize, usize)> = Vec::new();
    let mut from = 0;
    for part in t.split_inclusive(['\n', ';']) {
        let range = (from, from + part.len());
        from = range.1;
        let own: Vec<&str> = words.iter().filter(|w| w.0 >= range.0 && w.1 <= range.1).map(|w| &t[w.0..w.1]).collect();
        let Some(first) = own.first() else { continue };
        let starts = ["use", "require", "require_relative", "require_once", "include", "include_once", "import", "open", "using", "library", "module", "package", "namespace", "source"].contains(first)
            && !["<=", ">=", "==", "!=", "=>", "->", "&&", "||", "+", "?"].iter().any(|s| part.contains(s))
            && part.trim_start_matches([' ', '#', '\t']).strip_prefix(first).is_some_and(|r| r.starts_with([' ', '(']));
        let loads = own.iter().any(|w| ["require", "import", "require_file"].contains(w)) && !own.contains(&"return") && part.replace("\"\"", "").chars().all(|c| is_word(c) || " \t\r\n;=()@.,".contains(c));
        if starts || loads {
            let named = |s: &str| s.to_ascii_lowercase().contains("holdsup");
            if own.iter().any(|w| named(w)) || code.texts.iter().any(|x| x.0 >= range.0 && x.0 < range.1 && named(&x.1)) {
                known.extend(own);
            }
            skip.push(range);
        }
    }
    let skipped = |at: usize| skip.iter().any(|r| at >= r.0 && at < r.1);

    let small = |w: &str| w.starts_with(|c: char| c.is_lowercase() || c == '_');
    let last_word = |s: &str| -> usize { s.trim_end_matches(is_word).len() };
    let mut bound: BTreeSet<&str> = BTreeSet::new();
    for &(s, e) in words.iter().filter(|w| !skipped(w.0)) {
        let (w, before, after) = (&t[s..e], t[..s].trim_end_matches(['$', '@', '%', '&', ' ', '\t', '\n']), t[e..].trim_start());
        let starts = |list: &[&str]| list.iter().any(|x| after.starts_with(x));
        let previous = &before[last_word(before)..];
        // In Zig, `.price = ` has nothing in front.
        let member = t[..s].ends_with([':', '\\']) || t[..s].ends_with("->") || t[..s].strip_suffix('.').is_some_and(|b| b.ends_with(|c| is_word(c) || ")]\"".contains(c)));
        let assigned = !member && (after.starts_with('=') && !starts(&["==", "=>", "=~"]) || starts(&[":="]) || starts(&["<-"]) && is(&["haskell", "r", "scala"]));
        // `price: int(0, 9)`, and not `x ? LIMIT : 0`.
        let opens = before.ends_with(['(', '[', '{', ',', '|']);
        let key = after.starts_with(':') && !starts(&["::"]) && (opens || ["val", "var", "let", "const", "final"].contains(&previous)) && !is(&["lua", "haskell", "ocaml", "r", "perl", "c", "java", "julia"]);
        let equals = before.ends_with('=') && !["<=", ">=", "==", "!="].iter().any(|x| before.ends_with(x));
        let arrow = small(w) && starts(&["->", "=>"]) && !is(&["perl", "php", "c", "ruby"]) && (opens || equals || before.ends_with("=>") || before.ends_with('\\'));
        let over = small(w) && after.strip_prefix("in").is_some_and(|r| !r.starts_with(is_word)) && (dir == "swift" && before.ends_with(['{', ',']) || previous == "for");
        let declared = !member && ["val", "var", "let", "const", "final", "local", "my", "our", "def", "fn", "fun", "function", "func", "sub", "struct", "object", "class", "enum"].contains(&previous);
        if assigned || key || arrow || over || declared {
            bound.insert(w);
        }
    }
    let shape = |s: &str| s.chars().all(|c| is_word(c) || " \t\n$%@&*?.|:[]{}=>".contains(c));
    for (open, _) in t.match_indices('(') {
        let Some(close) = closing(t, open).filter(|_| !skipped(open)) else { continue };
        let (before, after) = (t[..open].trim_end(), t[close + 1..].trim_start());
        let at = last_word(before);
        let (name, ahead) = (&before[at..], before[..at].trim_end());
        let maker = |w: &str| ["fn", "fun", "function", "sub", "func", "def", "my", "our", "local", "lambda", "proc"].contains(&w);
        let control = ["if", "while", "for", "foreach", "switch", "unless", "until", "return", "elsif", "elseif", "match", "when", "catch", "and", "or", "not"].contains(&name);
        // `static bool Fine(int x) {`
        let method = !name.is_empty() && !control && ahead.ends_with(|c| is_word(c) || c == '>' || c == ']') && (after.starts_with('{') || after.starts_with("=>")) && is(&["csharp", "java", "c", "dart", "scala", "kotlin", "swift", "rust"]);
        let arrow = name.is_empty() && dir == "dart" && after.starts_with('{') || after.starts_with("=>") && !is(&["perl", "ruby", "php"]) || after.starts_with("->") && !is(&["perl", "php", "c", "ruby"]);
        if !(maker(name) || maker(&ahead[last_word(ahead)..]) || before.ends_with("->") || before.ends_with('\\') || method || arrow && !control) {
            continue;
        }
        if method {
            bound.insert(name);
        }
        // Only the outermost brackets, without `@Range(...)` and the like.
        let mut depth = 0;
        let flat: String = t[open + 1..close]
            .chars()
            .filter(|&c| {
                depth += i32::from("([".contains(c));
                let outer = depth == 0;
                depth -= i32::from(")]".contains(c));
                outer
            })
            .collect();
        for item in flat.split(',') {
            let item = item.split('=').next().unwrap_or("");
            let item = item.split(':').next().unwrap_or("").trim_end();
            let w = &item[last_word(item)..];
            if shape(item) && small(w) {
                bound.extend(t[open..close].match_indices(w).map(|(i, _)| &t[open + i..][..w.len()]).next());
            }
        }
    }
    // `fn result, %{price: price} ->`, `fun result ->`, `\result ->`
    if is(&["elixir", "ocaml", "haskell"]) {
        let starts = words.iter().filter(|w| ["fn", "fun"].contains(&&t[w.0..w.1])).map(|w| w.1).chain(t.match_indices('\\').map(|m| m.0 + 1));
        for s in starts {
            let Some(end) = t[s..].find("->").filter(|e| shape(&t[s..s + e].replace([',', '(', ')'], ""))) else { continue };
            bound.extend(words.iter().filter(|w| w.0 >= s && w.1 <= s + end).map(|w| &t[w.0..w.1]).filter(|w| small(w)));
        }
    }
    // `|result|`
    if is(&["rust", "ruby"]) {
        for (i, _) in t.match_indices('|').filter(|(i, _)| ["{", "do", "(", ",", ":", "="].iter().any(|b| t[..*i].trim_end().ends_with(b))) {
            let Some(end) = t[i + 1..].find('|').filter(|e| shape(&t[i + 1..i + 1 + e].replace(',', ""))) else { continue };
            bound.extend(words.iter().filter(|w| w.0 > i && w.1 <= i + 1 + end).map(|w| &t[w.0..w.1]).filter(|w| small(w)));
        }
    }
    // The macros of C that make a variable.
    if dir == "c" {
        for &(s, e) in &words {
            let which: &[usize] = match &t[s..e] {
                "INT" => &[1],
                "INTS" => &[1, 2],
                "DOUBLES" => &[0, 1],
                "DOUBLE" | "BOOL" | "ANY_DOUBLE" | "CALL" | "CONTRACT" => &[0],
                _ => continue,
            };
            let Some(inner) = t[e..].strip_prefix('(').and_then(|r| r.split([';', '{']).next()) else { continue };
            let parts: Vec<&str> = inner.split([',', ')']).map(str::trim).collect();
            bound.extend(which.iter().filter_map(|&i| parts.get(i)).filter(|p| p.chars().all(is_word)));
        }
    }

    let mut out: Vec<String> = Vec::new();
    let mut add = |s: String| {
        if !out.contains(&s) {
            out.push(s);
        }
    };
    let joined = |at: usize, next: usize| {
        let sign = &t[at..next];
        [".", "::", "?.", "&.", "\\", "::$"].contains(&sign) || sign == "->" && is(&["perl", "php", "c"]) || sign == ":" && dir == "lua"
    };
    let mut i = 0;
    while i < words.len() {
        let mut j = i;
        while j + 1 < words.len() && joined(words[j].1, words[j + 1].0) {
            j += 1;
        }
        let (path, s, e) = (&words[i..=j], words[i].0, words[j].1);
        i = j + 1;
        let (before, after) = (&t[..s], &t[e..]);
        let last = &t[words[j].0..e];
        // Ruby and Elixir write names as `:fee`. Perl takes `{price}` and `price =>` for texts.
        let label = is(&["ruby", "elixir", "julia"]) && before.ends_with(':') && small(last) && !before.ends_with("::") && !before[..s - 1].trim_end().ends_with(|c: char| is_word(c) || ")]\"".contains(c));
        let text = dir == "perl" && (before.ends_with('{') && after.starts_with('}') || path.len() == 1 && after.trim_start().starts_with("=>") && !before.ends_with(['$', '@', '%', '&']));
        if skipped(s) || label || text || about.contains(last) || dir == "ruby" && last == "method" {
            continue;
        }
        let variable = before.ends_with(['$', '@', '%']) && is(&["perl", "php"]);
        // `xs.length` and `.length` after a bracket are about something that was looked at already.
        let fine = path.iter().enumerate().all(|(k, w)| {
            let w = &t[w.0..w.1];
            bound.contains(w) || known.contains(w) && !(k == 0 && variable && !["_", "this"].contains(&w))
        });
        if !fine {
            add(t[s..e].to_owned());
        }
    }
    code.mixed.into_iter().for_each(&mut add);
    Some(out)
}

/// A rule whose name is there twice in one list, where the language keeps the last one and says nothing.
// ponytail: only sees names that are written there as a text, or in Lua as a word.
pub fn twice<'a>(dir: &str, source: &str, rules: &[&'a str]) -> Option<&'a str> {
    let code = read(dir, source)?;
    let t = &code.text[..];
    let mut seen = BTreeSet::new();
    let texts = code.texts.iter().filter_map(|(at, name)| {
        let (before, after) = (t[..*at].trim_end(), t[at + 2..].trim_start());
        let list = match dir {
            "php" if after.starts_with("=>") => around(t, *at)?,
            "lua" | "csharp" if before.ends_with('[') && after.starts_with(']') && after[1..].trim_start().starts_with('=') => around(t, before.len() - 1)?,
            // `.ensures("name")`, in one contract.
            "kotlin" | "dart" | "scala" => {
                let kind = ["ensures(", "requires("].iter().position(|w| before.ends_with(w))?;
                let start = t[..*at].rfind("contract(")?;
                let mut end = closing(t, start + 8)?;
                if t[end + 1..].trim_start().starts_with('{') {
                    end = closing(t, end + 1 + t[end + 1..].find('{')?)?;
                }
                (end > *at).then_some(kind + 2 * start)?
            }
            _ => return None,
        };
        Some((list, name.as_str()))
    });
    let plain = words(t).into_iter().filter(|w| dir == "lua" && t[w.1..].trim_start().starts_with('=') && !t[w.1..].trim_start().starts_with("==") && !t[..w.0].ends_with('.'));
    let plain = plain.filter_map(|w| Some((around(t, w.0)?, &t[w.0..w.1])));
    let found = texts.chain(plain).find(|k| rules.contains(&k.1) && !seen.insert(*k))?;
    rules.iter().find(|r| **r == found.1).copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn about<'a>(names: &[&'a str]) -> BTreeSet<&'a str> {
        names.iter().copied().collect()
    }

    /// The same rule in each language. As it is written in the examples it stands on its own, and with a limit from the code it doesn't.
    #[test]
    fn examples_stand_on_their_own() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        for (dir, file, limit) in [
            ("ruby", "discount_proof.rb", "Shop::MAX"), ("php", "discount.proof.php", "Shop::MAX"), ("lua", "discount_proof.lua", "shop.MAX"), ("perl", "discount.proof.pl", "$Shop::MAX"),
            ("csharp", "Discount.proof.cs", "Shop.Most"), ("kotlin", "Discount.proof.kt", "MAX"), ("dart", "discount_proof.dart", "most"), ("elixir", "discount_proof.exs", "Shop.most()"),
            ("swift", "Discount.proof.swift", "Shop.most"), ("julia", "discount_proof.jl", "MOST"), ("r", "discount_proof.R", "most"), ("scala", "Discount.proof.scala", "Shop.most"),
            ("ocaml", "discount_proof.ml", "Shop.most"), ("haskell", "DiscountProof.hs", "most"), ("zig", "discount.proof.zig", "discount.most"), ("rust", "src/discount_proof.rs", "MOST"),
            ("c", "discount.proof.c", "MOST"), ("java", "src/test/java/shop/DiscountProof.java", "Shop.MOST"),
        ] {
            let text = std::fs::read_to_string(root.join(dir).join(file)).unwrap();
            let about = about(&["apply_discount", "apply_discount_fixed", "applyDiscount", "applyDiscountFixed", "Apply", "ApplyFixed", "apply", "applyFixed", "total", "contradiction", "payments"]);
            assert_eq!(outside(dir, &text, &about), Some(vec![]), "{dir}");
            let name = limit.trim_start_matches('$').trim_end_matches("()");
            for (from, to) in [(">= 0", format!(">= {limit}")), ("1_000_000", limit.to_owned()), ("1000000", limit.to_owned())] {
                if text.contains(from) {
                    assert_eq!(outside(dir, &text.replacen(from, &to, 1), &about), Some(vec![name.to_owned()]), "{dir}: {from}");
                }
            }
        }
    }

    #[test]
    fn what_is_not_clear_counts_as_from_elsewhere() {
        let fee = about(&["fee"]);
        let perl = |rule: &str| outside("perl", &format!("use Holdsup; use Fee; contract \\&Fee::fee, inputs => [n => integer(0, 9)], ensures => ['x' => sub {{ my ($r, %in) = @_; {rule} }}];"), &fee);
        assert_eq!(perl("$r <= 7 * $in{n} + 1.5e3"), Some(vec![]));
        assert_eq!(perl("$r <= $Fee::MAX"), Some(vec!["Fee::MAX".into()]));
        assert_eq!(perl("$r <= $Fee::max"), Some(vec!["Fee::max".into()]));
        assert_eq!(perl("$r <= $max"), Some(vec!["max".into()]));
        assert_eq!(perl("$r <= limit()"), Some(vec!["limit".into()]));
        assert_eq!(perl("\"$r $Fee::MAX\" ne ''"), Some(vec!["\"$r $Fee::MAX\"".into()]));
        assert_eq!(perl("$r =~ /'/ || $r <= $Fee::MAX || 'x'"), None);
        let ruby = |rule: &str| outside("ruby", &format!("require 'holdsup'\nrequire_relative 'fee'\ncontract method(:fee), inputs: {{ n: int(0, 9) }}, ensures: {{ 'x' => ->(r, n:) {{ {rule} }} }}\n"), &fee);
        assert_eq!(ruby("r <= n / 2 && r.abs == r"), Some(vec![]));
        assert_eq!(ruby("r.valid?"), Some(vec!["r.valid".into()]));
        assert_eq!(ruby("r <= (n > 1 ? LIMIT : 0)"), Some(vec!["LIMIT".into()]));
        assert_eq!(ruby("r <= <<~A.size"), None);
        let zig = "const h = @import(\"holdsup\");\nconst fee = @import(\"fee.zig\");\nconst most = fee.most;\npub const x = struct { pub const inputs = .{ .n = h.int(i32, 0, 9) }; };";
        assert_eq!(outside("zig", zig, &fee), Some(vec!["fee.most".into()]));
        let java = "import holdsup.*;\nclass P { @Contract static void f(@Range(min = 0, max = MOST) int n) { if (STRICT) { ensures(\"x\", returned(Fee.fee(n)) >= 0); } } }";
        assert_eq!(outside("java", java, &fee), Some(vec!["MOST".into(), "STRICT".into()]));
        let lua = "local h = require \"holdsup\"\nh.contract(fee, { inputs = { n = h.int(0, 9) }, ensures = { x = function(r) return r <= require(\"fee\").MAX end } })";
        assert_eq!(outside("lua", lua, &fee), Some(vec!["MAX".into()]));
        assert_eq!(outside("cobol", "", &fee), None);
    }

    #[test]
    fn names_that_are_there_twice() {
        let two = |dir: &str, text: &str| twice(dir, text, &["a", "b"]).map(str::to_owned);
        for (dir, twice, fine) in [
            ("php", "contract('f', ensures: ['a' => fn($r) => 1, 'a' => fn($r) => 2]);", "contract('f', requires: ['a' => fn($r) => 1], ensures: ['a' => fn($r) => 2]); // 'a' =>"),
            ("lua", "{ ensures = { [\"a\"] = 1, a = 2 } }", "{ requires = { a = 1 }, ensures = { [\"a\"] = 2, b = 1 } } -- a = 1"),
            ("csharp", "ensures: new() { [\"a\"] = 1, [\"a\"] = 2 }", "requires: new() { [\"a\"] = 1 }, ensures: new() { [\"a\"] = 2 }"),
            ("kotlin", "contract(\"f\") { call { f() }.ensures(\"a\") { it > 0 }.ensures(\"a\") { it < 9 } }", "contract(\"f\") { requires(\"a\") { x }; call { f() }.ensures(\"a\") { y } }\ncontract(\"g\") { call { g() }.ensures(\"a\") { y } }"),
            ("dart", "contract('f', (c) { c.call(() => f())..ensures('a', (r) => r > 0)..ensures('a', (r) => r < 9); });", "contract('f', (c) { c.call(() => f())..ensures('a', (r) => r > 0)..ensures('b', (r) => r < 9); });"),
            ("scala", "contract(\"f\") { call(f()).ensures(\"a\")(_ > 0).ensures(\"a\")(_ < 9) }", "contract(\"f\") { call(f()).ensures(\"a\")(_ > 0) }\ncontract(\"g\") { call(f()).ensures(\"a\")(_ > 0) }"),
        ] {
            assert_eq!((two(dir, twice).as_deref(), two(dir, fine)), (Some("a"), None), "{dir}");
        }
    }
}
