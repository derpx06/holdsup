//! Just enough JSON for `protocol/PROTOCOL.md`, so that a crate with contracts needs no other dependencies.

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    /// As it was written, so that no digit is lost.
    Number(String),
    String(String),
    List(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    /// A missing field is the same as `null`.
    pub fn get(&self, name: &str) -> &Json {
        match self {
            Json::Object(o) => o.iter().find(|(n, _)| n == name).map_or(&Json::Null, |(_, j)| j),
            _ => &Json::Null,
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Json::String(s) => s,
            _ => "",
        }
    }

    pub fn read(s: &str) -> Option<Json> {
        let mut r = Reader(s.trim());
        r.value().filter(|_| r.0.trim().is_empty())
    }
}

/// Text in quotes.
pub fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out + "\""
}

/// What is left to read.
struct Reader<'a>(&'a str);

impl Reader<'_> {
    fn eat(&mut self, what: &str) -> Option<()> {
        self.0 = self.0.trim_start().strip_prefix(what)?;
        Some(())
    }

    fn value(&mut self) -> Option<Json> {
        self.0 = self.0.trim_start();
        match self.0.chars().next()? {
            'n' => self.eat("null").map(|_| Json::Null),
            't' => self.eat("true").map(|_| Json::Bool(true)),
            'f' => self.eat("false").map(|_| Json::Bool(false)),
            '"' => self.string().map(Json::String),
            '[' => self.items("[", "]", Self::value).map(Json::List),
            '{' => self.items("{", "}", |r| Some((r.string()?, r.eat(":").and_then(|_| r.value())?))).map(Json::Object),
            _ => {
                let end = self.0.find(|c: char| !(c.is_ascii_alphanumeric() || "+-.".contains(c))).unwrap_or(self.0.len());
                let (number, rest) = self.0.split_at(end);
                self.0 = rest;
                number.parse::<f64>().is_ok().then(|| Json::Number(number.into()))
            }
        }
    }

    fn items<T>(&mut self, open: &str, close: &str, item: impl Fn(&mut Self) -> Option<T>) -> Option<Vec<T>> {
        self.eat(open)?;
        let mut out = vec![];
        if self.eat(close).is_some() {
            return Some(out);
        }
        loop {
            out.push(item(self)?);
            if self.eat(",").is_none() {
                return self.eat(close).map(|_| out);
            }
        }
    }

    fn string(&mut self) -> Option<String> {
        self.eat("\"")?;
        let mut units: Vec<u16> = vec![];
        let mut cs = self.0.char_indices();
        loop {
            let (i, c) = cs.next()?;
            let c = match c {
                '"' => {
                    self.0 = &self.0[i + 1..];
                    return String::from_utf16(&units).ok();
                }
                '\\' => match cs.next()?.1 {
                    'u' => {
                        let hex: String = (0..4).map_while(|_| cs.next().map(|c| c.1)).collect();
                        units.push(u16::from_str_radix(&hex, 16).ok()?);
                        continue;
                    }
                    'n' => '\n',
                    't' => '\t',
                    'r' => '\r',
                    'b' => '\u{8}',
                    'f' => '\u{c}',
                    c => c,
                },
                c => c,
            };
            units.extend(c.encode_utf16(&mut [0; 2]).iter());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_the_protocol_sends() {
        let j = Json::read(r#" {"op": "call", "inputs": {"a": [1, -2.5e-3, "18446744073709551615"], "b": null, "c": {}}, "t": true} "#).unwrap();
        assert_eq!(j.get("op").as_str(), "call");
        let n = |s: &str| Json::Number(s.into());
        assert_eq!(*j.get("inputs").get("a"), Json::List(vec![n("1"), n("-2.5e-3"), Json::String("18446744073709551615".into())]));
        assert_eq!(*j.get("inputs").get("missing"), Json::Null);
        assert_eq!(Json::read(&quote("a\"\\\n\u{e9}\u{1f600}")), Some(Json::String("a\"\\\n\u{e9}\u{1f600}".into())));
        assert_eq!(Json::read(r#""\ud83d\ude00""#), Some(Json::String("\u{1f600}".into())));
        for wrong in ["", "{", "[1,]", "tru", "1 2", "\"a", "{\"a\" 1}"] {
            assert_eq!(Json::read(wrong), None, "{wrong}");
        }
    }
}
