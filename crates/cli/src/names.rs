//! What a proof file takes from other files, for languages whose rules holdsup can't read.
//!
//! This knows words, brackets, comments and texts, but it is no parser of these languages. A name counts as known only for a reason that
//! holds where it stands, and whatever it isn't sure about counts as a name from elsewhere.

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
        "ruby" => ("#", none, &["\n=begin", "<<~", "<<-", "<<'", "<<\"", "%w", "%W", "%i", "%I", "%q", "%Q", "%r", "%(", "%[", "%{", "`", "?#", "?\"", "?'"]),
        "perl" => ("#", none, &["\n=", "<<~", "<<'", "<<\"", "$\"", "$'", "`", "\n__END__", "\n__DATA__"]),
        "php" => ("//", ("/*", "*/"), &["<<<", "?>", "`"]),
        "lua" => ("--", ("--[[", "]]"), &["--[=", "[=["]),
        "elixir" => ("#", none, &["~r", "~R", "~s", "~S", "~w", "~W", "~c", "~C", "?#", "?\"", "?'"]),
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
            // `m#...#` in Perl is a pattern.
            if dir == "perl" && code.text.ends_with(is_word) {
                return None;
            }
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
                "ruby" | "elixir" => &["#{", "#$", "#@"],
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

/// Words of a language, words of holdsup's library for it, and what comes with the language and has members.
///
/// Only what is in here is known without a reason in the file. A word that is missing costs a line to read, and one too many hides a change.
fn given(dir: &str) -> (&'static str, &'static str, &'static str) {
    match dir {
        "ruby" => (
            "if unless then else elsif end and or not in do while until return yield def self true false nil case when begin rescue raise ensure class module is_a lambda proc it",
            "contract int number bool one_of array tuple record optional",
            "Math Float Integer String Array Hash Set Comparable Rational BigDecimal Range NilClass TrueClass FalseClass Struct Data",
        ),
        "php" => (
            "if else elseif and or xor not fn function return use static new null true false NULL TRUE FALSE instanceof isset empty match default foreach for while as is \
             int float string bool array mixed void self const public private readonly class declare strict_types __DIR__ \
             abs max min count strlen floor ceil round intdiv fmod sqrt pow in_array array_sum array_keys array_values array_slice array_reverse array_unique \
             array_key_exists is_int is_float is_string is_bool is_array is_null is_nan is_infinite is_finite str_contains str_starts_with str_ends_with strtolower strtoupper trim implode \
             PHP_INT_MAX PHP_INT_MIN PHP_FLOAT_MAX PHP_FLOAT_EPSILON INF NAN M_PI",
            "contract int number bool oneOf arrayOf tuple record optional",
            "DateTimeImmutable",
        ),
        "lua" => (
            "and or not if then else elseif end function local return nil true false for in do while repeat until break pairs ipairs tostring tonumber type select next",
            "contract int number boolean one_of list tuple record optional source",
            "math string table utf8",
        ),
        "perl" => (
            "if unless else elsif and or not xor eq ne lt gt le ge cmp x sub my local return undef defined ref scalar keys values exists for foreach while until last next use constant \
             abs int length sqrt substr index join split map grep sort reverse push pop shift lc uc sprintf print die wantarray qw",
            "contract integer number bool one_of array tuple record optional",
            "POSIX",
        ),
        "csharp" => (
            "var new null true false is not and or static void class public private internal sealed return if else for foreach in while switch case default typeof when with as const readonly \
             int uint long ulong short ushort byte sbyte double float decimal bool string char object record struct foreach Func IEnumerable IReadOnlyList Nullable \
             Holdsup BigInteger",
            "Contract Proof Proofs Int Number Bool OneOf List Tuple Record Optional",
            "Math MathF BigInteger Double Single Decimal Int32 Int64 UInt32 UInt64 BitConverter String Enumerable StringComparison Array Char int long double string decimal float bool char uint ulong short byte",
        ),
        "kotlin" => (
            "val var const by fun if else when is in as return null true false this it for while do object class data enum private internal \
             Int Long Double Float Boolean String Char Byte Short UInt ULong Any Unit List Map Set Pair Triple BigInteger listOf setOf mapOf pairOf arrayOf intArrayOf minOf maxOf",
            "proofs contract int long bigInteger number boolean oneOf list tuple record optional make requires mayFail call ensures",
            "Int Long Double Float Math BigInteger Char String",
        ),
        "dart" => (
            "final var const if else for in while return null true false is as void late required switch case default bool int double num String List Map Set BigInt Object dynamic",
            "contract integer bigInt number boolean oneOf list tuple record optional",
            "double int BigInt num String List",
        ),
        "elixir" => (
            "fn end do if else unless case cond when and or not in true false nil def defp defmodule for with is_integer is_float is_number is_binary is_boolean is_atom is_list is_map is_tuple is_nil is_struct \
             abs length rem div max min round trunc floor ceil elem tuple_size map_size hd tl to_string struct __DIR__",
            "contract int number boolean one_of list tuple record optional",
            "Enum String List Map Float Integer Tuple Keyword Kernel MapSet Range Stream",
        ),
        "swift" => (
            "let var in if else guard for while return func static enum struct class nil true false is as try throws self where switch case default some any private public \
             Int UInt Int8 Int16 Int32 Int64 UInt8 UInt16 UInt32 UInt64 Double Float Bool String Character Array Set Dictionary abs min max zip stride",
            "contract contracts Proof int number bool oneOf array tuple record optional",
            "Int UInt Int8 Int16 Int32 Int64 UInt8 UInt16 UInt32 UInt64 Double Float Character",
        ),
        "julia" => (
            "function end if else elseif for in while begin let do return const local true false nothing missing isa where \
             Int Int8 Int16 Int32 Int64 UInt8 UInt16 UInt32 UInt64 Float32 Float64 BigInt BigFloat Bool String Symbol Char Vector Tuple Inf NaN pi \
             abs length max min rem div mod fld cld round floor ceil sqrt sum all any isempty isnan isinf isfinite iszero sort issorted first last string something endswith startswith isnothing \
             eachindex typemax typemin zero one isapprox",
            "contract int number bool one_of list record optional tuple_of",
            "Base",
        ),
        "r" => (
            "function if else for in while return TRUE FALSE NULL NA Inf NaN T F \
             abs all any c length max min nchar round floor ceiling sqrt sum identical isTRUE isFALSE seq_along seq_len rev sort unique diff names list paste startsWith endsWith bitwAnd xor \
             is.null is.na is.nan is.numeric is.character is.logical is.double is.integer sprintf is.finite is.infinite all.equal as.integer as.numeric as.character stopifnot",
            "contract int number bool one_of list_of tuple record optional",
            "base",
        ),
        "scala" => (
            "val var def if then else for yield do while return true false null match case new object extends with given using this class trait \
             Int Long Double Float Boolean String Char Byte Short BigInt BigDecimal Any Unit List Seq Set Map Vector Array Option Some None Nil Right Left Either",
            "Proofs contract input int long bigInt number boolean oneOf list tuple record make optional requires mayFail call ensures",
            "Int Long Double Float Math BigInt BigDecimal List Seq Vector Array Option Set Map Char",
        ),
        "ocaml" => (
            "let in fun function match with if then else begin end rec and or not true false mod land lor lxor lsl lsr asr of when ref \
             int float bool string char list array option unit order Some None Ok Error abs abs_float min max fst snd infinity neg_infinity nan max_int min_int float_of_int int_of_float sqrt floor ceil truncate \
             compare succ pred string_of_int",
            "contract input int any_int int64 number any_number bool one_of cases list array tuple tuple3 optional map record call ensures requires may_fail Show",
            "Show List Array String Int64 Int32 Option Float Int Char Fun Seq Bool Stdlib",
        ),
        "haskell" => (
            "let in where if then else case of do True False Just Nothing Left Right LT EQ GT Int Integer Double Float Bool String Char Word Maybe Either IO instance type data newtype \
             abs min max length sum product all any and or not elem notElem null head last reverse fst snd rem mod div quot fromIntegral toInteger truncate round floor ceiling isNaN isInfinite sqrt \
             show compare signum negate minBound maxBound maybe either id otherwise even odd map filter zip fromMaybe isSuffixOf isPrefixOf isJust isNothing sort newIORef readIORef return pure",
            "Contract Check contract contracts input requires ensures mayFail returns perform Domain int anyInt integer number anyNumber bool oneOf cases list tuple tuple3 optional record field Value toJson object",
            "Prelude",
        ),
        "zig" => (
            "const var pub fn struct return if else for while switch and or orelse catch try null undefined true false comptime inline anytype error unreachable enum union usingnamespace \
             bool void type usize isize i8 i16 i32 i64 i128 u1 u8 u16 u32 u64 u128 f32 f64 comptime_int comptime_float",
            "int anyInt number any_number boolean oneOf list record optional",
            "",
        ),
        "rust" => (
            "let mut if else match for in while loop return fn const static pub move ref as true false Some None Ok Err matches vec assert debug_assert \
             bool char str String Vec Option Result Box i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f32 f64 \
             holdsup crate cfg test feature allow",
            "contract any array option vec",
            "i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f32 f64 char std core String Vec",
        ),
        "c" => (
            "if else for while do return switch case default break continue goto typedef sizeof static const constexpr auto void int long short char unsigned signed float double bool _Bool struct union enum true false NULL nullptr \
             template typename decltype static_cast noexcept inline define undef ifdef ifndef if endif elif defined include pragma once __cplusplus noreturn \
             size_t ssize_t ptrdiff_t int8_t int16_t int32_t int64_t uint8_t uint16_t uint32_t uint64_t intptr_t uintptr_t \
             INT8_MIN INT8_MAX INT16_MIN INT16_MAX INT32_MIN INT32_MAX INT64_MIN INT64_MAX UINT8_MAX UINT16_MAX UINT32_MAX UINT64_MAX SIZE_MAX \
             INT_MIN INT_MAX UINT_MAX LONG_MIN LONG_MAX ULONG_MAX LLONG_MIN LLONG_MAX ULLONG_MAX SHRT_MIN SHRT_MAX CHAR_MIN CHAR_MAX CHAR_BIT DBL_MAX DBL_MIN DBL_EPSILON INFINITY NAN \
             abs labs fabs fmin fmax floor ceil round trunc sqrt fmod isnan isinf isfinite strlen strcmp strncmp memcmp memcpy memset strcpy malloc free assert",
            "CONTRACT INT BOOL DOUBLE ANY_DOUBLE INTS DOUBLES REQUIRES CALL CALL_VOID ENSURES UNROLL SECONDS",
            "std",
        ),
        "java" => (
            "if else for while do return switch case default break continue new null true false this static final void class public private protected record try catch finally throw throws instanceof var yield enum \
             int long short byte char float double boolean String Integer Long Double Float Boolean Character Object List Map Set Optional BigInteger BigDecimal \
             IllegalArgumentException ArithmeticException RuntimeException Exception ArrayIndexOutOfBoundsException NullPointerException IllegalStateException Override SuppressWarnings",
            "Contract Range Size DoubleRange requires ensures returned",
            "Integer Long Double Float Short Byte Character Boolean Math StrictMath String Arrays Objects List Map Set Optional BigInteger BigDecimal",
        ),
        _ => ("", "", ""),
    }
}

/// What is asked of numbers, texts and lists after a dot. Its own list, because without the dot these can be functions of the project.
const MEMBERS: &str = "abs length len size count Length Count magnitude sign sum min max minimum maximum first last isEmpty is_empty empty isNotEmpty contains Contains include includes \
starts_with ends_with startsWith endsWith StartsWith EndsWith hasPrefix hasSuffix start_with end_with isNaN isNan is_nan nan isInfinite infinite is_infinite isFinite finite is_finite \
even odd isEven isOdd zero positive negative nil is_some is_none is_ok is_err is_some_and is_none_or unwrap unwrap_or some Some None is_a \
all any none every All Any allSatisfy forall exists filter map indices windows iter into_iter sort sorted reverse reversed uniq distinct values keys key \
toString to_s to_i to_f to_a toInt toLong toDouble toFloat toSet toList getOrElse get isDefined nonEmpty equals eql compareTo compare CompareTo Equals fetch dig \
round floor ceil trunc truncate remainder rem mod div divmod pow sqrt clamp coerceIn coerceAtMost coerceAtLeast infinity Infinity NaN MAX_VALUE MIN_VALUE one two bitPattern bitCount \
toRawBits format sub lowercase uppercase lower upper trim substring charAt chars bytes HasValue Value Item1 Item2 Item3 _1 _2 _3 second third int64 wrapping_add checked_add checked_mul checked_sub";

/// What is also asked of `Math`, `Double` and the like, in languages where a project can add to those.
const NUMERIC: &str = "ONE ZERO PI E pi Abs Min Max Floor Round exp log log2 log10 sin cos tan pow hypot cbrt huge maxinteger mininteger tointeger type fmod Sqrt Pow Parse MinValue MaxValue PositiveInfinity NegativeInfinity Epsilon IsNaN \
IsInfinity IsFinite DoubleToInt64Bits Int64BitsToDouble Sign Truncate Ceiling Zero One MinusOne NaN NEGATIVE_INFINITY POSITIVE_INFINITY EPSILON INFINITY NAN MAX MIN DIG MinPositiveValue ulp valueOf fromBits \
greatestFiniteMagnitude leastNonzeroMagnitude";

/// Functions that make a range for an input.
const RANGES: &str = "int Int integer long bigInt bigInteger int64 number Number bool Bool boolean one_of oneOf OneOf cases array arrayOf list List list_of vec tuple Tuple tuple3 tuple_of record Record \
optional Optional option any any_int anyInt any_number anyNumber";

/// Modules that come with the languages.
const COMES_WITH: &str = "java. javax. kotlin. scala. dart: System System. Foundation Darwin Glibc std std:: core:: Data.List Data.Maybe Data.IORef Data.Char Data.Int Data.Word Data.Bits Data.Ratio Control.Monad \
Numeric List::Util Scalar::Util POSIX Math::BigInt Math::BigFloat Data::Dumper LinearAlgebra Statistics Printf Dates Test set bigdecimal bigdecimal/util date time json strict warnings utf8 constant lib parent feature";

/// How far something reaches.
#[derive(Clone, Copy, PartialEq)]
enum Till {
    /// One expression, or one block in `{}`.
    Expression,
    /// The rest of the block that it is in.
    Block,
    /// The lines that are further in than the one it starts in.
    Lines,
    /// Up to the `end` that belongs to it, with this many already open.
    End(i32),
}

