//! Texts for people. In a proof, a text is a list of the numbers of its characters, and only the mark `"text"` says that it is one.

use serde_json::{Value as Json, json};
use vir::{Domain, Units};

/// The text with these numbers as code would have it, so that it can't look like something else: what nobody can see, half a character, a byte
/// that is no part of a character, marks that go onto the character before, and whatever is written from right to left, which can move what is
/// around it, are written as numbers. Two different texts never give the same. `None` if a number is no unit of such a text.
pub fn quoted(units: Units, all: &[u32]) -> Option<String> {
    let mut out = String::from("\"");
    match units {
        Units::CodePoints if all.iter().all(|n| *n <= 0x10_FFFF) => all.iter().for_each(|n| put(&mut out, *n, units)),
        Units::Utf16 => {
            // Two halves that belong together are one character, and any other half is on its own.
            let all: Vec<u16> = all.iter().map(|n| (*n).try_into().ok()).collect::<Option<_>>()?;
            char::decode_utf16(all).for_each(|c| put(&mut out, c.map_or_else(|e| e.unpaired_surrogate().into(), u32::from), units));
        }
        Units::Utf8 => {
            let all: Vec<u8> = all.iter().map(|n| (*n).try_into().ok()).collect::<Option<_>>()?;
            for part in all.utf8_chunks() {
                part.valid().chars().for_each(|c| put(&mut out, c.into(), units));
                part.invalid().iter().for_each(|b| out += &format!("\\x{b:02x}"));
            }
        }
        Units::CodePoints => return None,
    }
    out.push('"');
    Some(out)
}

/// Code or a message, in which nothing can look like something else. Everything that is easy to see stays as it is.
pub fn visible(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '"' | '\\' | '\n' | '\t') { out.push(c) } else { put(&mut out, c.into(), Units::CodePoints) }
    }
    out
}

/// A name or a path. It can't end the line that it is in, so nothing in it can look like a line of its own.
pub fn in_line(text: &str) -> String {
    visible(text).replace('\n', "\\n").replace('\t', "\\t")
}

/// The same for what can have more than one line. A mark says which ones belong to it. GitHub would take a line such as `::error::` for a command.
pub fn lines(text: &str) -> String {
    visible(text).replace('\n', "\n      | ")
}

/// Adds one character, or half of one.
fn put(out: &mut String, n: u32, units: Units) {
    // Letters and signs that show nothing, and the blocks of the scripts from right to left.
    let odd = matches!(n, 0x115F | 0x1160 | 0x2800 | 0x3164 | 0xFFA0 | 0x590..=0x8FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFF | 0x10800..=0x10FFF | 0x1E800..=0x1EFFF);
    match char::from_u32(n) {
        Some('\'') => out.push('\''),
        Some(c @ ('"' | '\\')) => out.extend(['\\', c]),
        Some('\n') => out.push_str("\\n"),
        Some('\r') => out.push_str("\\r"),
        Some('\t') => out.push_str("\\t"),
        Some(c) if !odd && c.escape_debug().len() == 1 => out.push(c),
        // JavaScript, Java and C# all read it as its two halves.
        Some(c) if n > 0xFFFF && units == Units::Utf16 => c.encode_utf16(&mut [0; 2]).iter().for_each(|h| out.push_str(&format!("\\u{h:04x}"))),
        _ if n > 0xFFFF => out.push_str(&format!("\\U{n:08x}")),
        _ => out.push_str(&format!("\\u{n:04x}")),
    }
}

/// Inputs as JSON, with quoted texts in place of the lists of numbers that are texts. `crate::check::shown` leaves those as they are.
pub fn inputs(ds: &[(String, Domain)], j: &Json) -> Json {
    readable(&Domain::Record(ds.to_vec()), j)
}

/// The same for a result, from its type as the frontend wrote it.
pub fn result(ty: &Json, j: &Json) -> Json {
    readable(&shape(ty), j)
}

fn readable(d: &Domain, j: &Json) -> Json {
    match (d, j) {
        (Domain::Array { text: Some(units), .. }, Json::Array(xs)) => {
            let codes: Option<Vec<u32>> = xs.iter().map(|x| x.as_u64()?.try_into().ok()).collect();
            codes.and_then(|codes| quoted(*units, &codes)).map_or(j.clone(), Json::String)
        }
        (Domain::Array { elem, .. }, Json::Array(xs)) => xs.iter().map(|x| readable(elem, x)).collect(),
        (Domain::Record(fs), Json::Array(xs)) => fs.iter().zip(xs).map(|(f, x)| readable(&f.1, x)).collect(),
        (Domain::Record(fs), Json::Object(o)) => o.iter().map(|(k, x)| (k.clone(), fs.iter().find(|f| f.0 == *k).map_or(x.clone(), |f| readable(&f.1, x)))).collect(),
        (Domain::Option(d, _), _) => readable(d, j),
        (Domain::Union(vs), Json::Object(o)) => match vs.iter().find(|v| o.get("variant") == Some(&json!(v.0))) {
            // The code gets the value as it is. Only a proof has a name for each kind.
            Some((_, d)) if *d != Domain::Unit => readable(d, &j["value"]),
            Some(_) => j.clone(),
            None => j.clone(),
        },
        _ => j.clone(),
    }
}