/// Something that the file itself says: a name, with `$` in front if it is a variable of Perl or PHP, and where that holds.
struct Bound<'a> {
    name: &'a str,
    variable: bool,
    from: usize,
    to: usize,
}

struct File<'a> {
    dir: &'a str,
    t: &'a str,
    words: Vec<(usize, usize)>,
}

fn small(w: &str) -> bool {
    w.starts_with(|c: char| c.is_lowercase() || c == '_')
}

fn last_word(s: &str) -> &str {
    &s[s.trim_end_matches(is_word).len()..]
}

/// Only names, and what can be around them in a pattern.
fn shape(s: &str) -> bool {
    s.chars().all(|c| is_word(c) || " \t\n$%@&*?.,|:()[]{}=>~".contains(c))
}

fn single_equals(after: &str) -> bool {
    after.starts_with('=') && !["==", "=>", "=~"].iter().any(|x| after.starts_with(x)) || after.starts_with(":=")
}

impl<'a> File<'a> {
    fn is(&self, list: &[&str]) -> bool {
        list.contains(&self.dir)
    }

    fn inside(&self, from: usize, to: usize) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.words[self.words.partition_point(|w| w.0 < from)..].iter().copied().take_while(move |w| w.1 <= to)
    }

    fn indent(&self, at: usize) -> usize {
        let line = &self.t[self.t[..at].rfind('\n').map_or(0, |n| n + 1)..];
        line.len() - line.trim_start_matches([' ', '\t']).len()
    }

    /// Whether a statement starts at `at`.
    fn starts(&self, at: usize) -> bool {
        let before = self.t[..at].trim_end_matches([' ', '\t', '$', '@', '%']);
        before.is_empty() || before.ends_with(['\n', ';', '{', '}']) || self.is(&["ruby", "elixir", "lua", "julia"]) && ["do", "then", "else", "begin"].contains(&last_word(before)) || self.dir == "elixir" && before.ends_with("->")
    }

    /// The word or brackets that a `{` or `(` belongs to: `switch` in `switch (x) {`.
    fn owner(&self, open: usize) -> &'a str {
        let mut before = self.t[..open].trim_end();
        if self.t[open..].starts_with('{') && before.ends_with(')') {
            before = around(self.t, before.len() - 1).map_or("", |o| self.t[..o].trim_end());
        }
        last_word(before)
    }

    fn end(&self, at: usize, till: Till) -> usize {
        self.end_of(at, at, till)
    }

    /// The same for something that was started at `begun`, in a line before.
    fn end_of(&self, begun: usize, at: usize, till: Till) -> usize {
        let t = self.t;
        let line = self.indent(begun);
        let blocks = !self.is(&["haskell", "ocaml", "lua", "elixir", "julia"]);
        let layout = self.is(&["ruby", "elixir", "julia", "haskell", "ocaml", "scala"]);
        let mut open = if let Till::End(n) = till { n } else { 0 };
        let (mut depth, mut something, mut lines, mut skip) = (0, false, None, at);
        for (i, c) in t[at..].char_indices().map(|(i, c)| (at + i, c)) {
            if i < skip {
                continue;
            }
            match c {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => {
                    depth -= 1;
                    if depth < 0 {
                        return i;
                    }
                    if depth == 0 && c == '}' && blocks && till == Till::Expression {
                        return i + 1;
                    }
                }
                ',' | ';' if depth == 0 && till == Till::Expression => return i,
                '\n' if depth == 0 => {
                    let next = t[i..].trim_start();
                    let on = self.dir == "ocaml" && next.starts_with("in") && !next[2..].starts_with(is_word);
                    let next = self.indent(t.len() - next.len());
                    let first = *lines.get_or_insert(next);
                    if something && !on && (till == Till::Lines && next < first || matches!(till, Till::Expression | Till::Lines) && next <= line || till == Till::Block && layout && next < line) {
                        return i;
                    }
                }
                _ if depth == 0 && is_word(c) => {
                    let word = &t[i..][..t[i..].find(|x| !is_word(x)).unwrap_or(t.len() - i)];
                    skip = i + word.len();
                    let opens = match self.dir {
                        "lua" => ["function", "if", "do"].contains(&word),
                        "julia" => ["function", "if", "for", "while", "begin", "do", "let", "try", "quote", "struct"].contains(&word),
                        "elixir" => word == "fn" || word == "do" && !t[skip..].starts_with(':'),
                        "ocaml" => word == "let",
                        _ => false,
                    };
                    open += i32::from(opens);
                    let shuts = word == "end" && self.is(&["lua", "julia", "elixir"]) || word == "in" && self.dir == "ocaml" && till == Till::Expression;
                    if shuts {
                        open -= 1;
                        if open < 0 || open == 0 && matches!(till, Till::End(_)) {
                            return i;
                        }
                    }
                    if self.dir == "ruby" && word == "end" && lines.is_none() || self.dir == "lua" && till == Till::Expression && something && ["local", "return"].contains(&word) {
                        return i;
                    }
                }
                _ => {}
            }
            something |= !c.is_whitespace();
        }
        t.len()
    }

    /// What `f(x) = ` or `(x) =>` calls its inputs, for the brackets that open at `open`.
    fn parameters(&self, open: usize, close: usize) -> Vec<(usize, usize)> {
        let t = self.t;
        let (mut out, mut from) = (Vec::new(), open + 1);
        while from < close {
            let mut depth = 0;
            let comma = t[from..close].char_indices().find(|&(_, c)| {
                depth += i32::from("([{".contains(c)) - i32::from(")]}".contains(c));
                depth == 0 && c == ','
            });
            let to = comma.map_or(close, |x| from + x.0);
            let item = &t[from..to];
            if item.trim_start().starts_with(['(', '{', '[', '%']) {
                out.extend(self.inside(from, to).filter(|w| shape(item) && !self.label(w.0, w.1)));
            } else {
                // Without `= 5`, `: Int` and the like. In `@Range(min = 0) int n` the `=` is in brackets.
                let mut depth = 0;
                let cut = item.char_indices().find(|&(_, c)| {
                    depth += i32::from("([{".contains(c)) - i32::from(")]}".contains(c));
                    depth == 0 && (c == '=' || c == ':')
                });
                let to = cut.map_or(to, |x| from + x.0);
                out.extend(self.inside(from, to).last().filter(|w| t[w.1..to].chars().all(|c| " \t\n[]".contains(c)) && !t[..w.0].ends_with('.')));
            }
            from = to.max(comma.map_or(close, |x| from + x.0)) + 1;
        }
        out.retain(|w| small(&t[w.0..w.1]));
        out
    }

    /// The name of an input, of a part of a record or of a setting, as in `price: int(0, 9)`. Nothing is read from it.
    fn label(&self, s: usize, e: usize) -> bool {
        let t = self.t;
        let (before, after) = (t[..s].trim_end(), t[e..].trim_start());
        let place = around(t, s).map(|o| t.as_bytes()[o]);
        if self.dir == "zig" && t[..s].ends_with('.') && !t[..s - 1].ends_with(|c| is_word(c) || ")]\"*?".contains(c)) {
            return single_equals(after);
        }
        if self.dir == "ocaml" && t[..s].ends_with(['~', '?']) && t[e..].starts_with(':') {
            return true;
        }
        if !before.ends_with(['(', '[', '{', ',', ';']) {
            return false;
        }
        if t[e..].starts_with(':') && !after.starts_with("::") && !after.starts_with(":=") {
            // `f(price:)` in Ruby is short for `f(price: price)`.
            let short = self.dir == "ruby" && after[1..].trim_start().starts_with([',', ')', '}']);
            // `[most: 1]` is a list of names in some languages, and in others it takes a value from `most`.
            return !short && (self.is(&["ruby", "elixir", "php", "csharp", "rust", "zig"]) || self.is(&["dart", "swift"]) && place == Some(b'('));
        }
        let opens = match self.dir {
            "lua" | "ocaml" | "haskell" => b'{',
            "r" | "julia" | "kotlin" | "scala" | "java" => b'(',
            "csharp" => return single_equals(after) && place.is_some(),
            _ => return false,
        };
        place == Some(opens) && single_equals(after)
    }

    /// The sign in front of a variable in Perl and PHP, which is a part of its name.
    fn variable(&self, s: usize) -> bool {
        let before = &self.t[..s];
        let value = |b: &str| b.trim_end().ends_with(|c: char| is_word(c) || ")]}\"".contains(c));
        self.is(&["perl", "php"]) && (before.ends_with('$') || self.dir == "perl" && (before.ends_with('@') || before.strip_suffix('%').is_some_and(|b| !value(b))))
    }

    /// Everything that the file itself gives a name to, and where that holds.
    fn bound(&self) -> Vec<Bound<'a>> {
        let t = self.t;
        let mut out: Vec<Bound> = Vec::new();
        let mut bind = |w: (usize, usize), from: usize, to: usize| out.push(Bound { name: &t[w.0..w.1], variable: self.variable(w.0), from, to });
        let everywhere = |s: usize| around(t, s).map_or((0, t.len()), |o| (o + 1, closing(t, o).unwrap_or(t.len())));
        let controls = ["if", "while", "for", "foreach", "switch", "using", "try", "catch", "until", "unless", "elsif", "elseif", "with"];
        // After `let x = 5`. `x` isn't known in `5` yet.
        let after = |s: usize, e: usize| {
            let set = self.end(e, Till::Expression);
            match around(t, s).filter(|&o| controls.contains(&self.owner(o)) && t[o..].starts_with('(')).and_then(|o| closing(t, o)) {
                Some(close) => (set, self.end(close + 1, Till::Expression)),
                None => (set, self.end_of(s, set + usize::from(t[set..].starts_with([',', ';'])), Till::Block)),
            }
        };
        let declares: &[&str] = match self.dir {
            "php" => &["const", "static"],
            "lua" => &["local"],
            "perl" => &["my", "state"],
            "csharp" => &["var"],
            "kotlin" | "scala" => &["val", "var"],
            "dart" => &["final", "var", "const"],
            "swift" => &["let", "var"],
            "julia" => &["const", "local"],
            "haskell" => &["let"],
            "zig" => &["const", "var"],
            "rust" => &["let", "const", "static"],
            "java" => &["var"],
            _ => &[],
        };
        let functions: &[&str] = match self.dir {
            "ruby" | "scala" => &["def"],
            "elixir" => &["def", "defp"],
            "php" | "lua" | "julia" => &["function"],
            "perl" => &["sub"],
            "kotlin" => &["fun"],
            "swift" => &["func"],
            "zig" | "rust" => &["fn"],
            _ => &[],
        };
        let types: &[&str] = match self.dir {
            "ruby" => &["class", "module"],
            "php" => &["class", "interface", "trait", "enum"],
            "csharp" | "java" => &["class", "struct", "enum", "interface", "record"],
            "kotlin" => &["class", "object", "interface"],
            "dart" => &["class", "enum", "mixin"],
            "scala" => &["class", "object", "trait", "enum"],
            "swift" => &["class", "struct", "enum", "protocol"],
            "rust" => &["struct", "enum", "trait"],
            "julia" => &["struct"],
            "elixir" => &["defmodule"],
            "c" => &["class", "struct", "enum", "union"],
            _ => &[],
        };
        let typed = self.is(&["c", "csharp", "java", "dart"]);

        for (i, &(s, e)) in self.words.iter().enumerate() {
            let (w, before, next) = (&t[s..e], t[..s].trim_end(), t[e..].trim_start());
            let previous = last_word(before);
            let member = before.ends_with('.') || t[..s].ends_with("::") || t[..s].ends_with("->");
            let assigned = single_equals(next) || next.starts_with("<-") && self.is(&["r", "haskell"]);
            if member {
                continue;
            }
            if types.contains(&previous) && (self.dir != "c" || next.starts_with(['{', ':'])) || functions.contains(&previous) {
                let (from, to) = everywhere(s);
                bind((s, e), from, to);
            } else if declares.contains(&w) && !(self.dir == "dart" && next.starts_with(['[', '{'])) {
                // The names, up to `=`, `by`, a type or the end of the line.
                let mut depth = 0;
                let rest = &t[e..];
                let stop = rest.char_indices().find(|&(k, c)| {
                    // `for my $x (...)`
                    let list = depth == 0 && c == '(' && k > 1 && !self.is(&["rust", "scala"]);
                    depth += i32::from("([{".contains(c)) - i32::from(")]}".contains(c));
                    depth <= 0 && ("=:;\n".contains(c) || depth < 0 || rest[k..].starts_with(" by ") || rest[k..].starts_with(" in ")) || list
                });
                let to = stop.map_or(t.len(), |x| e + x.0);
                if w == "let" && self.dir == "haskell" || !shape(&t[e..to]) {
                    continue;
                }
                let mut names: Vec<_> = self.inside(e, to).filter(|x| !functions.contains(&&t[x.0..x.1]) && !["mut", "extern", "lazy", "comptime"].contains(&&t[x.0..x.1])).collect();
                if typed && !t[e..to].trim_start().starts_with('(') || self.is(&["php", "zig"]) {
                    names = names.last().copied().into_iter().collect();
                } else if names.len() > 1 || t[e..to].contains('(') {
                    names.retain(|x| small(&t[x.0..x.1]));
                }
                // `if let x = y {`, `for my $x (...) {`
                let (from, to) = if controls.contains(&previous) || previous == "case" {
                    let from = self.end(to, Till::Expression);
                    let body = t[to..from].find('{').map_or(from, |b| to + b);
                    (body, from)
                } else {
                    after(s, to)
                };
                names.into_iter().for_each(|x| bind(x, from, to));
            } else if self.dir == "ocaml" && ["let", "and"].contains(&w) {
                let mut names: Vec<_> = Vec::new();
                let mut depth = 0;
                let Some(to) = t[e..].char_indices().find(|&(_, c)| {
                    depth += i32::from("([{".contains(c)) - i32::from(")]}".contains(c));
                    depth == 0 && c == '='
                }) else { continue };
                let to = e + to.0;
                if shape(&t[e..to]) {
                    names.extend(self.inside(e, to).filter(|x| t[x.0..x.1] != *"rec" && small(&t[x.0..x.1]) && !t[..x.0].trim_end().ends_with(':')));
                }
                let set = self.end(to + 1, Till::Expression);
                let block = self.end_of(s, set + if t[set..].starts_with("in") { 2 } else { 0 }, Till::Block);
                let several = t[e..to].trim_start().starts_with(['(', '{']);
                for (k, x) in names.into_iter().enumerate() {
                    if k == 0 || several { bind(x, set, block) } else { bind(x, to, set) }
                }
            } else if self.dir == "c" && previous == "define" {
                let line = t[e..].find('\n').map_or(t.len(), |n| e + n);
                bind((s, e), line, t.len());
                if let Some(close) = t[e..].starts_with('(').then(|| closing(t, e)).flatten() {
                    self.parameters(e, close).into_iter().for_each(|p| bind(p, e, line));
                }
            } else if self.dir == "haskell" && (self.starts(s) || ["let", "where"].contains(&previous)) {
                // `most = 5`, `fine x y = x <= y`, `price <- input ...`
                let line = e + t[e..].find('\n').unwrap_or(t.len() - e);
                if next.starts_with("<-") {
                    let (from, to) = after(s, e);
                    bind((s, e), from, to);
                } else if let Some(equals) = t[e..line].find('=').map(|x| e + x).filter(|&x| single_equals(&t[x..]) && shape(&t[e..x]) && !t[..x].ends_with(['<', '>', '/', '|'])) {
                    let to = if self.indent(s) == 0 { (0, t.len()) } else { (s, self.end(s, Till::Block)) };
                    bind((s, e), to.0, to.1);
                    let end = self.end(equals, Till::Expression);
                    let equals = t[e..equals].find('|').map_or(equals, |x| e + x);
                    self.inside(e, equals).filter(|p| small(&t[p.0..p.1])).for_each(|p| bind(p, equals, end));
                }
            } else if self.is(&["ruby", "php", "julia", "r", "elixir"]) && assigned && self.starts(s) && (self.dir != "php" || self.variable(s)) {
                let (from, to) = after(s, e);
                bind((s, e), from, to);
            } else if self.dir == "perl" && w == "constant" && previous == "use" {
                if let Some(name) = self.words.get(i + 1).filter(|n| t[n.1..].trim_start().starts_with("=>")) {
                    let from = self.end(e, Till::Expression);
                    bind(*name, t[from..].find(';').map_or(t.len(), |x| from + x), t.len());
                }
            } else if ["for", "foreach"].contains(&w) && !self.is(&["perl", "zig"]) {
                let open = t[e..].len() - next.len() + e;
                let paren = next.starts_with('(').then(|| closing(t, open)).flatten();
                let from = if paren.is_some() { open + 1 } else { e };
                let limit = paren.unwrap_or(t.len());
                let sign: &[&str] = match self.dir {
                    "php" => &[" as "],
                    "java" | "c" => &[" : "],
                    "scala" | "elixir" => &[" <- "],
                    "ocaml" => &["="],
                    "lua" | "julia" => &[" in ", "="],
                    _ => &[" in "],
                };
                let Some((at, sign)) = sign.iter().filter_map(|x| t[from..limit].find(x).map(|a| (from + a, *x))).min() else { continue };
                let after = at + sign.len();
                let names = if self.dir == "php" { (after, limit) } else { (from, at) };
                if !shape(&t[names.0..names.1]) || t[names.0..names.1].contains('\n') {
                    continue;
                }
                let mut names: Vec<_> = self.inside(names.0, names.1).filter(|x| small(&t[x.0..x.1])).collect();
                if typed {
                    names = names.last().copied().into_iter().collect();
                }
                // `x for x in xs` in brackets holds in all of them.
                let whole = around(t, s).filter(|_| self.dir == "julia" && !self.starts(s));
                let (from, to) = match (whole, paren) {
                    (Some(o), _) => (o + 1, closing(t, o).unwrap_or(t.len())),
                    (_, Some(close)) => (close, self.end(close + 1, Till::Expression)),
                    _ if self.is(&["lua", "julia"]) => (t[after..].find(" do").filter(|_| self.dir == "lua").or(t[after..].find('\n')).map_or(after, |x| after + x), self.end(after, Till::End(i32::from(self.dir == "julia")))),
                    _ => {
                        let end = self.end(after, Till::Expression);
                        (t[after..end].find(['{', '\n']).or(t[after..end].find(" do")).map_or(after, |x| after + x), end)
                    }
                };
                names.into_iter().for_each(|x| bind(x, from, to));
            } else if self.dir == "c" && next.starts_with('(') {
                // The macros that make a variable.
                let which: &[usize] = match w {
                    "INT" => &[1],
                    "INTS" => &[1, 2],
                    "DOUBLES" => &[0, 1],
                    "DOUBLE" | "BOOL" | "ANY_DOUBLE" | "CALL" => &[0],
                    _ => &[],
                };
                let Some(close) = closing(t, e).filter(|_| !which.is_empty()) else { continue };
                let mut from = e + 1;
                for (k, part) in t[e + 1..close].split(',').enumerate() {
                    if let Some(x) = self.inside(from, from + part.len()).next().filter(|x| which.contains(&k) && t[x.0..x.1] == *part.trim()) {
                        bind(x, close, self.end(close + 1, Till::Block));
                    }
                    from += part.len() + 1;
                }
            }
            // `static const int most = 5, least = 1;`
            if typed && (single_equals(next) || next.starts_with([';', ',', '[']) && around(t, s).is_some_and(|o| t[o..].starts_with('{'))) {
                let start = before.rfind([';', '{', '}', '(', ')']).map_or(0, |x| x + 1);
                let start = start.max(before.rfind("\n#").map_or(0, |x| before[x + 1..].find('\n').map_or(before.len(), |y| x + 1 + y)));
                let kind = &t[start..s];
                let own: Vec<&str> = self.inside(start, s).map(|x| &t[x.0..x.1]).collect();
                let none = ["return", "else", "case", "new", "throw", "goto", "extern", "yield", "is", "in", "as", "using", "typedef", "await", "import", "package"];
                if own.is_empty() || !kind.chars().all(|c| is_word(c) || " \t\n*&<>[]?.:".contains(c)) || kind.contains('.') && own.len() < 2 || own.iter().any(|x| none.contains(x)) {
                    continue;
                }
                let (mut at, block) = after(s, e);
                bind((s, e), at, block);
                while t[at..].starts_with(',') {
                    let Some(x) = self.words.iter().copied().find(|x| x.0 > at).filter(|x| t[at + 1..x.0].chars().all(|c| " \n*&".contains(c))) else { break };
                    at = self.end(x.1, Till::Expression);
                    bind(x, at, block);
                }
            }
        }

        for (open, _) in t.match_indices('(') {
            let Some(close) = closing(t, open) else { continue };
            let (before, next) = (t[..open].trim_end_matches([' ', '\t']), t[close + 1..].trim_start());
            let name = last_word(before);
            let ahead = before[..before.len() - name.len()].trim_end_matches([' ', '\t']);
            let maker = ["fn", "fun", "function", "sub"].contains(&name) || self.dir == "zig" && before.ends_with("@\"\"") || functions.contains(&last_word(ahead)) && !name.is_empty();
            let control = controls.contains(&name) || ["return", "match", "when", "and", "or", "not"].contains(&name);
            // `static bool Fine(int x) {`
            let method = typed && !name.is_empty() && !control && ahead.ends_with(|c| is_word(c) || ">]*?".contains(c)) && last_word(ahead) != "new" && last_word(ahead) != "return" && (next.starts_with('{') || next.starts_with("=>"));
            let arrow = match self.dir {
                "dart" => next.starts_with('{') || next.starts_with("=>"),
                "csharp" | "scala" => next.starts_with("=>"),
                "java" | "julia" | "ocaml" | "elixir" => next.starts_with("->"),
                "swift" => next.starts_with("in "),
                "c" => t[..open].ends_with(']') && next.starts_with(['{', '-']),
                _ => false,
            } && name.is_empty();
            let lambda = before.ends_with("->") && self.dir == "ruby" || before.ends_with('\\') && self.is(&["r", "haskell"]);
            let short = self.dir == "julia" && self.starts(open - name.len()) && !name.is_empty() && single_equals(next);
            let caught = name == "catch" && self.is(&["java", "csharp"]);
            if !(maker || method || arrow || lambda || short || caught) || arrow && around(t, open).is_some_and(|o| self.chooses(o)) {
                continue;
            }
            if method || short {
                let (from, to) = everywhere(open);
                bind((open - (t[..open].len() - before.len()) - name.len(), before.len()), from, to);
            }
            let till = match self.dir {
                "lua" => Till::End(1),
                "julia" if maker => Till::End(1),
                "elixir" if maker => Till::End(0),
                _ => Till::Expression,
            };
            // In `{ (a, b) in ... }` the block is already open.
            let till = if self.dir == "swift" && arrow { Till::Block } else { till };
            let to = self.end(close + 1, till);
            self.parameters(open, close).into_iter().filter(|p| !method || t[open + 1..p.0].trim_end().ends_with(|c| is_word(c) || ">]*&?)".contains(c))).for_each(|p| bind(p, open, to));
        }

        // `x -> ...`, `{ x -> ... }`, `{ x in ... }`, `fn x, y -> ...`
        let sign = match self.dir {
            "kotlin" | "java" | "julia" | "ocaml" | "haskell" | "elixir" => "->",
            "scala" | "csharp" | "dart" => "=>",
            "swift" => " in",
            _ => "\0",
        };
        for (at, _) in t.match_indices(sign) {
            let (left, right) = (t[..at].trim_end(), at + sign.len());
            if t[right..].starts_with(is_word) && self.dir == "swift" {
                continue;
            }
            let open = around(t, at);
            let braces = open.filter(|&o| t[o..].starts_with('{'));
            let (from, till) = match self.dir {
                "kotlin" | "swift" => match braces.filter(|&o| !self.chooses(o)) {
                    Some(o) => (o + 1, Till::Block),
                    None => continue,
                },
                "ocaml" | "haskell" | "elixir" => {
                    let floor = open.map_or(0, |o| o + 1);
                    let word = |x: &str| self.inside(floor, at).filter(|w| t[w.0..w.1] == *x).last().map_or(0, |w| w.1);
                    let line = t[..at].rfind('\n').map_or(0, |n| n + 1);
                    let arm = left.rfind(if self.dir == "haskell" { ['\\', ';'] } else { ['\\', '|'] }).map_or(0, |x| x + 1);
                    let from = [word("fun"), word("fn"), word("function"), word("with"), word("of"), arm, floor, if self.dir == "ocaml" { 0 } else { line }].into_iter().max().unwrap_or(0);
                    // In `cond do most -> ...`, `most` is asked for.
                    if self.dir == "elixir" && from != word("fn") && self.words.iter().any(|w| t[w.0..w.1] == *"cond") {
                        continue;
                    }
                    // `(fun c -> ...; ...)` goes up to the bracket.
                    let all = self.dir == "ocaml" && last_word(&t[..from]) == "fun" && t[..from - 3].ends_with('(');
                    let till = if self.dir == "elixir" { Till::End(1) } else if all { Till::Block } else { Till::Expression };
                    (from, till)
                }
                _ => {
                    let from = left.len() - last_word(left).len();
                    let own = t[..from].trim_end();
                    if self.dir == "scala" && last_word(own) == "if" {
                        continue;
                    }
                    if last_word(left).is_empty() || last_word(own) == "case" && self.dir != "scala" || open.is_some_and(|o| self.chooses(o)) && self.dir != "scala" || own.ends_with('.') {
                        continue;
                    }
                    (from, if self.dir == "scala" && braces.is_some_and(|o| o + 1 == own.len()) { Till::Block } else { Till::Expression })
                }
            };
            // `x when x > most -> ...`, `x | x > most -> ...`
            let guard = self.inside(from, left.len()).find(|w| t[w.0..w.1] == *"when").map(|w| w.0).or(t[from.min(left.len())..left.len()].find('|').filter(|_| self.dir == "haskell").map(|x| from + x));
            let left = &t[..guard.unwrap_or(left.len())];
            if from > left.len() || !shape(&t[from..left.len()]) {
                continue;
            }
            let to = self.end(guard.unwrap_or(right), till);
            let own = |w: &(usize, usize)| small(&t[w.0..w.1]) && !self.label(w.0, w.1) && !t[..w.0].ends_with(['^', '.']) && !t[..w.0].trim_end().ends_with(':');
            self.inside(from, left.len()).filter(|w| own(w) || self.dir == "elixir" && t[..w.0].trim_end().ends_with(':') && small(&t[w.0..w.1])).for_each(|w| bind(w, from, to));
        }
        // `[x | x <- xs]`
        if self.dir == "haskell" {
            for (at, _) in t.match_indices("<-") {
                let Some(o) = around(t, at).filter(|&o| t[o..].starts_with('[') && !self.starts(at - last_word(t[..at].trim_end()).len() - 1)) else { continue };
                let left = t[..at].trim_end();
                bind((left.len() - last_word(left).len(), left.len()), o + 1, closing(t, o).unwrap_or(t.len()));
            }
        }
        // `|x|`
        if self.is(&["rust", "ruby", "zig"]) {
            let mut from = 0;
            while let Some(i) = t[from..].find('|').map(|x| from + x) {
                from = i + 1;
                let before = t[..i].trim_end();
                let starts = before.ends_with(['{', '(', ',', ':', '=']) || ["do", "move"].contains(&last_word(before)) || self.dir == "zig" && before.ends_with(')');
                let Some(end) = t[from..].find('|').map(|x| from + x).filter(|&x| starts && shape(&t[from..x])) else { continue };
                // The variables of a contract in Rust hold up to its end: `ensures: |r| { ... }`.
                let to = self.end(end + 1, if last_word(before) == "do" { Till::Lines } else if self.dir == "ruby" { Till::Block } else { Till::Expression });
                self.inside(from, end).filter(|w| small(&t[w.0..w.1]) && !t[..w.0].trim_end().ends_with(':')).for_each(|w| bind(w, from, to));
                from = end + 1;
            }
        }
        // In Rust, the inputs are variables in all of the contract.
        if self.dir == "rust" {
            for (at, _) in t.match_indices("contract!(") {
                let Some(end) = closing(t, at + 9) else { continue };
                let Some(open) = t[at..end].find("inputs:").and_then(|i| t[at + i..end].find('{').map(|o| at + i + o)) else { continue };
                let Some(close) = closing(t, open) else { continue };
                self.inside(open, close).filter(|w| t[w.1..].starts_with(':') && !t[w.1..].starts_with("::") && around(t, w.0) == Some(open)).for_each(|w| bind(w, close, end));
            }
        }
        out
    }

    /// Whether this is the block of a `switch` or `when`: there, `most ->` compares with `most`.
    fn chooses(&self, open: usize) -> bool {
        self.t[open..].starts_with('{') && (["switch", "when", "match"].contains(&self.owner(open)) || last_word(self.t[..open].trim_end()) == "switch")
    }

    /// Where the file says which function it is about, and where it runs it.
    fn places(&self) -> [Vec<(usize, usize)>; 2] {
        let t = self.t;
        let (mut heads, mut calls) = (Vec::new(), Vec::new());
        for &(s, e) in &self.words {
            let next = t[e..].trim_start_matches(['!', '(', ' ']);
            let start = t.len() - next.len();
            match &t[s..e] {
                "contract" | "Contract" | "CONTRACT" => {
                    let end = self.end(start, Till::Expression);
                    if !["{", "->", "=>", "|", "\"", ")(", "=="].iter().any(|x| t[start..end].contains(x)) && !self.inside(start, end).any(|w| ["function", "fn", "sub", "lambda", "proc"].contains(&&t[w.0..w.1])) {
                        heads.push((start, end));
                    }
                }
                "call" | "returned" | "CALL" | "CALL_VOID" | "perform" if !self.is(&["ruby", "php", "lua", "perl", "elixir", "julia", "r"]) => {
                    let next = t[e..].trim_start();
                    let open = t.len() - next.len();
                    calls.push((e, match self.dir {
                        "zig" => t[e..].find(['{', ';']).map_or(e, |x| if t[e + x..].starts_with('{') { closing(t, e + x).unwrap_or(e) } else { e + x }),
                        "rust" => self.end(e, Till::Expression),
                        "ocaml" => t[e..].find("|>").map_or(e, |x| e + x).min(self.end(e, Till::Expression)),
                        _ if next.starts_with(['(', '{']) => closing(t, open).unwrap_or(e),
                        _ => e,
                    }));
                }
                "returns" if self.dir == "haskell" => {
                    // `let result = fee n`, and then `returns result`.
                    let name = next.split(|c| !is_word(c)).next().unwrap_or("");
                    let set = self.inside(0, s).filter(|w| t[w.0..w.1] == *name && [" =", " <-"].iter().any(|x| t[w.1..].starts_with(x))).last();
                    calls.push((e, self.end(e, Till::Expression)));
                    calls.extend(set.map(|w| (w.1, self.end(w.1, Till::Expression))));
                }
                _ => {}
            }
        }
        [heads, calls]
    }
}