/// What a type says about where the texts are.
fn shape(ty: &Json) -> Domain {
    let named = |fs: &Json| fs.as_array().into_iter().flatten().map(|f| (f[0].as_str().unwrap_or("").to_owned(), shape(&f[1]))).collect();
    match ty.as_object().and_then(|o| o.iter().next()).map(|(k, v)| (k.as_str(), v)) {
        Some(("array", a)) => Domain::Array { elem: Box::new(shape(&a["elem"])), min: 0, max: 0, text: Units::of(&a["text"]) },
        Some(("record", fs)) => Domain::Record(named(fs)),
        Some(("option", t)) => Domain::Option(Box::new(shape(t)), None),
        Some(("union", vs)) => Domain::Union(named(vs)),
        _ => Domain::Unit,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::{describe, shown};

    #[test]
    fn a_text_can_not_look_like_something_else() {
        let show = |s: &str| quoted(Units::CodePoints, &s.chars().map(u32::from).collect::<Vec<_>>()).unwrap();
        for (s, wanted) in [
            ("Ada", r#""Ada""#),
            ("", r#""""#),
            ("it's Zoë, 😀", r#""it's Zoë, 😀""#),
            ("the number 5", r#""the number 5""#),
            ("a\", b: \"c", r#""a\", b: \"c""#),
            ("\\n\n\r\t\0\u{1b}[31m\u{7f}\u{85}", r#""\\n\n\r\t\u0000\u001b[31m\u007f\u0085""#),
            // Spaces of other kinds, what has no width, what turns the direction around, marks on the letter before, and letters that show nothing.
            ("\u{a0}\u{2003}\u{2028}\u{200b}\u{feff}\u{ad}", r#""\u00a0\u2003\u2028\u200b\ufeff\u00ad""#),
            ("\u{202e}\u{2066}\u{200f}\u{5d0}\u{627}\u{fb1d}\u{1e900}", r#""\u202e\u2066\u200f\u05d0\u0627\ufb1d\U0001e900""#),
            ("e\u{301}\u{fe0f}\u{e0041}\u{e0100}", r#""e\u0301\ufe0f\U000e0041\U000e0100""#),
            ("\u{3164}\u{115f}\u{ffa0}\u{2800}\u{e000}\u{10ffff}", r#""\u3164\u115f\uffa0\u2800\ue000\U0010ffff""#),
        ] {
            assert_eq!(show(s), wanted);
            // And what prints names leaves it like this.
            assert_eq!(shown(&show(s)), wanted);
            // Without quotes it gets the same ones, unless it is the name of a number.
            assert_eq!(shown(s), if s == "the number 5" { "5" } else { wanted });
            // It is the same text in other units.
            let bytes: Vec<u32> = s.bytes().map(u32::from).collect();
            assert_eq!(quoted(Units::Utf8, &bytes).unwrap(), wanted);
            let halves: Vec<u32> = s.encode_utf16().map(u32::from).collect();
            let wanted = wanted.replace(r"\U0001e900", r"\ud83a\udd00").replace(r"\U000e0041", r"\udb40\udc41").replace(r"\U000e0100", r"\udb40\udd00").replace(r"\U0010ffff", r"\udbff\udfff");
            assert_eq!(quoted(Units::Utf16, &halves).unwrap(), wanted);
        }
        // Two halves stay two halves.
        assert_eq!(quoted(Units::CodePoints, &[0xD83D, 0xDE00]).unwrap(), r#""\ud83d\ude00""#);
        assert_eq!(quoted(Units::CodePoints, &[0x11_0000]), None);
        assert_eq!(quoted(Units::Utf16, &[0x1_0000]), None);
        assert_eq!(quoted(Units::Utf8, &[0x100]), None);
    }

    /// The other way around: what is shown says which units there are.
    #[test]
    fn different_texts_never_look_the_same() {
        fn read(s: &str, units: Units) -> Vec<u32> {
            let mut out = Vec::new();
            let mut rest = s.strip_prefix('"').unwrap().strip_suffix('"').unwrap();
            while let Some(c) = rest.chars().next() {
                let kind = if c == '\\' { rest[1..].chars().next() } else { None };
                let digits = match kind {
                    Some('x') => 2,
                    Some('u') => 4,
                    Some('U') => 8,
                    _ => 0,
                };
                let n = if digits > 0 { u32::from_str_radix(&rest[2..2 + digits], 16).unwrap() } else { u32::from(match kind {
                    Some('n') => '\n',
                    Some('r') => '\r',
                    Some('t') => '\t',
                    Some(k) => k,
                    None => c,
                }) };
                match (units, char::from_u32(n)) {
                    (Units::Utf16, Some(c)) => out.extend(c.encode_utf16(&mut [0; 2]).iter().map(|h| u32::from(*h))),
                    (Units::Utf8, Some(c)) if kind != Some('x') => out.extend(c.encode_utf8(&mut [0; 4]).bytes().map(u32::from)),
                    _ => out.push(n),
                }
                rest = &rest[if kind.is_some() { 2 + digits } else { c.len_utf8() }..];
            }
            out
        }
        let odd = [
            (Units::CodePoints, vec![0x61, 0x22, 0x5C, 0x75, 0x0A, 0xD83D, 0xDE00, 0x1F600, 0x200B, 0x1E900]),
            (Units::Utf16, vec![0x61, 0x22, 0x5C, 0x75, 0x0A, 0xD83D, 0xDE00, 0xD83A, 0xDD00, 0x200B]),
            (Units::Utf8, vec![0x61, 0x5C, 0x78, 0x80, 0xBF, 0xC3, 0xE2, 0xED, 0xF0, 0x9F, 0x98, 0xFF]),
        ];
        for (units, some) in odd {
            for i in 0..some.len().pow(4) {
                let text: Vec<u32> = (0..4).map(|k| some[i / some.len().pow(k) % some.len()]).collect();
                let shown = quoted(units, &text).unwrap();
                assert_eq!(read(&shown, units), text, "{shown}");
            }
        }
        assert_eq!(quoted(Units::Utf16, &[0xD83D, 0xDE00, 0xDE00, 0xD83D]).unwrap(), "\"😀\\ude00\\ud83d\"");
        assert_eq!(quoted(Units::Utf8, &[0xC3, 0xA9, 0xC3, 0xED, 0xA0, 0x80]).unwrap(), "\"é\\xc3\\xed\\xa0\\x80\"");
    }

    #[test]
    fn only_what_is_marked_is_a_text() {
        let text = json!({"array_of": {"int_range": ["32", "126"]}, "min": 0, "max": 12, "text": true});
        let list = json!({"array_of": {"int_range": ["32", "126"]}, "min": 0, "max": 12});
        let d = |j: &Json| vir::parse_domain(j).unwrap();
        let ds = [
            ("s".to_owned(), d(&text)),
            ("n".to_owned(), d(&list)),
            ("all".to_owned(), d(&json!({"array_of": {"option_of": text}, "min": 0, "max": 2}))),
            ("r".to_owned(), d(&json!({"record_of": [["0", text], ["1", list]]}))),
            ("u".to_owned(), d(&json!({"union_of": [["a", text], ["b", list]]}))),
        ];
        let v = json!([65, 100]);
        let j = json!({"s": v, "n": v, "all": [v, null], "r": [v, v], "u": {"variant": "a", "value": v}});
        let ad = json!("\"Ad\"");
        assert_eq!(inputs(&ds, &j), json!({"s": ad, "n": v, "all": [ad, null], "r": [ad, v], "u": ad}));
        let ty = |more: Json| json!({"option": {"record": [["0", {"array": more}], ["1", "int"]]}});
        assert_eq!(result(&ty(json!({"elem": "int", "max": 128, "text": true})), &json!([v, 1])), json!([ad, 1]));
        assert_eq!(result(&ty(json!({"elem": "int", "max": 128})), &json!([v, 1])), json!([v, 1]));

        assert_eq!(describe(&d(&text)), "a text of 0 to 12 characters, each from U+0020 to U+007E");
        assert_eq!(describe(&d(&list)), "a list of 0 to 12 items, each an integer from 32 to 126");
        let of = |lo: &str, hi: &str, min: u32| describe(&d(&json!({"array_of": {"int_range": [lo, hi]}, "min": min, "max": 1, "text": true})));
        assert_eq!(of("0", "1114111", 0), "a text of 0 to 1 characters of any kind, also halves of characters");
        assert_eq!(of("48", "57", 1), "a text of 1 character, each from U+0030 to U+0039");
        // A length is the number of units, which isn't the number of characters for all of them.
        let of = |units: &str, lo: &str, hi: &str| describe(&d(&json!({"array_of": {"int_range": [lo, hi]}, "min": 0, "max": 9, "text": units})));
        assert_eq!(of("utf-16", "32", "126"), "a text of 0 to 9 characters, each from U+0020 to U+007E");
        assert_eq!(of("utf-16", "0", "65535"), "a text of 0 to 9 UTF-16 units of any kind, also halves of characters (one above U+FFFF counts as 2)");
        assert_eq!(of("utf-16", "32", "55296"), "a text of 0 to 9 UTF-16 units, each from U+0020 to U+D800, also halves of characters (one above U+FFFF counts as 2)");
        assert_eq!(of("utf-8", "0", "127"), "a text of 0 to 9 characters, each from U+0000 to U+007F");
        assert_eq!(of("utf-8", "0", "255"), "a text of 0 to 9 bytes of any kind, also broken characters (one above U+007F counts as 2 to 4)");
        assert_eq!(of("utf-8", "32", "128"), "a text of 0 to 9 bytes, each from 0x20 to 0x80, also broken characters (one above U+007F counts as 2 to 4)");
        for units in ["utf-16", "utf-8"] {
            let marked = json!({"array_of": {"int_range": ["32", "126"]}, "min": 0, "max": 12, "text": units});
            assert_eq!(inputs(&[("s".to_owned(), d(&marked))], &json!({"s": v})), json!({"s": ad}));
            assert_eq!(result(&json!({"array": {"elem": "int", "max": 3, "text": units}}), &v), ad);
            assert_eq!((d(&marked).ty(), crate::inputs::count(&d(&marked))), (d(&list).ty(), crate::inputs::count(&d(&list))));
        }
        // It changes nothing about the values.
        assert_eq!((d(&text).ty(), crate::inputs::count(&d(&text))), (d(&list).ty(), crate::inputs::count(&d(&list))));
    }
}