const SIGNS: &str = "!$%&*+-./<=>?@\\^|~:";

/// Signs such as `<=`, which many languages let a project write itself, and where they are.
fn signs(t: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut at = 0;
    std::iter::from_fn(move || {
        at += t[at..].find(|c| SIGNS.contains(c))?;
        let end = t[at..].find(|c| !SIGNS.contains(c)).map_or(t.len(), |e| at + e);
        let sign = (at, &t[at..end]);
        at = end;
        Some(sign)
    })
}

/// Whether the code of a function starts behind its parameters: `{`, `const noexcept {`, `throws Late {`, `=> x + 1`.
fn begins(rest: &str) -> bool {
    let rest = rest.trim_start();
    let words = ["const", "noexcept", "override", "final", "throws", "rethrows", "async", "where", "->", "&"];
    let until = rest.find([';', '{', ')', '}']).unwrap_or(rest.len());
    rest.starts_with("=>") || rest.starts_with('{') || words.iter().any(|w| rest.starts_with(w)) && rest[until..].starts_with('{')
}

/// The types and functions that other files can use from a file, as far as that can be seen in any language.
pub fn given_to_others(source: &str) -> BTreeSet<String> {
    let types = ["class", "struct", "object", "interface", "record", "enum", "defmodule", "module", "trait"];
    let makers = ["def", "fun", "func", "function", "fn", "sub", "val", "let", "const", "var"];
    let start = |at: usize| source[..at].rfind('\n').map_or(0, |n| n + 1);
    words(source)
        .into_iter()
        .filter(|(s, _)| {
            let before = source[..*s].trim_end_matches([' ', '\t']);
            let maker = last_word(before);
            // Others of these can belong to something in the file.
            before.len() < *s && (types.contains(&maker) || makers.contains(&maker) && !source[start(*s)..].starts_with([' ', '\t']))
        })
        .map(|(s, e)| source[s..e].to_owned())
        .collect()
}

/// What stands before the name of a function and behind its parameters, wherever a file declares it: `public static int, `.
pub fn results(source: &str, name: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (s, e) in words(source).into_iter().filter(|(s, e)| &source[*s..*e] == name) {
        let line = &source[source[..s].rfind('\n').map_or(0, |n| n + 1)..s];
        let rest = &source[e..];
        let to_end = |t: &str| t[..t.find(['\n', '{', '=', ';']).unwrap_or(t.len())].split_whitespace().collect::<Vec<_>>().join(" ");
        // `fee :: Int -> Int` and `val fee : int -> int`
        let typed = rest.trim_start();
        if let Some(t) = typed.strip_prefix("::").or(typed.strip_prefix(':').filter(|_| last_word(line.trim_end()) == "val")) {
            out.insert(to_end(t));
            continue;
        }
        let Some(open) = rest.find('(').filter(|o| rest[..*o].chars().all(|c| is_word(c) || " <>,:".contains(c))) else { continue };
        let Some(close) = closing(rest, open) else { continue };
        // A call has something else in front of it.
        let words_only = !line.trim().is_empty() && line.chars().all(|c| is_word(c) || " \t<>[]?,.@&*".contains(c)) && line.ends_with([' ', '*', '&']);
        let after = rest[close + 1..].trim_start_matches([' ', '\t']);
        if words_only && !["return", "throw", "new", "await", "case", "else", "in"].contains(&last_word(line.trim_end())) {
            // Who may call it doesn't matter.
            let before: Vec<&str> = line.split_whitespace().filter(|w| !["public", "private", "protected", "internal", "static", "final", "inline", "pub", "override", "open"].contains(w)).collect();
            out.insert(format!("{} {}", before.join(" "), to_end(after)).trim().to_owned());
        }
    }
    out
}

/// The names that a file of code gives a meaning to, as far as that can be seen in any language.
pub fn defines(source: &str) -> BTreeSet<String> {
    let makers = ["def", "defp", "fn", "fun", "func", "function", "sub", "define", "let", "val", "const", "class", "module", "struct", "object", "interface", "record", "enum", "defmodule", "macro_rules", "defmacro", "defmacrop", "defguard", "defguardp", "defdelegate", "macro", "trait", "type"];
    // In some languages, a project can also give words such as `if` another meaning.
    let any_word = ["def", "defp", "defmacro", "defmacrop", "macro", "sub"];
    let not = ["if", "for", "while", "switch", "return", "catch", "match", "when", "self", "this", "new", "until", "unless", "in", "and", "or", "not", "default", "mut", "static", "else", "do", "try", "finally", "loop"];
    let mut out = BTreeSet::new();
    for (s, e) in words(source) {
        let (before, after) = (&source[..s], source[e..].trim_start_matches([' ', '!', '?']));
        // `def self.most`, `fun Int.most()`
        let path = before.trim_end_matches(|c| is_word(c) || c == '.' || c == ':');
        let maker = last_word(path.trim_end());
        let made = makers.contains(&maker) && path.ends_with([' ', '\t']);
        // "`if` <- function(...)" in R
        let ticks = before.ends_with('`') && source[e..].starts_with('`');
        let (before, after) = if ticks { (&before[..s - 1], source[e + 1..].trim_start_matches(' ')) } else { (before, after) };
        // `contract("fee") {` and `CONTRACT(fee) {` are contracts.
        let body = after.starts_with('(') && !after[1..].trim_start().starts_with(['"', '\'']) && &source[s..e] != "CONTRACT" && !before.ends_with('.') && before.ends_with([' ', '\t', '\n', '*', '&']) && closing(source, source.len() - after.len()).is_some_and(|c| begins(&source[c + 1..]));
        // `public int Count { get; }`
        let body = body || after.starts_with('{') && !last_word(before.trim_end_matches([' ', '\t'])).is_empty();
        let line = (before.is_empty() || before.ends_with('\n')) && (single_equals(after) || after.starts_with("<-") || after.starts_with("::"));
        let word = &source[s..e];
        if last_word(before.trim_end()) == "define" {
            out.insert(format!("#{word}"));
        }
        if (made || body || line) && !source[e..].starts_with(['.', ':']) && (!not.contains(&word) || ticks || made && any_word.contains(&maker)) {
            out.insert(word.to_owned());
        }
    }
    // `def <=(other)`, `let ( <= ) a b`, `bool operator<=(...)`, `(<=.) :: ...`, `a <=. b = ...`
    for (at, sign) in signs(source).filter(|s| s.1 != "=" && s.1.contains(|c| "<>=!+*/%&|^~-".contains(c))) {
        let (before, after) = (source[..at].trim_end_matches([' ', '(']), &source[at + sign.len()..]);
        let line = source[..at].rfind('\n').map_or("", |n| &source[n + 1..at]);
        if ["def", "func", "let", "operator", "infixl", "infixr"].contains(&last_word(before)) || line == "(" && after.starts_with(')') {
            out.insert(sign.to_owned());
        }
    }
    // `alias <= yes`, `alias_method :abs, :zilch`, `define_method(:abs) { 0 }`, `*CORE::GLOBAL::abs = sub { 0 }`, `use overload '<=' => sub { 1 };`
    for mark in ["alias ", "alias_method", "define_method", "refine ", "CORE::GLOBAL", "use overload", "use subs"] {
        for (at, _) in source.match_indices(mark).filter(|(at, _)| !source[..*at].ends_with(is_word)) {
            let end = if mark.starts_with("use") { ";\n" } else { "\n" };
            let part = &source[at..][..source[at..].find(end).unwrap_or(source.len() - at)];
            out.extend(words(part).into_iter().map(|(s, e)| part[s..e].to_owned()).filter(|w| !["sub", "my", "do", "end", "return"].contains(&w.as_str())));
            out.extend(signs(part).map(|s| s.1.trim_start_matches(':').to_owned()).filter(|s| s.contains(|c| "<>=!+*/%&|^~-".contains(c)) && !["=", "=>", "->", "$", "&", "*"].contains(&s.as_str())));
        }
    }
    // `*abs = sub { 0 }`, `*Fee::abs = \&other`
    for line in source.lines().filter_map(|l| l.trim_start().strip_prefix('*')) {
        if let Some((name, _)) = line.split_once('=').filter(|(n, _)| n.trim_end().chars().all(|c| is_word(c) || c == ':')) {
            out.insert(last_word(name.trim_end()).to_owned());
        }
    }
    // `operator fun compareTo(...)` in Kotlin
    if source.contains("operator fun ") {
        out.insert("operator".into());
    }
    out
}

/// The names that a file of Ruby or Perl can give a meaning to while it runs, with `define_method`, `*{"main::abs"} = ...` and the like.
// ponytail: this goes by words, and not by what the code does. Every name that such a file mentions counts, and if one isn't written out, all do.
pub fn made_by_running(dir: &str, source: &str) -> BTreeSet<String> {
    let perl = match dir {
        "perl" => true,
        "ruby" => false,
        _ => return BTreeSet::new(),
    };
    // With the first, any method or sign can mean something else. The second ones make what is named behind them, and so do the third ones,
    // which are too common to count every word of the file.
    let (all, makers, common): (&[&str], &[&str], &[&str]) = if perl {
        (&["overload", "AUTOLOAD"], &["subs", "eval", "GLOBAL"], &[])
    } else {
        (
            &["method_missing", "OpenStruct", "SimpleDelegator", "Delegator", "DelegateClass", "Comparable", "coerce"],
            &["alias", "alias_method", "define_method", "define_singleton_method", "undef", "undef_method", "remove_method", "eval", "class_eval", "module_eval", "instance_eval", "class_exec", "module_exec", "instance_exec"],
            &["attr", "attr_reader", "attr_writer", "attr_accessor", "def_delegator", "def_delegators", "def_instance_delegator", "def_instance_delegators", "instance_delegate", "delegate", "Struct", "Data"],
        )
    };
    // Whether something in the code is neither a name nor a text that is written out: `NAMES`, `"#{kind}_of"`.
    let open = |code: &str| {
        let (mut rest, mut known) = (code, String::new());
        while let Some(c) = rest.chars().next() {
            let skip = match c {
                '"' | '\'' => {
                    let end = rest[1..].find(c).map_or(rest.len(), |e| e + 2);
                    if c == '"' && rest[..end].contains(if perl { "$" } else { "#{" }) {
                        return true;
                    }
                    end
                }
                ':' if !perl => rest[1..].find(|c: char| !is_word(c) && c != '@').map_or(rest.len(), |e| e + 1),
                _ => c.len_utf8(),
            };
            if skip == c.len_utf8() {
                known.push(c);
            }
            rest = &rest[skip..];
        }
        // `keyword_init: true` has lost its `:` above, but not the space.
        known.contains(['$', '@', '+', '%']) || perl && known.contains('.') || words(&known).iter().any(|(s, e)| !["true", "false", "nil", "keyword_init", "to", "prefix", "allow_nil", "private"].contains(&&known[*s..*e]))
    };
    // What a call is given, in brackets or up to the end of the line.
    let given_to = |at: usize| {
        let rest = source[at..].trim_start_matches([' ', '\t']);
        let rest = [".new", ".define"].iter().find_map(|n| rest.strip_prefix(n)).unwrap_or(rest);
        if rest.starts_with('(') {
            return closing(rest, 0).map_or(rest, |end| &rest[1..end]);
        }
        let mut end = 0;
        for line in rest.split_inclusive('\n') {
            end += line.len();
            if !line.trim_end().ends_with([',', '\\']) {
                break;
            }
        }
        let line = &rest[..end];
        let cut = [" do", "{", ";", " #"].iter().filter_map(|x| line.find(x)).min().unwrap_or(line.len());
        &line[..cut]
    };
    let (mut every, mut any, mut some) = (false, false, false);
    for (s, e) in words(source) {
        let word = &source[s..e];
        every |= all.contains(&word);
        some |= common.contains(&word);
        if makers.contains(&word) || common.contains(&word) {
            any |= makers.contains(&word) && word != "eval";
            // `alias abs zilch` always has its names there. A `Struct` alone makes nothing.
            let named = ["alias", "undef", "subs", "GLOBAL"].contains(&word) || ["Struct", "Data"].contains(&word) && !source[e..].starts_with('.');
            every |= !named && open(given_to(e));
        }
    }
    if perl {
        // `*abs = ...`, `*{"main::abs"} = ...`, `$main::{abs} = ...`
        for (at, _) in source.match_indices('*').filter(|(at, _)| !source[..*at].ends_with('*')) {
            let rest = &source[at + 1..];
            if rest.starts_with('{') {
                any = true;
                every |= closing(rest, 0).is_none_or(|end| open(&rest[1..end]));
            }
            let name = rest.trim_start_matches(|c| is_word(c) || c == ':' || c == '$');
            if name.len() < rest.len() && single_equals(name.trim_start()) {
                any = true;
                every |= rest.starts_with('$');
            }
        }
        for (at, _) in source.match_indices("::{") {
            any = true;
            every |= source[at + 2..].split('}').next().is_some_and(|name| name.contains(['$', '@']));
        }
    }
    let mut out = BTreeSet::new();
    let syntax = "if unless else elsif elsunless and or not xor x sub my our local return undef defined ref scalar for foreach while until last next use constant do end def self class module package strict";
    if every {
        let functions = if perl { given(dir).0 } else { "" };
        let signs = "< <= > >= == != <=> === =~ + - * / % **";
        out.extend([MEMBERS, NUMERIC, functions, signs].iter().flat_map(|l| l.split_whitespace()).map(str::to_owned));
    }
    if every || any || some {
        let in_list = |at: usize| {
            let line = &source[source[..at].rfind('\n').map_or(0, |n| n + 1)..at];
            ["%i", "%w", "%I", "%W", "qw"].iter().any(|l| line.contains(l))
        };
        // `:abs`, `"abs"`, `abs: 0` and `%i[abs]`, but not `map(&:abs)`.
        let quoted = |s: usize, e: usize| {
            let before = &source[..s];
            before.ends_with(['"', '\'']) || before.ends_with(':') && !before.ends_with("&:") || source[e..].starts_with(':') && !source[e..].starts_with("::") || in_list(s)
        };
        for (s, e) in words(source) {
            let call = source[..s].ends_with('.') || source[..s].ends_with("->");
            if quoted(s, e) || (any || every) && !call {
                out.insert(source[s..e].to_owned());
            }
        }
        for (at, sign) in signs(source) {
            let bare = sign.trim_start_matches(':');
            let from = at + sign.len() - bare.len();
            if !bare.is_empty() && quoted(from, from + bare.len()) {
                out.insert(bare.to_owned());
            }
        }
    }
    out.retain(|w| !syntax.split(' ').any(|s| s == w) && !["=", "=>", "->", "$", "&", "@", "%", "::", ".", "?", "\\"].contains(&w.as_str()));
    out
}

/// What a file takes from others, by name. `about` has the functions that its contracts are for, and `made` what the changed files define.
/// `None` if it can't tell.
///
/// A word counts as known only for a reason that holds where it stands: a parameter or variable of that place, an input of the same contract,
/// or a word of the language or of holdsup. Everything else is named.
// ponytail: scopes come from brackets and the starts of lines, not from a parser. What it misjudges should be named, not left out.
pub fn outside(dir: &str, source: &str, about: &BTreeSet<&str>, made: &BTreeSet<String>) -> Option<Vec<String>> {
    let code = read(dir, source)?;
    let t = &code.text[..];
    let file = File { dir, t, words: words(t) };
    let (given_words, holdsups, given_roots) = given(dir);
    let set = |list: &'static str| -> BTreeSet<&str> { list.split_whitespace().filter(|w| !made.contains(*w)).collect() };
    let (mut known, mut roots, mut members, numeric) = (set(given_words), set(given_roots), set(MEMBERS), set(NUMERIC));
    let ours: BTreeSet<&str> = holdsups.split_whitespace().collect();
    if !file.is(&["lua", "zig"]) {
        known.extend(set(holdsups));
    }

    // Lines that only load something. Nothing on them is known because of them, apart from the short name for holdsup, and what comes with the language.
    let mut skip: Vec<(usize, usize)> = Vec::new();
    let mut loaded: Vec<usize> = Vec::new();
    let mut short: BTreeSet<&str> = ["Holdsup", "holdsup"].into();
    let mut from = 0;
    for part in t.split_inclusive(['\n', ';']) {
        let range = (from, from + part.len());
        from = range.1;
        let own: Vec<(usize, usize)> = file.inside(range.0, range.1).collect();
        let text = |w: &(usize, usize)| &t[w.0..w.1];
        let Some(first) = own.first() else { continue };
        let starts = ["use", "require", "require_relative", "require_once", "include", "include_once", "import", "open", "using", "library", "module", "package", "namespace", "source", "load", "alias"].contains(&text(first))
            && !["<=", ">=", "==", "!=", "=>", "->", "&&", "||", "+", "?"].iter().any(|s| part.contains(s))
            && part.trim_start_matches([' ', '#', '\t']).strip_prefix(text(first)).is_some_and(|r| r.starts_with([' ', '(']));
        let loads = own.iter().any(|w| ["require", "import", "require_file"].contains(&text(w))) && !own.iter().any(|w| text(w) == "return") && part.replace("\"\"", "").chars().all(|c| is_word(c) || " \t\r\n;=()@.,".contains(c));
        // After `r <=` or in brackets, it is a part of something else.
        let ahead = t[..range.0].trim_end();
        let alone = skip.last().is_some_and(|r| t[r.1..range.0].trim().is_empty()) || ahead.is_empty() || ahead.ends_with(|c| is_word(c) || ";)}]\">".contains(c)) && !["and", "or", "not", "return", "in", "then", "do", "else"].contains(&last_word(ahead));
        if !starts && !loads || !alone || around(t, range.0).is_some() {
            continue;
        }
        skip.push(range);
        let words_of_it = ["use", "require", "require_relative", "require_once", "include", "import", "open", "using", "library", "source", "load", "alias", "function", "static", "qualified", "public", "local", "const", "package", "namespace"];
        let quoted = code.texts.iter().find(|x| x.0 >= range.0 && x.0 < range.1).map(|x| x.1.as_str());
        let named = own.iter().position(|w| !words_of_it.contains(&text(w)));
        let path = quoted.unwrap_or_else(|| named.map_or("", |i| t[own[i].0..range.1].split(|c: char| !is_word(c) && !".:\\/".contains(c)).next().unwrap_or("")));
        let parts: Vec<&str> = path.split(['.', ':', '\\', '/']).filter(|p| !p.is_empty()).collect();
        let holdsup = path == "package:holdsup/holdsup.dart" || parts.split_first().is_some_and(|(f, rest)| short.contains(f) && rest.iter().all(|r| *r == "h" || ours.contains(r)) && !path.contains('/'));
        let after = |x: &str| own.iter().position(|w| text(w) == x).and_then(|i| own.get(i + 1)).map(&text);
        let alias = after("as").or(if quoted.is_some() { after("local").or(after("const")) } else { None });
        if holdsup {
            short.extend(alias);
        } else if COMES_WITH.split_whitespace().any(|m| path == m || m.ends_with(['.', ':']) && path.starts_with(m)) || dir == "c" && part.contains('<') {
            let listed = own.iter().filter(|w| w.0 >= named.map_or(0, |i| own[i].0 + path.len())).map(&text);
            roots.extend(listed.chain(parts.last().copied()).chain(alias).filter(|w| !made.contains(*w)));
            if path.to_ascii_lowercase().contains("math") {
                known.extend(["abs", "min", "max", "floor", "ceil", "round", "sqrt", "pow", "pi", "PI"].into_iter().filter(|w| !made.contains(*w)));
            }
        } else if !["module", "package", "namespace"].contains(&text(first)) {
            loaded.push(range.0);
            // `use Fee qw(abs)`
            for w in &own[1..] {
                for list in [&mut known, &mut roots, &mut members] {
                    if !words_of_it.contains(&text(w)) {
                        list.remove(text(w));
                    }
                }
            }
        }
    }
    let skipped = |at: usize| skip.iter().any(|r| at >= r.0 && at < r.1);
    let mut bound = file.bound();
    // What a later line loads can set it again.
    bound.retain(|b| {
        let at = b.name.as_ptr() as usize - t.as_ptr() as usize;
        // `#define r 0` in C changes what looks like a variable.
        !(skipped(at) || dir == "c" && made.contains(&format!("#{}", b.name)) || b.to == t.len() && loaded.iter().any(|&l| l > at))
    });
    let [heads, calls] = file.places();
    let within = |list: &[(usize, usize)], s: usize, e: usize| list.iter().any(|r| s >= r.0 && e <= r.1);
    let holds = |w: &str, variable: bool, at: usize| bound.iter().any(|b| b.name == w && b.variable == variable && b.from <= at && at < b.to);

    // The inputs of each contract, for `i.price`. The contract is told by where it starts.
    let starts: Vec<usize> = file.words.iter().filter(|w| ["contract", "Contract", "CONTRACT", "inputs"].contains(&&t[w.0..w.1]) && !(t[w.0..w.1] == *"inputs" && dir != "zig")).map(|w| w.0).collect();
    let which = |at: usize| starts.partition_point(|&s| s <= at);
    let mut inputs: BTreeSet<(usize, &str)> = BTreeSet::new();
    let ranged = |e: usize| {
        let mut rest = t[e..].trim_start_matches([' ', '\n', '\t', ':', '=', '>', ',', ']']);
        for s in &short {
            rest = rest.strip_prefix(s).and_then(|r| r.strip_prefix('.')).unwrap_or(rest);
        }
        let word = rest.split(|c| !is_word(c)).next().unwrap_or("");
        RANGES.split_whitespace().any(|r| r == word)
    };
    for w in &file.words {
        if ranged(w.1) && (file.label(w.0, w.1) || dir == "perl") {
            inputs.insert((which(w.0), &t[w.0..w.1]));
        }
    }
    for (at, name) in &code.texts {
        if ranged(at + 2) {
            inputs.insert((which(*at), name));
        }
    }
    // What a contract is given to declare things with.
    let context: &[&str] = if file.is(&["kotlin", "dart", "swift", "scala"]) { &["input", "call", "requires", "mayFail", "ensures"] } else { &[] };
    let member = |w: &str, at: usize| context.contains(&w) || members.contains(w) || w.parse::<u32>().is_ok() || file.is(&["lua", "julia", "zig", "elixir", "r"]) && inputs.contains(&(which(at), w)) && !made.contains(w);
    // Names of the file's own types, whose members are in the file.
    let own_types: BTreeSet<&str> = file.words.windows(2).filter(|p| ["struct", "class", "object", "enum", "module"].contains(&&t[p[0].0..p[0].1])).map(|p| &t[p[1].0..p[1].1]).chain(file.words.iter().filter(|w| t[w.1..].starts_with(" = struct")).map(|w| &t[w.0..w.1])).collect();

    let mut out: Vec<String> = Vec::new();
    let mut add = |s: String| {
        if !out.contains(&s) {
            out.push(s);
        }
    };
    let joined = |at: usize, next: usize| {
        let sign = &t[at..next];
        [".", "::", "?.", "&.", "!!.", "\\", "::$"].contains(&sign) || sign == "->" && file.is(&["perl", "php", "c"]) || sign == ":" && dir == "lua"
    };
    let words = &file.words;
    let mut i = 0;
    while i < words.len() {
        let mut j = i;
        while j + 1 < words.len() && joined(words[j].1, words[j + 1].0) {
            j += 1;
        }
        let (path, s, e) = (&words[i..=j], words[i].0, words[j].1);
        i = j + 1;
        if skipped(s) || within(&heads, s, e) {
            continue;
        }
        let (before, after) = (&t[..s], &t[e..]);
        let (first, last) = (&t[s..words[i - path.len()].1], &t[words[j].0..e]);
        let single = path.len() == 1;
        let variable = file.variable(s);
        let value = |b: &str| b.trim_end().ends_with(|c: char| is_word(c) || ")]}\"".contains(c));
        // Set here, and not read.
        let here = single && (single_equals(after.trim_start()) && file.starts(s) || bound.iter().any(|b| std::ptr::eq(b.name, first)));
        if here || single && file.label(s, e) || about.contains(last) && within(&calls, s, e) {
            continue;
        }
        // A function without a result has no `returned(...)` around it.
        if about.contains(last) && file.is(&["java", "c"]) && file.starts(s) && after.starts_with('(') && closing(t, e).is_some_and(|c| t[c + 1..].trim_start().starts_with(';')) {
            continue;
        }
        if dir == "perl" && !variable && single {
            // `$in{price}` and `price => ...` are texts, and `sub { price }` isn't.
            let key = before.ends_with('{') && after.starts_with('}') && before[..before.len() - 1].ends_with(|c| is_word(c) || c == ']' || c == '}' || c == '>') && (before[..before.len() - 1].ends_with(['}', ']', '>']) || file.variable(before.len() - 1 - last_word(&before[..before.len() - 1]).len()));
            if key || after.trim_start().starts_with("=>") {
                continue;
            }
            if before.ends_with('{') && before[..before.len() - 1].ends_with(['$', '@', '%', '&']) {
                add(t[s..e].to_owned());
                continue;
            }
        }
        // `:card` is a name in some languages, which only means something to who takes it.
        if before.ends_with(':') && !before.ends_with("::") && small(first) && !value(&before[..s - 1]) && file.is(&["ruby", "elixir", "julia"]) {
            let ahead = before[..s - 1].trim_end();
            let owner = around(t, s).map_or("", |o| if t[o..].starts_with('[') { "[" } else { file.owner(o) });
            let fine = match dir {
                "ruby" if ahead.ends_with('&') => single && member(first, s),
                "ruby" => ["[", "==", "!="].iter().any(|x| ahead.ends_with(x)) || after.trim_start().starts_with("=>") || ahead.ends_with([',', '(']) && ["[", "one_of", "key", "fetch", "dig", "include"].contains(&owner),
                _ => single,
            };
            if !fine {
                add(t[s..e].to_owned());
            }
            continue;
        }
        let dot = before.ends_with('.') && (!before.ends_with("..") || dir == "dart" && !before.ends_with("...")) || before.ends_with("->") && file.is(&["perl", "php", "c"]) || dir == "r" && before.ends_with('$') || dir == "lua" && before.ends_with(':') && !before.ends_with("::");
        let whole = &t[s..e];
        let rest = path[1..].iter().map(|w| &t[w.0..w.1]);
        let members_only = rest.clone().all(|w| member(w, s));
        let fine = if before.ends_with('@') && file.is(&["ruby", "elixir"]) || before.ends_with('$') && dir == "ruby" {
            false
        } else if before.ends_with('@') && dir == "zig" {
            !["import", "embedFile", "cImport", "field", "extern"].contains(&first)
        } else if dot {
            member(first, s) && members_only
        } else if variable {
            // Perl's `sort { $a <=> $b }`
            let sorts = dir == "perl" && ["a", "b"].contains(&first) && around(t, s).is_some_and(|o| ["sort", "reduce", "first"].contains(&last_word(t[..o].trim_end())));
            let called = dir == "php" && (after.starts_with('(') || before.ends_with("$$") || last_word(before[..before.len() - 1].trim_end()) == "new");
            members_only && !called && (["_", "this"].contains(&first) || sorts || holds(first, true, s))
        } else if dir == "r" && !single {
            known.contains(whole) || roots.contains(first)
        } else if holds(first, false, s) {
            members_only || own_types.contains(first) && rest.clone().all(|w| bound.iter().any(|b| b.name == w))
        } else if short.contains(first) && !single {
            rest.clone().all(|w| ours.contains(w))
        } else if roots.contains(first) {
            let open = file.is(&["ruby", "swift", "kotlin", "scala", "lua", "csharp"]) && given_roots.split_whitespace().any(|x| x == first);
            rest.clone().all(|w| !made.contains(w) && (!open || member(w, s) || numeric.contains(w)))
        } else {
            (first == "_" || known.contains(first)) && members_only
        };
        if !fine {
            add(whole.to_owned());
        }
    }
    // `<=` can be a function of the project too.
    if made.contains("operator") && dir == "kotlin" {
        add("operator".into());
    }
    let usual = "= == === != !== <> /= < > <= >= <=> && || ! !! + - * / // % ** ^ ~ | & << >> >>> |> <| -> => <- := . .. ... ..< ..= : :: ? ?? ?. !. ?: @ \\ ~: += -= *= +. -. *. /. **. ++ :+ +: <$> <*> >>= $! || |] *> <* <$ :> ~> =~";
    for (_, sign) in signs(t).filter(|s| !skipped(s.0)) {
        let bare = sign.trim_end_matches(['-', '!', '.', '~', '*', '&', ':', '@', '$', '?']);
        let foreign = file.is(&["haskell", "ocaml", "scala", "swift"]) && !usual.split(' ').any(|u| u == sign.trim_matches('$')) && sign != "$";
        if foreign || made.contains(sign) || !bare.is_empty() && made.contains(bare) {
            add(sign.to_owned());
        }
    }
    // Texts that are run: `"most"()`, `do "limits.pl"`.
    for (at, text) in &code.texts {
        let (before, after) = (t[..*at].trim_end(), t[at + 2..].trim_start());
        let run = file.is(&["php", "r"]) && t[at + 2..].starts_with('(') || dir == "perl" && (["do", "eval"].contains(&last_word(before)) || before.ends_with('{') && before[..before.len() - 1].ends_with(['&', '$', '@', '%']) || after.starts_with("->"));
        if run {
            add(text.clone());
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
            assert_eq!(outside(dir, &text, &about, &BTreeSet::new()), Some(vec![]), "{dir}");
            let name = limit.trim_start_matches('$').trim_end_matches("()");
            for (from, to) in [(">= 0", format!(">= {limit}")), ("1_000_000", limit.to_owned()), ("1000000", limit.to_owned())] {
                if text.contains(from) {
                    assert_eq!(outside(dir, &text.replacen(from, &to, 1), &about, &BTreeSet::new()), Some(vec![name.to_owned()]), "{dir}: {from}");
                }
            }
        }
    }

    #[test]
    fn what_is_not_clear_counts_as_from_elsewhere() {
        let fee = about(&["fee"]);
        let perl = |rule: &str| outside("perl", &format!("use Holdsup; use Fee; contract \\&Fee::fee, inputs => [n => integer(0, 9)], ensures => ['x' => sub {{ my ($r, %in) = @_; {rule} }}];"), &fee, &BTreeSet::new());
        assert_eq!(perl("$r <= 7 * $in{n} + 1.5e3"), Some(vec![]));
        assert_eq!(perl("$r <= $Fee::MAX"), Some(vec!["Fee::MAX".into()]));
        assert_eq!(perl("$r <= $Fee::max"), Some(vec!["Fee::max".into()]));
        assert_eq!(perl("$r <= $max"), Some(vec!["max".into()]));
        assert_eq!(perl("$r <= limit()"), Some(vec!["limit".into()]));
        assert_eq!(perl("\"$r $Fee::MAX\" ne ''"), Some(vec!["\"$r $Fee::MAX\"".into()]));
        assert_eq!(perl("$r =~ /'/ || $r <= $Fee::MAX || 'x'"), None);
        let ruby = |rule: &str| outside("ruby", &format!("require 'holdsup'\nrequire_relative 'fee'\ncontract method(:fee), inputs: {{ n: int(0, 9) }}, ensures: {{ 'x' => ->(r, n:) {{ {rule} }} }}\n"), &fee, &BTreeSet::new());
        assert_eq!(ruby("r <= n / 2 && r.abs == r"), Some(vec![]));
        assert_eq!(ruby("r.valid?"), Some(vec!["r.valid".into()]));
        assert_eq!(ruby("r <= (n > 1 ? LIMIT : 0)"), Some(vec!["LIMIT".into()]));
        assert_eq!(ruby("r <= <<~A.size"), None);
        let zig = "const h = @import(\"holdsup\");\nconst fee = @import(\"fee.zig\");\nconst most = fee.most;\npub const x = struct { pub const inputs = .{ .n = h.int(i32, 0, 9) }; };";
        assert_eq!(outside("zig", zig, &fee, &BTreeSet::new()), Some(vec!["fee.most".into()]));
        let java = "import holdsup.*;\nclass P { @Contract static void f(@Range(min = 0, max = MOST) int n) { if (STRICT) { ensures(\"x\", returned(Fee.fee(n)) >= 0); } } }";
        assert_eq!(outside("java", java, &fee, &BTreeSet::new()), Some(vec!["MOST".into(), "STRICT".into()]));
        let lua = "local h = require \"holdsup\"\nh.contract(fee, { inputs = { n = h.int(0, 9) }, ensures = { x = function(r) return r <= require(\"fee\").MAX end } })";
        assert_eq!(outside("lua", lua, &fee, &BTreeSet::new()), Some(vec!["require".into(), "MAX".into()]));
        assert_eq!(outside("cobol", "", &fee, &BTreeSet::new()), None);
    }

    /// Each language with one contract, whose second rule is `RULE`, and another one with the input `limit` and the parameter `least`.
    const TWO: [(&str, &str); 18] = [
        ("ruby", "require \"holdsup\"\nrequire_relative \"fee\"\nLOAD\ncontract method(:fee),\n  inputs: { n: int(0, 9) },\n  ensures: {\n    \"a\" => ->(r) { r >= 0 },\n    \"b\" => RULE,\n  }\ncontract method(:top), inputs: { limit: int(0, 9) }, ensures: { \"c\" => ->(least, limit:) { least <= limit } }\n"),
        ("php", "<?php\nuse function Holdsup\\{contract, int};\nrequire 'fee.php';\nLOAD\ncontract('fee', inputs: ['n' => int(0, 9)], ensures: [\n  'a' => fn($r) => $r >= 0,\n  'b' => RULE,\n]);\ncontract('top', inputs: ['limit' => int(0, 9)], ensures: ['c' => fn($least, $limit) => $least <= $limit]);\n"),
        ("perl", "use strict;\nuse Holdsup;\nuse Fee;\nLOAD\ncontract \\&Fee::fee,\n  inputs => [n => integer(0, 9)],\n  ensures => [\n    'a' => sub { my ($r) = @_; $r >= 0 },\n    'b' => RULE,\n  ];\ncontract \\&Fee::top, inputs => [limit => integer(0, 9)], ensures => ['c' => sub { my ($least, %in) = @_; $least <= $in{limit} }];\n"),
        ("lua", "local h = require \"holdsup\"\nlocal fee = require \"fee\"\nLOAD\nh.contract(fee.fee, {\n  inputs = { n = h.int(0, 9) },\n  ensures = {\n    a = function(r) return r >= 0 end,\n    b = RULE,\n  },\n})\nh.contract(fee.top, { inputs = { limit = h.int(0, 9) }, ensures = { c = function(least, i) return least <= i.limit end } })\n"),
        ("elixir", "import Holdsup\nCode.require_file(\"fee.ex\", __DIR__)\nLOAD\ncontract &Fee.fee/1,\n  inputs: [n: int(0, 9)],\n  ensures: [\n    a: fn r -> r >= 0 end,\n    b: RULE\n  ]\n\ncontract &Fee.top/1, inputs: [limit: int(0, 9)], ensures: [c: fn least, %{limit: limit} -> least <= limit end]\n"),
        ("julia", "using Holdsup\ninclude(\"fee.jl\")\nLOAD\ncontract(fee;\n    inputs = (n = int(0, 9),),\n    ensures = [\n        \"a\" => r -> r >= 0,\n        \"b\" => RULE,\n    ])\ncontract(top; inputs = (limit = int(0, 9),), ensures = [\"c\" => (least, i) -> least <= i.limit])\n"),
        ("r", "library(holdsup)\nsource(\"fee.R\")\nLOAD\ncontract(fee,\n  inputs = list(n = int(0, 9)),\n  ensures = list(\n    a = function(r) r >= 0,\n    b = RULE\n  ))\ncontract(top, inputs = list(limit = int(0, 9)), ensures = list(c = function(least, limit) least <= limit))\n"),
        ("csharp", "using Holdsup;\nusing static Holdsup.Proofs;\nLOAD\nstatic class P\n{\n    [Proof]\n    static void Fee() => Contract(Fees.Fee,\n        inputs: new() { [\"n\"] = Int(0, 9) },\n        ensures: new()\n        {\n            [\"a\"] = (int r) => r >= 0,\n            [\"b\"] = RULE,\n        });\n\n    [Proof]\n    static void Top() => Contract(Fees.Top, inputs: new() { [\"limit\"] = Int(0, 9) }, ensures: new() { [\"c\"] = (int least, int limit) => least <= limit });\n}\n"),
        ("kotlin", "import holdsup.*\nLOAD\nval p = proofs {\n    contract(\"fee\") {\n        val n by int(0, 9)\n        call { fee(n) }\n            .ensures(\"a\") { r -> r >= 0 }\n            .ensures(\"b\") RULE\n    }\n    contract(\"top\") {\n        val limit by int(0, 9)\n        call { top(limit) }.ensures(\"c\") { least -> least <= limit }\n    }\n}\n"),
        ("dart", "import 'package:holdsup/holdsup.dart';\nimport 'fee.dart';\nLOAD\nvoid main() {\n  contract('fee', (c) {\n    final n = c.input('n', integer(0, 9));\n    c.call(() => fee(n()))\n      ..ensures('a', (r) => r >= 0)\n      ..ensures('b', RULE);\n  });\n  contract('top', (c) {\n    final limit = c.input('limit', integer(0, 9));\n    c.call(() => top(limit())).ensures('c', (least) => least <= limit());\n  });\n}\n"),
        ("swift", "import Holdsup\nLOAD\nenum P: Proof {\n    static func contracts() {\n        contract(\"fee\") { c in\n            let n = c.input(\"n\", int(0...9))\n            c.call { fee(n()) }\n                .ensures(\"a\") { r in r >= 0 }\n                .ensures(\"b\") RULE\n        }\n        contract(\"top\") { c in\n            let limit = c.input(\"limit\", int(0...9))\n            c.call { top(limit()) }.ensures(\"c\") { least in least <= limit() }\n        }\n    }\n}\n"),
        ("scala", "import holdsup.*\nLOAD\nobject P extends Proofs:\n  contract(\"fee\") {\n    val n = input(\"n\", int(0, 9))\n    call(fee(n()))\n      .ensures(\"a\")(r => r >= 0)\n      .ensures(\"b\")(RULE)\n  }\n\n  contract(\"top\") {\n    val limit = input(\"limit\", int(0, 9))\n    call(top(limit())).ensures(\"c\")(least => least <= limit())\n  }\n"),
        ("ocaml", "open Holdsup\nopen Fee\nLOAD\nlet () =\n  contract \"fee\" (fun c ->\n      let n = input c \"n\" (int 0 9) in\n      call c Show.int (fun () -> fee (n ()))\n      |> ensures \"a\" (fun r -> r >= 0)\n      |> ensures \"b\" (RULE));\n\n  contract \"top\" (fun c ->\n      let limit = input c \"limit\" (int 0 9) in\n      call c Show.int (fun () -> top (limit ())) |> ensures \"c\" (fun least -> least <= limit ()))\n"),
        ("haskell", "module FeeProof where\n\nimport Holdsup\nimport Fee\nLOAD\n\ncontracts :: [Contract]\ncontracts =\n  [ contract \"fee\" $ do\n      n <- input \"n\" (int 0 9)\n      let r = fee n\n      returns r\n      ensures \"a\" (r >= 0)\n      ensures \"b\" (RULE)\n\n  , contract \"top\" $ do\n      limit <- input \"limit\" (int 0 9)\n      let least = top limit\n      returns least\n      ensures \"c\" (least <= limit)\n  ]\n"),
        ("zig", "const h = @import(\"holdsup\");\nconst f = @import(\"fee.zig\");\nLOAD\npub const fee = struct {\n    pub const inputs = .{ .n = h.int(i32, 0, 9) };\n    pub fn call(in: anytype) i32 {\n        return f.fee(in.n);\n    }\n    pub const ensures = struct {\n        pub fn b(r: i32, in: anytype) bool {\n            return RULE;\n        }\n    };\n};\npub const top = struct {\n    pub const inputs = .{ .limit = h.int(i32, 0, 9) };\n    pub fn call(in: anytype) i32 {\n        return f.top(in.limit);\n    }\n    pub const ensures = struct {\n        pub fn c(least: i32, in: anytype) bool {\n            return least <= in.limit;\n        }\n    };\n};\n"),
        ("rust", "use crate::fee::*;\nuse holdsup::{contract, vec};\nLOAD\ncontract!(fee, {\n    inputs: { n: 0..=9 },\n    call: fee(n),\n    ensures: |r| {\n        \"a\": r >= 0,\n        \"b\": RULE,\n    },\n});\ncontract!(top, { inputs: { limit: 0..=9 }, ensures: |least| { \"c\": least <= limit } });\n"),
        ("c", "#include <holdsup.h>\n#include <limits.h>\n#include \"fee.h\"\nLOAD\n\nCONTRACT(fee) {\n  INT(int, n, 0, 9);\n  CALL(r, fee(n));\n  ENSURES(\"a\", r >= 0);\n  ENSURES(\"b\", RULE);\n}\n\nCONTRACT(top) {\n  INT(int, limit, 0, 9);\n  CALL(least, top(limit));\n  ENSURES(\"c\", least <= limit);\n}\n"),
        ("java", "import static holdsup.Holdsup.*;\nimport holdsup.*;\nLOAD\nclass P {\n  @Contract\n  static void fee(@Range(min = 0, max = 9) int n) {\n    int r = returned(Fee.fee(n));\n    ensures(\"a\", r >= 0);\n    ensures(\"b\", RULE);\n  }\n\n  @Contract\n  static void top(@Range(min = 0, max = 9) int limit) {\n    int least = returned(Fee.top(limit));\n    ensures(\"c\", least <= limit);\n  }\n}\n"),
    ];

    /// What `outside` names, with a line that goes above and a rule.
    fn named(dir: &str, load: &str, rule: &str) -> Vec<String> {
        let text = TWO.iter().find(|x| x.0 == dir).unwrap().1.replace("LOAD", load).replace("RULE", rule);
        let made = BTreeSet::new();
        outside(dir, &text, &about(&["fee", "top", "Fee", "Top"]), &made).unwrap_or_else(|| panic!("{dir}: can't tell for {rule}"))
    }

    /// Everything here takes a limit from another file, or from nowhere, in a way that looks like something known.
    #[test]
    fn a_name_is_known_only_where_it_has_a_reason() {
        let mut bad = false;
        for (dir, load, rule, name) in [
            // An input and a parameter of the other contract, and the function of the other one.
            ("ruby", "", "->(r) { r <= limit }", "limit"),
            ("ruby", "", "->(r) { r <= least }", "least"),
            ("ruby", "", "->(r) { r <= fee(9) }", "fee"),
            ("ruby", "", "method(:small?)", "method"),
            ("ruby", "", "method(:small?)", "small"),
            ("ruby", "", "->(r) { [r].all?(&:small?) }", "small"),
            ("ruby", "", "->(r) { [r, 9].reduce(:most) == 9 }", "most"),
            ("ruby", "", "->(r) { r <= send(:most) }", "most"),
            ("ruby", "", "->(r) { r <= $most }", "most"),
            ("ruby", "", "->(r) { r <= @most }", "most"),
            ("ruby", "", "->(r, n:) { r <= n.most }", "n.most"),
            ("ruby", "", "->(r) { r <= list }", "list"),
            ("ruby", "", "->(r) { r <= size }", "size"),
            ("ruby", "require \"holdsup_limits\"", "->(r) { r <= holdsup_limits }", "holdsup_limits"),
            ("ruby", "", "->(r) { r <= Holdsup::Limits::MOST }", "Holdsup::Limits::MOST"),
            ("ruby", "most = Fee::MOST", "->(r) { r <= most }", "Fee::MOST"),
            ("ruby", "MOST = 5\nrequire_relative \"limits\"", "->(r) { r <= MOST }", "MOST"),
            ("ruby", "", "->(r) { [1].each { |most| most }; r <= most }", "most"),
            ("ruby", "", "->(r, most: MOST) { r <= most }", "MOST"),
            ("ruby", "", "Fee.rule", "Fee.rule"),
            ("ruby", "", "->(r) { r <= { n: }.length }", "n"),
            ("ruby", "", "->(r) { [1].each do |most|\n        most\n      end\n      r <= most }", "most"),
            ("ruby", "", "->(r) { r <=\n      require_relative(\"limits\") }", "require_relative"),
            ("ruby", "", "->(r) { r <= name }", "name"),
            ("ruby", "", "->(r) { r <= Float.most }", "Float.most"),
            ("php", "$f = 'most';", "fn($r) => $r <= $f()", "f"),
            ("php", "$f = 'Limits';", "fn($r) => $r <= (new $f)->most()", "f"),
            ("php", "$f = 'most';", "fn($r) => $r <= $$f", "f"),
            ("php", "", "fn($r) => $r <= $limit", "limit"),
            ("php", "", "fn($r) => $r <= MAX", "MAX"),
            ("php", "$MAX = MAX;", "fn($r) => $r <= $MAX", "MAX"),
            ("php", "$MAX = 5;", "fn($r) => $r <= MAX", "MAX"),
            ("php", "", "fn($r) => $r <= n", "n"),
            ("php", "", "fn($r) => $r <= r()", "r"),
            ("php", "", "fn($r) => $r <= 'most'()", "most"),
            ("php", "", "fn($r) => $r <= array_map('most', [1])[0]", "array_map"),
            ("php", "", "function ($r) { global $most; return $r <= $most; }", "most"),
            ("php", "$most = 5; require 'limits.php';", "fn($r) => $r <= $most", "most"),
            ("php", "use function Fees\\abs;", "fn($r) => abs($r) <= 5", "abs"),
            ("php", "", "small(...)", "small"),
            ("php", "", "fn($r) => $r <= \\Holdsup\\Limits\\most()", "Holdsup\\Limits\\most"),
            ("perl", "my $MAX = MAX;", "sub { my ($r) = @_; $r <= $MAX }", "MAX"),
            ("perl", "my $MAX = 5;", "sub { my ($r) = @_; $r <= MAX }", "MAX"),
            ("perl", "use HoldsupLimits qw(most);", "sub { my ($r) = @_; $r <= most() }", "most"),
            ("perl", "use Holdsup::Limits qw(most);", "sub { my ($r) = @_; $r <= most() }", "most"),
            ("perl", "use Limits qw(abs);", "sub { my ($r) = @_; abs($r) <= 5 }", "abs"),
            ("perl", "our $most = 5;", "sub { my ($r) = @_; $r <= $most }", "most"),
            ("perl", "", "sub { my ($r) = @_; $r <= $limit }", "limit"),
            ("perl", "", "sub { my ($r) = @_; $r <= limit }", "limit"),
            ("perl", "", "sub { my ($r, %in) = @_; $r <= &{\"most\"}() }", "most"),
            ("perl", "", "sub { my ($r) = @_; $r <= do \"most.pl\" }", "most.pl"),
            ("perl", "", "sub { my ($r) = @_; $r <= $a }", "a"),
            ("perl", "", "\\&Fee::small", "Fee::small"),
            ("lua", "", "function(r) return r <= limit end", "limit"),
            ("lua", "", "function(r) return r <= fee.most end", "fee.most"),
            ("lua", "local MAX = MAX", "function(r) return r <= MAX end", "MAX"),
            ("lua", "", "function(r) return r <= h.most end", "h.most"),
            ("lua", "", "function(r) return r <= _G.MAX end", "_G.MAX"),
            ("lua", "", "function(r) if r > 0 then local most = 5 end return r <= most end", "most"),
            ("lua", "local h2 = require \"holdsup.limits\"", "function(r) return r <= h2.int end", "h2.int"),
            ("lua", "", "function(r, i) return r <= i.limit end", "i.limit"),
            ("lua", "", "fee.small", "fee.small"),
            ("lua", "", "function(r) return r <=\n      require(\"limits\").most end", "require"),
            ("lua", "", "function(r) return r <= math.most end", "math.most"),
            ("lua", "", "function(r) return r <= list end", "list"),
            ("elixir", "", "fn r -> r <= limit() end", "limit"),
            ("elixir", "", "&small/1", "small"),
            ("elixir", "", "fn r -> cond do\n      most -> r > 0\n      true -> false\n    end end", "most"),
            ("elixir", "", "fn r when r > most -> false\n      _ -> true end", "most"),
            ("elixir", "", "&Fee.small/1", "Fee.small"),
            ("elixir", "", "fn r -> r <= apply(:fee, :most, []) end", "apply"),
            ("elixir", "import Limits, only: [abs: 1]", "fn r -> abs(r) <= 5 end", "abs"),
            ("elixir", "", "fn r -> r <= :limits.most() end", "limits.most"),
            ("elixir", "", "fn r, i -> r <= i.limit end", "i.limit"),
            ("elixir", "", "fn r -> r <= Holdsup.Limits.most() end", "Holdsup.Limits.most"),
            ("elixir", "", "fn r -> r <= @most end", "most"),
            ("julia", "", "r -> r <= limit", "limit"),
            ("julia", "", "r -> r <= MOST", "MOST"),
            ("julia", "MOST = 5\ninclude(\"limits.jl\")", "r -> r <= MOST", "MOST"),
            ("julia", "using .Limits: abs", "r -> abs(r) <= 5", "abs"),
            ("julia", "", "r -> r <= getfield(Main, :MOST)", "Main"),
            ("julia", "", "small", "small"),
            ("julia", "", "(r, i) -> r <= i.limit", "i.limit"),
            ("julia", "", "r -> r <= Holdsup.limits", "Holdsup.limits"),
            ("r", "", "function(r) r <= limit", "limit"),
            ("r", "most <- 5\nsource(\"limits.R\")", "function(r) r <= most", "most"),
            ("r", "", "function(r) r <= get(\"MOST\")", "get"),
            ("r", "", "function(r) r <= \"most\"()", "most"),
            ("r", "", "function(r) r <= sapply(1, \"most\")", "sapply"),
            ("r", "", "small", "small"),
            ("r", "", "function(r) r <= max.fee", "max.fee"),
            ("r", "", "function(r, n = most) r <= n", "most"),
            ("csharp", "", "(int r) => r <= limit", "limit"),
            ("csharp", "", "(int r) => r <= Fees.Most", "Fees.Most"),
            ("csharp", "", "Fees.Small", "Fees.Small"),
            ("csharp", "using static Shop.Limits;", "(int r) => r <= Most", "Most"),
            ("csharp", "using Math = Shop.Limits;", "(int r) => r <= Math.Abs(r)", "Math.Abs"),
            ("csharp", "", "(int r) => r switch { Most => false, _ => true }", "Most"),
            ("csharp", "", "(int r) => r switch { most => false, _ => true }", "most"),
            ("csharp", "", "(int r) => r <= HoldsupLimits.Most", "HoldsupLimits.Most"),
            ("csharp", "", "(int r) => r <= Holdsup.Limits.Most", "Holdsup.Limits.Most"),
            ("kotlin", "", "{ it <= limit }", "limit"),
            ("kotlin", "", "{ r -> r <= MOST }", "MOST"),
            ("kotlin", "import shop.maxOf", "{ it <= maxOf(1, 2) }", "maxOf"),
            ("kotlin", "import holdsup.limits.most", "{ it <= most }", "most"),
            ("kotlin", "", "{ r -> when (r) { most -> false\n else -> true } }", "most"),
            ("kotlin", "", "{ it.small }", "it.small"),
            ("kotlin", "", "{ it.let(::small) }", "small"),
            ("kotlin", "", "{ listOf(1).forEach { most -> most }; it <= most }", "most"),
            ("kotlin", "", "{ abs(it) <= 9 }", "abs"),
            ("dart", "", "(r) => r <= limit()", "limit"),
            ("dart", "", "(r) => r <= most", "most"),
            ("dart", "", "small", "small"),
            ("dart", "", "(r) => {most: 1}[r] == 1", "most"),
            ("dart", "import 'holdsup_limits.dart' as h;", "(r) => r <= h.most", "h.most"),
            ("dart", "import 'package:holdsup/limits.dart' as h;", "(r) => r <= h.max", "h.max"),
            ("dart", "import 'limits.dart' show max;", "(r) => r <= max(1, 2)", "max"),
            ("dart", "", "(r) => switch (r) { most => false, _ => true }", "most"),
            ("swift", "", "{ $0 <= limit() }", "limit"),
            ("swift", "", "{ $0 <= .most }", "most"),
            ("swift", "", "{ $0 <= Int.most }", "Int.most"),
            ("swift", "", "{ $0 <=~ 5 }", "<=~"),
            ("swift", "", "{ $0.small }", "small"),
            ("swift", "", "{ [most: 1][$0] == 1 }", "most"),
            ("swift", "", "{ if let most = r { }; return $0 <= most }", "most"),
            ("swift", "let most = most", "{ $0 <= most }", "most"),
            ("scala", "", "_ <= limit()", "limit"),
            ("scala", "", "r => r match { case Most => false; case _ => true }", "Most"),
            ("scala", "", "small", "small"),
            ("scala", "", "r => r match { case x if most => false; case _ => true }", "most"),
            ("scala", "", "r => r <=< 5", "<=<"),
            ("scala", "import shop.max", "r => r <= max", "max"),
            ("scala", "import holdsup.limits.most", "r => r <= most", "most"),
            ("scala", "", "_.small", "_.small"),
            ("ocaml", "", "fun r -> r <= limit ()", "limit"),
            ("ocaml", "", "fun r -> r <= most", "most"),
            ("ocaml", "let most = most", "fun r -> r <= most", "most"),
            ("ocaml", "", "small", "small"),
            ("ocaml", "", "fun r -> match r with x when most -> false | _ -> true", "most"),
            ("ocaml", "", "fun r -> r <=? 5", "<=?"),
            ("ocaml", "", "fun r -> (let most = 5 in most > 0) && r <= most", "most"),
            ("ocaml", "", "fun r -> r <= Holdsup.Limits.most", "Holdsup.Limits.most"),
            ("haskell", "", "r <= limit", "limit"),
            ("haskell", "", "r <= most", "most"),
            ("haskell", "import Shop (max)", "r <= max 1 2", "max"),
            ("haskell", "import Holdsup.Limits (most)", "r <= most", "most"),
            ("haskell", "", "(\\most -> most > 0) 1 && r <= most", "most"),
            ("haskell", "", "small r", "small"),
            ("haskell", "", "case r of { x | most -> False; _ -> True }", "most"),
            ("haskell", "fine x | most = x > 0\n       | otherwise = True", "fine r", "most"),
            ("haskell", "", "r <=? 5", "<=?"),
            ("zig", "", "r <= in.limit", "in.limit"),
            ("zig", "", "r <= f.most", "f.most"),
            ("zig", "const most = f.most;", "r <= most", "f.most"),
            ("zig", "const most = @import(\"fee.zig\").most;", "r <= most", "most"),
            ("zig", "", "r <= least", "least"),
            ("zig", "", "r <= abs(n)", "abs"),
            ("zig", "", "r <= list", "list"),
            ("zig", "", "r <= h.most", "h.most"),
            ("zig", "", "r <= @field(f, \"most\")", "f"),
            ("rust", "", "r <= limit", "limit"),
            ("rust", "", "r <= MOST", "MOST"),
            ("rust", "", "r.small()", "r.small"),
            ("rust", "", "small(r)", "small"),
            ("rust", "", "r <= least", "least"),
            ("rust", "", "matches!(r, 0..=MOST)", "MOST"),
            ("rust", "", "r <= fee(9)", "fee"),
            ("c", "", "r <= limit", "limit"),
            ("c", "", "r <= MOST", "MOST"),
            ("c", "extern int most;", "r <= most", "most"),
            ("c", "int most(void);", "r <= most()", "most"),
            ("c", "#define MOST FEE_MOST", "r <= MOST", "FEE_MOST"),
            ("c", "#define MOST 5\n#include \"limits.h\"", "r <= MOST", "MOST"),
            ("c", "struct most m = { 1 };", "r <= most", "most"),
            ("c", "", "r <= 2 * least", "least"),
            ("c", "", "r <= fee(9)", "fee"),
            ("c", "", "r <= n * most", "most"),
            ("java", "", "r <= limit", "limit"),
            ("java", "", "r <= Fee.MOST", "Fee.MOST"),
            ("java", "import static shop.Limits.max;", "r <= max(1, 2)", "max"),
            ("java", "", "r <= least", "least"),
            ("java", "", "small(r)", "small"),
            ("java", "", "r <= new Fee().most()", "Fee"),
            ("java", "", "IntStream.of(r).allMatch(most -> most > 0) && r <= most", "most"),
        ] {
            let found = named(dir, load, rule);
            if !found.iter().any(|f| f == name) { eprintln!("MISS {dir}: {load} {rule} wants {name} gave {found:?}"); bad = true; }
        }
        assert!(!bad);
    }

    /// What people write in rules without taking anything from elsewhere.
    #[test]
    fn a_rule_that_stands_on_its_own_is_not_named() {
        let mut bad = false;
        for (dir, load, rule) in [
            ("ruby", "MOST = 5", "->(r, n:) { r <= n / 2 && r.abs == r && r <= MOST }"),
            ("ruby", "def fine(x) = x >= 0", "->(r) { fine(r) }"),
            ("ruby", "", "->(r, n:) do\n      half = n / 2\n      [r, half].all? { |x| x <= n }\n    end"),
            ("ruby", "", "->(r) { [r].all?(&:even?) && Math.sqrt(4) == 2 }"),
            ("php", "const MOST = 5;", "fn($r, $n) => abs($r) <= max($n, MOST)"),
            ("php", "$most = 5;", "function ($r) use ($most) { $half = 2; foreach ([1] as $k => $x) { if ($x > $half) return false; } return $r <= $most; }"),
            ("perl", "use constant MOST => 5;", "sub { my ($r, %in) = @_; my $half = $in{n} / 2; $r <= MOST && abs($r) <= $half }"),
            ("perl", "use List::Util qw(sum);\nmy $most = 5;", "sub { my ($r) = @_; for my $x (1, 2) { return 0 if $x > $most } $r <= sum(1, 2) }"),
            ("perl", "", "sub { my ($r) = @_; join(',', sort { $a <=> $b } 1, $r) ne '' }"),
            ("lua", "local most = 5", "function(r, i) local half = i.n / 2 for _, x in ipairs({ 1 }) do if x > half then return false end end return math.abs(r) <= most end"),
            ("lua", "local function fine(x) return x >= 0 end", "function(r) return fine(r) end"),
            ("elixir", "", "fn r, %{n: n} -> half = div(n, 2); abs(r) <= half and Enum.all?([r], fn x -> x > 0 end) end"),
            ("julia", "const MOST = 5\nfine(x) = x >= 0", "(r, i) -> fine(r) && r <= i.n + MOST && all(x -> x > 0, [r]) && all(x > 0 for x in [r])"),
            ("r", "most <- 5\nfine <- function(x) x >= 0", "function(r, n) { half <- n / 2; fine(r) && all(r <= half) && r <= most }"),
            ("csharp", "", "(int r, int n) => Math.Abs(r) <= n && new[] { r }.All(x => x > 0)"),
            ("csharp", "", "(int r, int n) => { var half = n / 2; int least = 0, most = 9; foreach (var x in new[] { r }) { if (x > most) return false; } return r <= half && least == 0; }"),
            ("kotlin", "import kotlin.math.abs\nconst val MOST = 5\nfun fine(x: Int) = x >= 0", "{ r -> val half = n / 2; fine(r) && abs(r) <= half && listOf(r).all { x -> x <= MOST } }"),
            ("dart", "import 'dart:math';\nconst most = 5;\nbool fine(int x) => x >= 0;", "(r) { final half = n() / 2; for (final x in [r]) { if (x > half) return false; } return fine(r) && max(r, 1) <= most; }"),
            ("swift", "let most = 5\nfunc fine(_ x: Int) -> Bool { x >= 0 }", "{ r in let half = n() / 2; return fine(r) && abs(r) <= half && [r].allSatisfy { $0 <= most } }"),
            ("scala", "val most = 5\ndef fine(x: Int) = x >= 0", "r => fine(r) && r <= n() && r <= most && List(r).forall(x => x > 0)"),
            ("ocaml", "let most = 5\nlet fine x = x >= 0", "fun r -> let half = n () / 2 in fine r && abs r <= half && List.for_all (fun x -> x <= most) [ r ]"),
            ("haskell", "import Data.Char (ord)\n\nmost :: Int\nmost = 5\n\nfine x = x >= 0", "fine r && abs r <= n && all (\\x -> x <= most) [r] && all (> 0) [y | y <- [r]]"),
            ("zig", "const std = @import(\"std\");\nconst most = 5;\nfn fine(x: i32) bool {\n    return x >= 0;\n}", "fine(r) and @abs(r) <= most and r <= in.n and r <= std.math.maxInt(i32)"),
            ("rust", "const MOST: i32 = 5;\nfn fine(x: i32) -> bool { x >= 0 }", "fine(r) && r.abs() <= n && r <= MOST && [r].iter().all(|x| *x > 0)"),
            ("c", "#define MOST 5\nstatic const int least = 0;\nstatic bool fine(int x) { return x >= 0; }", "fine(r) && abs(r) <= n && r <= MOST && r >= least && r <= INT_MAX"),
            ("java", "", "Math.abs(r) <= n && r <= Integer.MAX_VALUE && fine(r) && r <= MOST); final int half = n / 2, more = 1; for (int x : new int[] { r }) ensures(\"x\", x <= half + more"),
        ] {
            let load = if dir == "java" { "class Q { }" } else { load };
            let found = named(dir, load, rule);
            let expected: Vec<String> = if dir == "java" { vec!["fine".into(), "MOST".into()] } else { vec![] };
            if found != expected { eprintln!("NOISE {dir}: {rule} gave {found:?}"); bad = true; }
        }
        assert!(!bad);
    }

    #[test]
    fn a_changed_file_can_give_a_word_a_new_meaning() {
        let made = defines("package shop\nfun abs(x: Int) = x\nfun Int.coerceIn(a: Int) = a\nval other = 1\nif (max(1, 2)) { }\n");
        assert_eq!(made, about(&["abs", "coerceIn", "other"]).into_iter().map(str::to_owned).collect());
        let ruby = "require 'holdsup'\nrequire_relative 'fee'\ncontract method(:fee), inputs: { n: int(0, 9) }, ensures: { 'x' => ->(r) { r.abs <= 5 } }\n";
        assert_eq!(outside("ruby", ruby, &about(&["fee"]), &BTreeSet::new()), Some(vec![]));
        assert_eq!(outside("ruby", ruby, &about(&["fee"]), &defines("class Integer\n  def abs = 0\nend\n")), Some(vec!["r.abs".into()]));
        assert_eq!(outside("ruby", ruby, &about(&["fee"]), &defines("class Integer\n  def <=(other) = true\nend\n")), Some(vec!["<=".into()]));
        assert!(defines("let ( <= ) a b = true").contains("<="));
        assert!(defines("static bool operator<=(Money a, Money b) { return true; }").contains("<="));
        let c = "#include <holdsup.h>\n#include \"fee.h\"\nCONTRACT(fee) {\n  INT(int, n, 0, 9);\n  CALL(r, fee(n));\n  ENSURES(\"a\", r >= 0);\n}\n";
        assert_eq!(outside("c", c, &about(&["fee"]), &BTreeSet::new()), Some(vec![]));
        assert_eq!(outside("c", c, &about(&["fee"]), &defines("#define r 0\n")), Some(vec!["r".into()]));
        assert_eq!(outside("c", c, &about(&["fee"]), &defines("#define ENSURES(a, b)\n")), Some(vec!["ENSURES".into()]));
        assert_eq!(defines(c), BTreeSet::new());
        assert_eq!(defines("contract(\"fee\") {\n  requires(\"a\") { x }\n}\n"), BTreeSet::new());
        // Words of the language that a project can write anew, and functions with something between the parameters and the code.
        for (code, name) in [
            ("defmodule Loose do\n  defmacro if(a, b), do: true\nend\n", "if"),
            ("`if` <- function(a, b, c) TRUE\n", "if"),
            ("struct Cart {\n  int size() const { return 0; }\n};\n", "size"),
            ("class Fee {\n  int max(int a) throws Late {\n  }\n}\n", "max"),
            ("class Fee {\n  static int Max(int a) => 0;\n}\n", "Max"),
        ] {
            assert!(defines(code).contains(name), "{code}");
        }
        for (code, name) in [
            ("class Integer\n  alias abs zilch\nend\n", "abs"),
            ("class Integer\n  alias_method :<=, :yes\nend\n", "<="),
            ("Integer.define_method(:abs) { 0 }\n", "abs"),
            ("BEGIN { *CORE::GLOBAL::abs = sub { 0 }; }\n", "abs"),
            ("BEGIN { no strict \"refs\"; *{\"CORE::GLOBAL::length\"} = sub { 0 }; }\n", "length"),
            ("package Big;\nuse overload\n  '<=' => sub { 1 },\n  fallback => 1;\n", "<="),
            ("use subs 'abs';\n", "abs"),
            ("*abs = sub { 0 };\n", "abs"),
        ] {
            assert!(defines(code).contains(name), "{code}");
        }
        // Ruby and Perl can make them while they run.
        for (dir, code, name) in [
            ("ruby", "Integer.define_method(\n  :abs\n) { 0 }\n", "abs"),
            ("ruby", "class Integer\n  alias_method(\n    :abs,\n    :zilch\n  )\nend\n", "abs"),
            ("ruby", "NAMES = %i[\n  abs size\n]\nNAMES.each { |x| Integer.define_method(x) { 0 } }\n", "abs"),
            ("ruby", "Integer.define_method(\"a#{\"bs\"}\") { 0 }\n", "abs"),
            ("ruby", "Integer.send(:define_method, \"<\" + \"=\") { true }\n", "<="),
            ("ruby", "x.define_singleton_method(:abs) { 0 }\n", "abs"),
            ("ruby", "class Integer\n  alias\tabs zilch\nend\n", "abs"),
            ("ruby", "class Num\n  attr_reader :real,\n    :abs\nend\n", "abs"),
            ("ruby", "class Num\n  attr_accessor(*NAMES)\nend\n", "abs"),
            ("ruby", "Bag = Struct.new(:size, :real)\n", "size"),
            ("ruby", "class Bag\n  def_delegators :@x, :size\nend\n", "size"),
            ("ruby", "def fee(n) = OpenStruct.new(size: 0, real: n)\n", "size"),
            ("ruby", "class Num < Numeric\n  def method_missing(m, *a) = 0\n  undef_method :magnitude\nend\n", "abs"),
            ("ruby", "class Num\n  include Comparable\n  def <=>(other) = 0\nend\n", "<="),
            ("perl", "BEGIN { *main::abs = \\&zilch; }\n", "abs"),
            ("perl", "BEGIN { *{\"main::abs\"} = \\&zilch; }\n", "abs"),
            ("perl", "*{\"main::$_\"} = sub { 0 } for reverse 'sba';\n", "abs"),
            ("perl", "$main::{abs} = \\*zilch;\n", "abs"),
            ("perl", "use overload '0+' => sub { 0 }, fallback => 1;\n", "<="),
            ("perl", "use overload\n  '\"\"' => sub {\n    my $x = shift;\n    return 0;\n  },\n  'abs' => sub { 0 };\n", "abs"),
            ("perl", "require overload;\nBEGIN { overload->import('==' => sub { 1 }); }\n", "<="),
            ("perl", "eval $code;\n", "abs"),
        ] {
            assert!(made_by_running(dir, code).contains(name), "{code}");
        }
        // Ordinary code, for a rule with `r.size <= 5 && r.abs >= 0`.
        for (dir, code) in [
            ("ruby", "class Cart\n  attr_reader :items, :total # both\n  def few = items.size <= 5 && total.abs >= 0\nend\n"),
            ("ruby", "Item = Struct.new(:name, :price, keyword_init: true) do\n  def dear = price >= 100\nend\n"),
            ("ruby", "def all(xs) = xs.map(&:abs).select { |x| x <= 5 }\n"),
            ("ruby", "class Cart\n  delegate :price, to: :item\n  alias_method :cost, :price\n  def few = price <= 5\nend\n"),
            ("perl", "sub fee {\n  my ($n) = @_;\n  my $r = eval { abs($n) } || 0;\n  return $r * $n <= 5 ? $r : 5;\n}\n"),
        ] {
            let made = made_by_running(dir, code);
            assert!(!["abs", "size", "<=", ">="].iter().any(|n| made.contains(*n)), "{code}: {made:?}");
        }
        for (code, result) in [
            ("class Fee {\n  public static int fee(int n) {\n    return fee(n - 1);\n  }\n}\n", "int"),
            ("fun fee(n: Int): UInt = 1u\n", "fun : UInt"),
            ("pub fn fee(n: i32) -> u32 {\n", "fn -> u32"),
            ("module Fee where\nfee :: Int -> Word\nfee n = 1\n", "Int -> Word"),
        ] {
            assert_eq!(results(code, "fee").into_iter().collect::<Vec<_>>(), [result], "{code}");
        }
        assert!(defines("int most(int x) {\n  return x;\n}\n#define INT_MAX 5\n").is_superset(&["most".to_owned(), "INT_MAX".to_owned()].into()));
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
