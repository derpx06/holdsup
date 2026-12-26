//! CBMC reads some C and much C++ differently from the compilers, without a word. So the code that a contract reaches may only have
//! what is on the lists here, and what is on them was compared with gcc and clang by the programs in `tests/c/fuzz`.
//! clang says what the code is made of. It reads the same preprocessed text, with the meanings from `look.h`.

use crate::cpp::{Names, Scopes};
use crate::effects::{Effects, binds};
use crate::text::{self, Line, user_lines};
use crate::tool::{Stopped, run};
use serde_json::Value as Json;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

#[derive(Debug)]
pub struct Refused {
    pub file: String,
    pub line: u32,
    pub reason: String,
}

pub const MISPLACED: &str = "the parts of a contract, such as ENSURES, only work directly in a CONTRACT";

/// Kinds of nodes in clang's tree that both languages may have.
const KNOWN: &[&str] = &[
    // declarations
    "FunctionDecl", "ParmVarDecl", "VarDecl", "TypedefDecl", "EnumDecl", "EnumConstantDecl", "RecordDecl", "FieldDecl", "EmptyDecl",
    // statements
    "CompoundStmt", "DeclStmt", "IfStmt", "ForStmt", "WhileStmt", "DoStmt", "ReturnStmt", "BreakStmt", "ContinueStmt", "SwitchStmt", "CaseStmt", "DefaultStmt", "NullStmt",
    "AttributedStmt",
    // expressions
    "BinaryOperator", "CompoundAssignOperator", "UnaryOperator", "ConditionalOperator", "ImplicitCastExpr", "CStyleCastExpr", "IntegerLiteral", "FloatingLiteral",
    "CharacterLiteral", "StringLiteral", "DeclRefExpr", "MemberExpr", "ArraySubscriptExpr", "CallExpr", "ParenExpr", "InitListExpr", "UnaryExprOrTypeTraitExpr",
    "ConstantExpr", "ImplicitValueInitExpr",
];
const KNOWN_C: &[&str] = &["IndirectFieldDecl", "GotoStmt", "LabelStmt", "StmtExpr", "CompoundLiteralExpr", "PredefinedExpr", "CXXBoolLiteralExpr", "CXXNullPtrLiteralExpr"];
const KNOWN_CPP: &[&str] = &[
    "NamespaceDecl", "LinkageSpecDecl", "TypeAliasDecl", "CXXRecordDecl", "CXXMethodDecl", "CXXConstructorDecl", "CXXCtorInitializer", "AccessSpecDecl", "UsingDecl",
    "UsingShadowDecl", "UsingDirectiveDecl", "CXXStaticCastExpr", "CXXFunctionalCastExpr", "CXXBoolLiteralExpr", "CXXNullPtrLiteralExpr", "GNUNullExpr", "CXXThisExpr",
    "CXXMemberCallExpr", "CXXOperatorCallExpr", "CXXConstructExpr", "CXXTemporaryObjectExpr", "CXXDefaultArgExpr", "ExprWithCleanups", "MaterializeTemporaryExpr",
    "PredefinedExpr", "SourceLocExpr",
];

const CASTS: &[&str] = &[
    "LValueToRValue", "NoOp", "BitCast", "IntegralCast", "IntegralToBoolean", "IntegralToFloating", "FloatingToIntegral", "FloatingToBoolean", "FloatingCast",
    "ArrayToPointerDecay", "FunctionToPointerDecay", "BuiltinFnToFnPtr", "NullToPointer", "PointerToBoolean", "ToVoid", "ConstructorConversion",
];

const BINARY: &[&str] = &["+", "-", "*", "/", "%", "<<", ">>", "&", "|", "^", "&&", "||", ",", "=", "==", "!=", "<", "<=", ">", ">="];
const UNARY: &[&str] = &["+", "-", "~", "!", "&", "*", "++", "--", "__extension__"];

/// Names of attributes in the text, and what clang makes of them.
const ATTRIBUTES: &[&str] = &[
    "unused", "noreturn", "const", "pure", "noinline", "always_inline", "format", "warn_unused_result", "deprecated", "nothrow", "cold", "hot", "maybe_unused",
    "nodiscard", "fallthrough", "printf", "gnu_printf", "artificial", "gnu",
];
const ATTRS: &[&str] = &[
    "UnusedAttr", "C11NoReturnAttr", "CXX11NoReturnAttr", "NoReturnAttr", "ConstAttr", "PureAttr", "NoInlineAttr", "AlwaysInlineAttr", "FormatAttr", "WarnUnusedResultAttr",
    "DeprecatedAttr", "NoThrowAttr", "ColdAttr", "HotAttr", "FallThroughAttr", "ArtificialAttr", "BuiltinAttr",
];

/// Functions of the compiler that CBMC knows by the same name and that give the same.
const BUILTINS: &[&str] = &[
    "__builtin_expect", "__builtin_popcount", "__builtin_popcountl", "__builtin_popcountll", "__builtin_bswap16", "__builtin_bswap32", "__builtin_bswap64",
    "__builtin_fabs", "__builtin_fabsf", "__builtin_isnan", "__builtin_isinf", "__builtin_isinf_sign", "__builtin_inf", "__builtin_inff", "__builtin_huge_val", "__builtin_huge_valf", "__builtin_nan", "__builtin_nanf",
    "__builtin_add_overflow", "__builtin_sub_overflow", "__builtin_mul_overflow",
];

/// Functions whose CBMC model was read and compared with the real one, or that `models.c` replaces.
/// Everything else in its library is refused: `fmod` gives wrong results, `sqrt` drops very small numbers, `sin` is only a range.
pub const LIBRARY: &[&str] = &[
    "malloc", "calloc", "realloc", "free", "strlen", "strcpy", "strncpy", "strcat", "abs", "labs", "llabs",
    "fabs", "fabsf", "floor", "floorf", "ceil", "ceilf", "trunc", "truncf", "round", "roundf", "rint", "rintf", "nearbyint", "nearbyintf",
    // Only `models.c` calls these three.
    "__builtin___memcpy_chk", "__builtin___memmove_chk", "__builtin___memset_chk", "__builtin_nan", "__builtin_nanf",
];
const MODELS: &[&str] = &["memcpy", "memmove", "memset", "strchr", "strrchr", "copysign", "copysignf", "strcmp", "strncmp", "memcmp", "fmin", "fmax", "fminf", "fmaxf", "exit", "_Exit", "abort", "__assert_fail"];

/// Words that no code may have, whatever clang makes of them.
fn forbidden(word: &str, cpp: bool) -> Option<String> {
    Some(match word {
        "asm" | "__asm" | "__asm__" => "inline assembly is not supported, because the prover skips it".into(),
        "volatile" | "__volatile__" | "__volatile" | "_Atomic" => format!("`{word}` is not supported, because the prover can't know who else changes the value"),
        "__builtin_unreachable" | "__builtin_assume" | "__assume__" | "assume" => format!("`{word}` is not supported, because it takes something for granted that can't be checked"),
        "auto" | "__auto_type" => format!("`{word}` is not supported, because the prover reads it as `int`. Write the type"),
        "restrict" | "__restrict" | "__restrict__" => format!("`{word}` is not supported, because the prover doesn't check that the pointers are apart"),
        "alignas" | "_Alignas" | "__declspec" | "_Thread_local" | "thread_local" | "__thread" => format!("`{word}` is not supported, because the prover ignores it"),
        "and" | "or" | "not" | "xor" | "bitand" | "bitor" | "compl" | "and_eq" | "or_eq" | "xor_eq" | "not_eq" if cpp => format!("`{word}` is not supported. Write it as a sign, such as `&&`"),
        _ if word.contains("_Float") || word.starts_with("__float") || word.starts_with("_Decimal") => format!("`{word}` is not supported, because the prover has no such type"),
        _ if ["cprover", "__verifier", "holdsup"].iter().any(|own| word.to_lowercase().contains(own)) => format!("this line uses `{word}`, so the prover could see other code than the compiler"),
        _ => return None,
    })
}

fn plain_name(kind: &str) -> &str {
    match kind {
        "LambdaExpr" => "a lambda",
        "FunctionTemplateDecl" | "ClassTemplateDecl" => "a template",
        "CXXDestructorDecl" => "a destructor",
        "CXXConversionDecl" => "a conversion operator",
        "CXXNewExpr" | "CXXDeleteExpr" => "`new` or `delete`",
        "CXXThrowExpr" | "CXXTryStmt" | "CXXCatchStmt" => "an exception",
        "CXXForRangeStmt" => "a range-based `for`",
        "CXXReinterpretCastExpr" => "`reinterpret_cast`",
        "FriendDecl" => "`friend`",
        "GCCAsmStmt" | "MSAsmStmt" | "FileScopeAsmDecl" => "inline assembly, which the prover skips",
        "GenericSelectionExpr" => "`_Generic`",
        "BinaryConditionalOperator" => "`a ?: b`. Write `a ? a : b`",
        "VAArgExpr" => "`va_arg`",
        "OffsetOfExpr" => "`offsetof`",
        "AddrLabelExpr" | "IndirectGotoStmt" => "the address of a label",
        "ImaginaryLiteral" => "a complex number",
        "TypesCompatibleExpr" | "TypeTraitExpr" => "a question about types, such as `__builtin_types_compatible_p`",
        "ChooseExpr" => "`__builtin_choose_expr`",
        "ExprWithCleanups" => "a part of a struct that a call returns. Put the struct in a variable first",
        "AtomicExpr" => "atomic operations",
        k => k,
    }
}

/// One file with everything that it includes.
pub struct Unit {
    ast: Json,
    text: String,
    own: std::path::PathBuf,
    /// Lines whose meaning the standard doesn't say, by the compilers' own warnings.
    pub unclear: Vec<Refused>,
}

pub fn read(clang: &Path, look: &Path, own: &Path, std: &[String], cwd: &Path) -> Result<Result<Unit, Refused>, String> {
    let given = std::fs::read_to_string(look).map_err(|e| e.to_string())?;
    // Pragmas and the mark for system headers would switch off warnings in the user's code.
    let text = text::loud(&given);
    std::fs::write(look, &text).map_err(|e| e.to_string())?;
    let mut args = std.to_vec();
    args.extend(["-fsyntax-only", "-Wno-everything", "-Wreturn-type", "-Wunsequenced", "-Winvalid-noreturn", "-Wreturn-stack-address", "-Xclang", "-ast-dump=json"].map(str::to_owned));
    if look.extension().is_some_and(|e| e == "i") {
        // Texts are constant then, so that writing to one shows as a conversion that drops `const`.
        args.extend(["-Xclang", "-fconst-strings"].map(str::to_owned));
    }
    args.push(look.display().to_string());
    let o = run(clang, &args, cwd, Duration::from_secs(60), 0).map_err(|e| match e {
        Stopped::Late => "clang did not finish".to_owned(),
        Stopped::CantStart(e) => e,
    })?;
    let place = |l: &str| {
        let mut p = l.splitn(3, ':');
        (p.next().unwrap_or("").to_owned(), p.next().and_then(|n| n.parse().ok()).unwrap_or(1))
    };
    let said = |kind: &'static str| o.err.lines().filter(move |l| l.contains(kind)).map(move |l| (place(l), l.split(kind).nth(1).unwrap_or(l).to_owned()));
    if o.code != Some(0) {
        let ((file, line), what) = said("error: ").next().unwrap_or((("".into(), 0), "no message".into()));
        return Ok(Err(Refused { file, line, reason: format!("clang can't read this code, and holdsup needs its view of it: {what}") }));
    }
    let unclear = said("warning: ").map(|((file, line), what)| unclear(file, line, &what)).collect();
    let ast = serde_json::from_str(&o.out).map_err(|e| format!("clang printed something unexpected: {e}"))?;
    Ok(Ok(Unit { ast, text, own: own.to_owned(), unclear }))
}

pub fn unclear(file: String, line: u32, what: &str) -> Refused {
    Refused { file, line, reason: format!("the C standard does not say what this code does: {what}") }
}

impl Unit {
    pub fn tree(&self) -> &Json {
        &self.ast
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn own(&self) -> &Path {
        &self.own
    }
    pub fn names(&self) -> Names {
        Names::of(&self.ast)
    }
    /// The names of all functions that the user's code defines, and whether other files can use them.
    pub fn defined(&self) -> BTreeSet<(String, bool)> {
        let lines = user_lines(&self.text, &self.own);
        let mut out = BTreeSet::new();
        each_top(&self.ast, &mut |d| {
            let plain = d["mangledName"].is_null() || d["mangledName"] == d["name"];
            if d["kind"] == "FunctionDecl" && plain && has_body(d) && at(&lines, start(d)).is_some() {
                out.extend(d["name"].as_str().map(|n| (n.to_owned(), d["storageClass"] != "static")));
            }
        });
        out
    }
}

pub fn kids(n: &Json) -> impl Iterator<Item = &Json> {
    n["inner"].as_array().into_iter().flatten().chain(n["array_filler"].as_array().into_iter().flatten())
}
pub fn kind(n: &Json) -> &str {
    n["kind"].as_str().unwrap_or("")
}
/// The type without typedefs.
pub fn ty(n: &Json) -> &str {
    let t = &n["type"];
    t["desugaredQualType"].as_str().or_else(|| t["qualType"].as_str()).unwrap_or("")
}
pub fn name(n: &Json) -> &str {
    n["name"].as_str().unwrap_or("")
}
fn has_body(n: &Json) -> bool {
    kids(n).any(|k| k["kind"] == "CompoundStmt")
}
pub fn start(n: &Json) -> usize {
    let begin = &n["range"]["begin"]["offset"];
    n["loc"]["offset"].as_u64().or_else(|| begin.as_u64()).unwrap_or(u64::MAX) as usize
}
/// Where a node's text starts and ends.
pub fn span(n: &Json) -> (usize, usize) {
    let r = &n["range"];
    let get = |v: &Json| v.as_u64().unwrap_or(0) as usize;
    (get(&r["begin"]["offset"]), get(&r["end"]["offset"]) + get(&r["end"]["tokLen"]))
}
fn at<'a>(lines: &'a [Line<'a>], offset: usize) -> Option<&'a Line<'a>> {
    lines.partition_point(|l| l.start <= offset).checked_sub(1).map(|i| &lines[i]).filter(|l| offset < l.start + l.text.len())
}
/// Without what only groups.
pub fn bare(mut n: &Json) -> &Json {
    while ["ParenExpr", "ConstantExpr", "ExprWithCleanups", "MaterializeTemporaryExpr"].contains(&kind(n)) || n["kind"] == "UnaryOperator" && n["opcode"] == "__extension__" {
        let Some(k) = kids(n).next() else { break };
        n = k;
    }
    n
}
/// The same, and without conversions.
pub fn core(mut n: &Json) -> &Json {
    loop {
        n = bare(n);
        match kids(n).last() {
            Some(k) if kind(n).ends_with("CastExpr") => n = k,
            _ => return n,
        }
    }
}
fn each_top<'a>(n: &'a Json, f: &mut impl FnMut(&'a Json)) {
    for d in kids(n) {
        f(d);
        if ["NamespaceDecl", "LinkageSpecDecl"].contains(&kind(d)) {
            each_top(d, f);
        }
    }
}
fn each<'a>(n: &'a Json, f: &mut impl FnMut(&'a Json)) {
    f(n);
    kids(n).for_each(|k| each(k, f));
}
/// The name of the function that a call names directly.
pub fn callee(call: &Json) -> Option<&str> {
    let f = core(kids(call).next()?);
    match kind(f) {
        "DeclRefExpr" if f["referencedDecl"]["kind"].as_str()?.ends_with("Decl") && f["referencedDecl"]["kind"] != "VarDecl" && f["referencedDecl"]["kind"] != "ParmVarDecl" => f["referencedDecl"]["name"].as_str(),
        "MemberExpr" if ty(f).contains("bound member") => f["name"].as_str(),
        _ => None,
    }
}

/// The value of an enum's constant, which can be inside a conversion.
fn constant(n: &Json) -> Option<&str> {
    if n["kind"] == "ConstantExpr" { n["value"].as_str() } else { constant(kids(n).next()?) }
}

/// What `T *` points to, without its own `const` and whether it had one.
fn pointee(t: &str) -> Option<(String, bool)> {
    let t = t.trim().trim_end_matches("const").trim_end();
    let to = t.strip_suffix('*')?.trim_end();
    if to.contains("(") {
        return Some((to.to_owned(), false));
    }
    let to = if to.contains('*') { to.strip_suffix("const").map(|x| (x, true)) } else { to.strip_prefix("const ").map(|x| (x, true)) }.unwrap_or((to, false));
    Some((to.0.trim().to_owned(), to.1))
}
fn byte(t: &str) -> bool {
    ["char", "signed char", "unsigned char", "void"].contains(&t)
}
fn same_size(a: &str, b: &str) -> bool {
    let plain = |t: &str| match t {
        "unsigned int" => "int".to_owned(),
        "signed char" => "char".to_owned(),
        t => t.strip_prefix("unsigned ").unwrap_or(t).to_owned(),
    };
    plain(a) == plain(b)
}

/// Text for what CBMC reads: the line of the user's code, counted from the first one, the place in it, and the expression that this belongs to.
pub struct Insertion {
    pub line: usize,
    pub at: usize,
    pub text: String,
    pub within: Option<(usize, usize)>,
}

/// All units of one proof, and what is in them by name.
pub struct Look<'a> {
    cpp: bool,
    units: &'a [Unit],
    /// What the names from look.h start with.
    key: &'a str,
    lines: Vec<Vec<Line<'a>>>,
    functions: BTreeMap<&'a str, Vec<(usize, &'a Json)>>,
    globals: BTreeMap<&'a str, Vec<(usize, &'a Json)>>,
    /// Structs, unions, classes, enums and typedefs. Those without a name are under "".
    types: BTreeMap<&'a str, Vec<(usize, &'a Json)>>,
    /// The user's functions that a compiler takes for its own.
    builtin: &'a BTreeSet<String>,
    effects: Effects<'a>,
    /// Whether a pointer to `char` can lead to something else than a `char`.
    bytes: bool,
    /// For each file in C++, and the places where CBMC takes a name for something else.
    scopes: Vec<Scopes<'a>>,
    /// Whether no standard is named, so that what is proven has to be right for all of them.
    any_std: bool,
    misread: Vec<Vec<Refused>>,
    /// Constants in C of an enum that has one that is no `int`. Only some versions of gcc and clang give all of them the same type then.
    large: BTreeSet<(usize, &'a str)>,
}

/// What a contract says beyond its rules, and whether it divides floats where `checks` can't hide them from CBMC.
#[derive(Default, Debug)]
pub struct Notes(pub Vec<String>, pub bool);

impl<'a> Look<'a> {
    pub fn new(units: &'a [Unit], cpp: bool, any_std: bool, key: &'a str, builtin: &'a BTreeSet<String>) -> Self {
        let lines: Vec<_> = units.iter().map(|u| user_lines(&u.text, &u.own)).collect();
        let (mut functions, mut globals, mut types) = (BTreeMap::<&str, Vec<_>>::new(), BTreeMap::<&str, Vec<_>>::new(), BTreeMap::<&str, Vec<_>>::new());
        for (i, u) in units.iter().enumerate() {
            each_top(&u.ast, &mut |d| {
                if d["kind"] == "VarDecl" {
                    globals.entry(name(d)).or_default().push((i, d));
                }
            });
            each(&u.ast, &mut |d| match kind(d) {
                "FunctionDecl" | "CXXMethodDecl" | "CXXConstructorDecl" => functions.entry(name(d)).or_default().push((i, d)),
                "RecordDecl" | "CXXRecordDecl" | "EnumDecl" | "TypedefDecl" | "TypeAliasDecl" if start(d) != usize::MAX => {
                    // `using shop::Kind;` lists it once more.
                    let all = types.entry(name(d)).or_default();
                    if !all.iter().any(|(j, old): &(usize, &Json)| i == *j && old["id"] == d["id"]) {
                        all.push((i, d));
                    }
                }
                _ => {}
            });
        }
        let effects = Effects::new(&units.iter().map(|u| &u.ast).collect::<Vec<_>>(), &functions);
        let mut bytes = false;
        for u in units {
            each(&u.ast, &mut |n| {
                let to = if n["castKind"] == "BitCast" { pointee(ty(n)).filter(|p| byte(&p.0) && p.0 != "void") } else { None };
                let from = to.and_then(|_| kids(n).last());
                bytes |= from.is_some_and(|e| !matches!(callee(core(e)), Some("malloc" | "calloc" | "realloc")) && !pointee(ty(e)).is_some_and(|p| byte(&p.0) && p.0 != "void"));
            });
        }
        let scopes: Vec<Scopes> = units.iter().filter(|_| cpp).map(|u| Scopes::of(&u.ast)).collect();
        let misread = scopes.iter().zip(&lines).map(|(s, lines)| {
            let words: Vec<(usize, &str)> = lines.iter().filter(|l| !l.text.trim_start().starts_with('#')).flat_map(|l| text::tokens(l.text).into_iter().map(|(o, t)| (o + l.start, t))).collect();
            s.misread(&words).into_iter().filter_map(|(p, w)| {
                let l = at(lines, p)?;
                Some(Refused { file: l.file.clone(), line: l.line, reason: format!("there is more than one `{w}`, and the prover would take another one here than the compiler, because it also sees what is declared later. Move that one up, write which one you mean, such as `::{w}`, or give one of them another name") })
            }).collect()
        }).collect();
        let mut large = BTreeSet::new();
        for (i, u) in units.iter().enumerate().filter(|_| !cpp) {
            each(&u.ast, &mut |n| {
                let constants = || kids(n).filter(|c| c["kind"] == "EnumConstantDecl");
                if n["kind"] == "EnumDecl" && constants().any(|c| ty(c) != "int") {
                    large.extend(constants().filter_map(|c| Some((i, c["id"].as_str()?))));
                }
            });
        }
        Look { cpp, units, key, lines, functions, globals, types, builtin, effects, bytes, scopes, any_std, misread, large }
    }

    /// The names of what is in the program, without what is inside of functions, and whether the user's files declare it.
    pub fn declared(&self) -> BTreeMap<&'a str, bool> {
        let mut out: BTreeMap<&str, bool> = LIBRARY.iter().chain(MODELS).map(|n| (*n, false)).collect();
        for (i, u) in self.units.iter().enumerate() {
            let mut add = |d: &'a Json| *out.entry(name(d)).or_default() |= at(&self.lines[i], start(d)).is_some();
            each(&u.ast, &mut |d| {
                // In C, `struct node` and `node` are two things.
                if ["FunctionDecl", "CXXMethodDecl", "FieldDecl", "EnumConstantDecl", "TypedefDecl", "TypeAliasDecl"].contains(&kind(d)) || self.cpp && kind(d) == "CXXRecordDecl" {
                    add(d);
                }
            });
            each_top(&u.ast, &mut |d| if d["kind"] == "VarDecl" { add(d) });
        }
        out.remove("");
        out
    }

    /// Whether everything that this contract reaches is on the lists.
    pub fn contract(&self, label: &str) -> Result<Notes, Refused> {
        let mut w = Walk {
            l: self,
            unit: 0,
            contract: false,
            stack: vec![],
            at: (String::new(), 0),
            todo: vec![],
            done: BTreeSet::new(),
            good: BTreeSet::new(),
            overloads: BTreeMap::new(),
            to_void: vec![],
            from_void: vec![],
            parts: vec![],
            steps: BTreeSet::new(),
            lasting: BTreeSet::new(),
            notes: Notes::default(),
            proof: self.functions.get(format!("{}contract_{label}", self.key).as_str()).and_then(|ds| self.file(ds[0])).unwrap_or_default().to_owned(),
        };
        let stop = |w: &Walk, reason: String| Refused { file: w.at.0.clone(), line: w.at.1, reason };
        w.whole(label).map_err(|why| stop(&w, why))?;
        for i in 0..self.units.len() {
            w.unit = i;
            w.text().map_err(|why| stop(&w, why))?;
            if let Some(r) = self.units[i].unclear.iter().chain(self.misread.get(i).into_iter().flatten()).find(|r| w.reaches(r)) {
                return Err(Refused { file: r.file.clone(), reason: r.reason.clone(), ..*r });
            }
        }
        w.stays().map_err(|why| stop(&w, why))?;
        if !w.lasting.is_empty() {
            let names: Vec<String> = w.lasting.iter().map(|n| format!("`{n}`")).collect();
            w.note(&format!("no other code changed {} before, so that the values are still those from the source", names.join(", ")));
        }
        Ok(w.notes)
    }

    /// The file that something is written in, if it is one of the user's.
    fn file(&self, (i, d): (usize, &Json)) -> Option<&str> {
        at(&self.lines[i], start(d)).map(|l| l.file.as_str())
    }

    /// Two files that each say something else about one name. The compiler never sees both.
    pub fn disagree(&self) -> Option<Refused> {
        if self.units.len() < 2 {
            return None;
        }
        let place = |(i, d): (usize, &Json), reason: String| {
            let l = at(&self.lines[i], start(d));
            Some(Refused { file: l.map_or(String::new(), |l| l.file.clone()), line: l.map_or(0, |l| l.line), reason })
        };
        let mine = |(i, d): &(usize, &Json)| at(&self.lines[*i], start(d)).is_some();
        // The enum that a constant is in.
        let mut enums: BTreeMap<(usize, &str), &Json> = BTreeMap::new();
        for (i, u) in self.units.iter().enumerate() {
            each(&u.ast, &mut |n| {
                if n["kind"] == "EnumDecl" {
                    enums.extend(kids(n).filter_map(|k| Some(((i, k["id"].as_str()?), n))));
                }
            });
        }
        let text = |d: (usize, &'a Json)| self.meaning(d, &enums, &mut BTreeSet::new());
        for (n, ds) in &self.types {
            let whole: Vec<_> = ds.iter().copied().filter(|d| mine(d) && !n.is_empty() && (kids(d.1).next().is_some() || ["TypedefDecl", "TypeAliasDecl"].contains(&kind(d.1)))).collect();
            if let Some(d) = whole.iter().skip(1).find(|d| d.0 != whole[0].0 && text(**d) != text(whole[0])) {
                return place(*d, format!("the type `{n}` is something else in another file of this proof, and the prover mixes them up"));
            }
        }
        for (n, ds) in self.functions.iter().chain(&self.globals) {
            let shared: Vec<_> = ds.iter().copied().filter(|d| mine(d) && d.1["storageClass"] != "static" && !n.contains(self.key)).collect();
            if let Some(d) = shared.iter().skip(1).find(|d| !self.cpp && self.canonical(d.1) != self.canonical(shared[0].1)) {
                return place(*d, format!("`{n}` has another type in another file of this proof: `{}` and `{}`", self.canonical(d.1), self.canonical(shared[0].1)));
            }
            // Those that a file has for itself are `static` for CBMC, see `checks`.
            let bodies: Vec<_> = shared.iter().copied().filter(|d| has_body(d.1) || d.1["init"].is_string() && !self.own(*d)).collect();
            if let Some(d) = bodies.iter().find(|d| bodies.iter().any(|o| o.0 < d.0 && o.1["mangledName"] == d.1["mangledName"] && text(*o) != text(**d))) {
                return place(*d, format!("`{n}` is defined differently in two files of this proof"));
            }
        }
        None
    }

    /// The text, and what the names in it stand for. What only this file can see is a part of that.
    fn meaning(&self, (i, d): (usize, &'a Json), enums: &BTreeMap<(usize, &str), &'a Json>, seen: &mut BTreeSet<usize>) -> String {
        let (a, b) = span(d);
        let mut all = text::tokens(self.units[i].text.get(a..b).unwrap_or("")).into_iter().map(|t| t.1).collect::<Vec<_>>().join(" ");
        let mut more: Vec<&'a Json> = Vec::new();
        each(d, &mut |n| {
            // `struct (unnamed at a.c:3:1)`
            all += &format!(" {}", ty(n).split(" at ").enumerate().map(|(i, t)| if i == 0 { t } else { t.split_once(')').map_or("", |t| t.1) }).collect::<String>());
            let to = &n["referencedDecl"];
            all += self.scopes.get(i).and_then(|s| s.home(&to["id"])).unwrap_or("");
            more.extend(enums.get(&(i, to["id"].as_str().unwrap_or(""))));
            let here = || [&self.functions, &self.globals].into_iter().filter_map(|m| m.get(name(to))).flatten().filter(|o| o.0 == i);
            if let Some(one) = here().find(|o| o.1["id"] == to["id"]) {
                let same: Vec<_> = here().filter(|o| o.1["mangledName"] == one.1["mangledName"]).collect();
                if same.iter().any(|o| o.1["storageClass"] == "static" || self.own(**o)) {
                    more.extend(same.iter().map(|o| o.1).filter(|d| has_body(d) || d["init"].is_string()));
                }
            }
        });
        for m in more {
            if seen.insert(std::ptr::from_ref(m) as usize) {
                all += &self.meaning((i, m), enums, seen);
            }
        }
        all
    }

    /// Whether a variable outside of functions belongs to one file without the word `static`, as a `const` in C++ does. CBMC doesn't know that.
    fn own(&self, (i, d): (usize, &Json)) -> bool {
        let (n, linked) = (name(d), d["mangledName"].as_str().unwrap_or(""));
        // `x` in a namespace `modeL` is `_ZN5modeL1xE`, and has nothing to do with this.
        let fixed = ty(d).contains("const");
        self.cpp && d["storageClass"].is_null() && fixed && [linked, linked.strip_suffix('E').unwrap_or("")].iter().any(|l| l.ends_with(&format!("L{}{n}", n.len())))
            && !self.globals[n].iter().any(|o| o.0 == i && o.1["storageClass"] == "extern" && o.1["mangledName"] == linked)
    }

    /// Text to put into what CBMC reads, so that it checks more.
    pub fn checks(&self, unit: usize) -> Result<Vec<Insertion>, Refused> {
        let mut out: Vec<Insertion> = Vec::new();
        let lines = &self.lines[unit];
        let mut add = |offset: usize, text: String, first: bool, within: Option<&Json>| {
            let Some(i) = lines.partition_point(|l| l.start <= offset).checked_sub(1).filter(|i| offset <= lines[*i].start + lines[*i].text.len()) else { return false };
            let (from, end) = (lines[i].start, lines[i].start + lines[i].text.len());
            let within = within.map(span).filter(|(a, b)| from <= *a && a < b && *b <= end).map(|(a, b)| (a - from, b - from));
            let new = Insertion { line: i, at: offset - from, text, within };
            // What belongs around the others at the same place comes first at a start and last at an end.
            let at = out.partition_point(|o| (o.line, o.at) < (new.line, new.at) || !first && (o.line, o.at) == (new.line, new.at));
            out.insert(at, new);
            true
        };
        // Several of them can start with the same `const`.
        let own: BTreeSet<usize> = self.globals.values().flatten().filter(|d| d.0 == unit && at(lines, start(d.1)).is_some() && !name(d.1).contains(self.key) && self.own(**d)).map(|d| span(d.1).0).collect();
        for from in own {
            if !add(from, "static ".into(), true, None) {
                let l = at(lines, from);
                return Err(Refused { file: l.map_or(String::new(), |l| l.file.clone()), line: l.map_or(0, |l| l.line), reason: "a constant is written over places that holdsup can't follow".into() });
            }
        }
        let mut once = BTreeSet::new();
        for (i, d) in self.functions.values().flatten().filter(|(i, d)| *i == unit && has_body(d)) {
            let Some(line) = at(&self.lines[*i], start(d)) else { continue };
            let body = kids(d).find(|k| k["kind"] == "CompoundStmt").unwrap_or(&Json::Null);
            let stop = |reason: &str| Err(Refused { file: line.file.clone(), line: line.line, reason: reason.into() });
            let contract = name(d).starts_with(self.key);
            // From the outside to the inside, as what comes later.
            let mut wrap: Vec<(&Json, String, String, Option<&Json>)> = Vec::new();
            let mut fixed = Vec::new();
            each(d, &mut |n| if constant_here(n, self.cpp) { fixed.push(span(n)) });
            each(d, &mut |n| {
                if !fixed.iter().any(|(a, b)| (*a..*b).contains(&start(n))) {
                    self.values(n, &mut wrap);
                    // Elsewhere, `each_formed` finds them.
                    if let Some(Formed { of, items: Some(items) }) = into_array(n, true).filter(|_| contract) {
                        wrap.push((of, "holdsup_index((".into(), format!("), {items}ul)"), Some(n)));
                    }
                }
                // CBMC divides two constants by itself, and can be one bit off, as in `1 / 0.49999999999999994`. So it must not know one of them.
                if let Some((by, t)) = divides(n).filter(|_| !contract && !fixed.iter().any(|(a, b)| (*a..*b).contains(&start(n)))) {
                    wrap.push((by, format!("holdsup_{t}(("), "))".to_owned(), None));
                }
                if let (false, Some((name, which))) = (contract, self.memory(*i, n)) {
                    wrap.push((name, format!("holdsup_{which}_"), String::new(), None));
                }
                if !self.cpp {
                    return;
                }
                // CBMC takes the values of an `enum : unsigned char` for signed ones.
                let compared = n["kind"] == "BinaryOperator" && ["<", "<=", ">", ">="].contains(&n["opcode"].as_str().unwrap_or(""));
                if compared || n["castKind"] == "IntegralCast" {
                    let own = |e: &Json| self.enum_type(ty(e)).and_then(|d| self.own_type(d)).filter(|t| t != "int");
                    wrap.extend(kids(n).filter_map(|e| Some((e, format!("({})(", own(e)?), ")".to_owned(), None))));
                }
                if n["castKind"] == "IntegralCast" && self.is_enum(ty(n)) {
                    // What isn't supported is refused where a contract gets to it.
                    if let (Ok((own, end)), Some(e)) = (self.from_number(ty(n)), kids(n).last()) {
                        let fits = core(e)["kind"] == "IntegerLiteral" && core(e)["value"].as_str().and_then(|v| v.parse::<u64>().ok()).is_some_and(|v| v < end);
                        if !fits {
                            wrap.push(if own.is_empty() { (e, "holdsup_enum((".to_owned(), format!("), {end}ul)"), None) } else { (e, format!("({own})("), ")".to_owned(), None) });
                        }
                    }
                }
                // CBMC takes the type of the last side for the whole. `Walk` refuses that in contracts.
                let to = ty(n).trim_start_matches("const ");
                if !contract && n["kind"] == "ConditionalOperator" && NUMBERS.contains(&to) {
                    wrap.extend(kids(n).skip(1).filter(|s| converts(s)).map(|s| (s, format!("(({to})("), "))".to_owned(), None)));
                }
            });
            for (e, before, after, within) in wrap {
                let (a, b) = span(e);
                // clang lists a default argument again at each call, and a method of a class in a function twice.
                if !once.insert((a, b, before.clone())) {
                    continue;
                }
                // Where a line comes from would get lost in the comment.
                if before.starts_with("*/") && within.and_then(|n| kids(n).next()).is_some_and(|p| self.units[*i].text.get(span(p).1..a).is_none_or(|t| t.contains('#'))) {
                    return stop("a comparison of pointers is written over places that holdsup can't follow");
                }
                if !(add(b, after, true, within) && add(a, before, false, within)) {
                    return stop("a conversion is written over places that holdsup can't follow");
                }
            }
            if contract {
                continue; // `Walk` refuses the rest there.
            }
            // Parameters end with the call, but not for CBMC. Variables do.
            let (mut open, mut close) = (String::new(), String::new());
            for p in kids(d).filter(|p| p["kind"] == "ParmVarDecl" && !ty(p).ends_with('&') && self.effects.addressed(p)) {
                let (n, k) = (name(p), self.key);
                open += &format!("__typeof__({n}) {k}p_{n} = {n}; ");
                close += &format!("__typeof__({k}p_{n}) {n} = {k}p_{n}; ");
            }
            let mut all = Vec::new();
            each_formed(body, None, self.cpp, &mut all);
            // From the outside to the inside
            for f in all.into_iter().filter(|f| !(self.cpp && row(f))) {
                let (a, b) = span(f.of);
                let text = self.units[*i].text.get(a..b).unwrap_or("");
                // CBMC's C++ doesn't find arrays in `__typeof__`.
                let to = if self.cpp { ty(f.of).to_owned() } else { format!("__typeof__({text})") };
                let ok = match f.items {
                    Some(n) => add(b, format!("), {n}ul)"), true, None) && add(a, "holdsup_index((".into(), false, None),
                    None if kind(f.of) == "ArraySubscriptExpr" => add(b, format!("), sizeof({to}))))"), true, None) && add(a, format!("(*(({to} *)holdsup_there(&("), false, None),
                    None => add(b, format!("), sizeof(*({text}))))"), true, None) && add(a, format!("(({to})holdsup_there(("), false, None),
                };
                if !ok {
                    return stop("the address of a part of something is written over places that holdsup can't follow");
                }
            }
            if !open.is_empty() {
                let (a, b) = span(body);
                if kind(d) == "CXXConstructorDecl" || !(add(a + 1, format!(" {open}{{ {close}"), true, None) && add(b - 1, " }".into(), false, None)) {
                    return stop("the address of a parameter, is not supported here. Copy it into a variable first");
                }
            }
        }
        Ok(out)
    }

    /// What checks the pointers whose value counts here, see `holdsup_alive` in `models.c`.
    fn values(&self, n: &'a Json, wrap: &mut Vec<(&'a Json, String, String, Option<&'a Json>)>) {
        for e in tested(n, self.cpp) {
            wrap.push((e, "holdsup_alive((".into(), "))".into(), Some(if kind(n).ends_with("Stmt") { e } else { n })));
        }
        // CBMC does the same for `<` and `-`.
        if let Some((p, q)) = compared(n) {
            wrap.push((p, "(holdsup_same((".into(), "), /*".into(), Some(n)));
            wrap.push((q, "*/ (".into(), format!(")) {} 0)", if n["opcode"] == "==" { "!=" } else { "==" }), Some(n)));
        }
    }

    /// The name of the function in a call of `memcpy`, `memmove` or `memset`, and which one of those in `models.c` CBMC gets for it. The one with
    /// the plain name is right for everything, but slow. For `malloc` and the like it is the one that looks at the size.
    fn memory(&self, unit: usize, call: &'a Json) -> Option<(&'a Json, String)> {
        let f = callee(call).filter(|f| call["kind"] == "CallExpr" && ["memcpy", "memmove", "memset", "malloc", "calloc", "realloc"].contains(f))?;
        let name = core(kids(call).next()?);
        let (a, b) = span(name);
        if f.ends_with("alloc") {
            return Some((name, "sized".into()));
        }
        let args: Vec<&Json> = kids(call).skip(1).collect();
        let &[to, from, length] = &args[..] else { return None };
        if self.units[unit].text.get(a..b) != Some(f) {
            return None; // `std::memcpy`
        }
        let items: Vec<String> = [to, from].iter().take(if f == "memset" { 1 } else { 2 }).map(|e| ty(core(e))).map(|t| pointee(t).map_or_else(|| t.split('[').next().unwrap_or(t).to_owned(), |p| p.0)).collect();
        let chars = !self.bytes && items.iter().all(|t| byte(t) && t != "void");
        if chars || written(length) {
            return Some((name, "fixed".into()));
        }
        let sizes = items.iter().map(|t| self.unit(t, 0)).collect::<Option<Vec<_>>>()?;
        Some((name, sizes.iter().min()?.to_string()))
    }

    /// The largest number of bytes that all numbers in a type can be made of, which is where its items start and end.
    fn unit(&self, t: &str, depth: u32) -> Option<u32> {
        let t = self.whole_type(t.split('[').next().unwrap_or(t)).replace("const", "");
        Some(match t.trim() {
            "char" | "signed char" | "unsigned char" | "_Bool" | "bool" => 1,
            "short" | "unsigned short" => 2,
            "int" | "unsigned int" | "float" => 4,
            "long" | "unsigned long" | "long long" | "unsigned long long" | "double" => 8,
            t if t.ends_with('*') => 8,
            t => {
                let of = t.rsplit([' ', ':']).next().filter(|n| !n.is_empty() && depth < 9 && !t.contains(['*', '(']))?;
                let whole = |d: &&(usize, &Json)| kind(d.1).ends_with("RecordDecl") && kids(d.1).next().is_some();
                let fields = kids(self.types.get(of)?.iter().find(whole)?.1).filter(|f| f["kind"] == "FieldDecl");
                fields.map(|f| self.unit(ty(f), depth + 1)).collect::<Option<Vec<_>>>()?.into_iter().max()?
            }
        })
    }

    /// The type of a function or variable without typedefs, and `()` as `(void)`.
    fn canonical(&self, d: &Json) -> String {
        let t = self.whole_type(ty(d));
        if self.cpp { t } else { t.replace("()", "(void)") }
    }

    /// A type without typedefs, also those inside it, which clang leaves.
    fn whole_type(&self, t: &str) -> String {
        let mut out: Vec<String> = Vec::new();
        for (_, t) in text::tokens(t) {
            let alias = self.types.get(t).and_then(|ds| ds.iter().find(|d| kind(d.1) == "TypedefDecl"));
            let known = out.last().is_some_and(|l: &String| ["struct", "union", "enum"].contains(&l.as_str()));
            // A struct can have the same name as its typedef.
            out.push(alias.filter(|a| !known && ty(a.1) != t).map_or_else(|| t.to_owned(), |a| self.whole_type(ty(a.1))));
        }
        // As clang writes it.
        out.join(" ").replace("* *", "**").replace("* *", "**").replace("( ", "(").replace(" )", ")")
    }

    /// Whether this is a signed type with less room than an `int`, wherever its name means something.
    pub fn small(&self, t: &str) -> bool {
        ["char", "signed char", "short", "short int", "signed short int"].contains(&t)
            || self.types.get(t).is_some_and(|ds| ds.iter().all(|d| ["TypedefDecl", "TypeAliasDecl"].contains(&kind(d.1)) && self.small(ty(d.1))))
    }

    /// The functions that CBMC may mean with a name such as `shop::Row::at(this,unsigned_long_int)`.
    fn called(&self, function: &str) -> Option<&Vec<(usize, &'a Json)>> {
        let f = function.split('(').next().unwrap_or(function);
        let f = f.rsplit("::").next().unwrap_or(f);
        let contract = f.strip_prefix("holdsup_").filter(|f| f.starts_with("contract_")).map(|f| format!("{}{f}", self.key));
        self.functions.get(contract.as_deref().unwrap_or(f))
    }

    /// Whether every `-` in the functions of this name is between two pointers. CBMC takes a negative result for an overflow there.
    pub fn only_distances(&self, function: &str) -> bool {
        let Some(functions) = self.called(function) else { return false };
        let mut other = false;
        for (_, d) in functions {
            each(d, &mut |n| {
                let op = n["opcode"].as_str().unwrap_or("");
                other |= op == "-=" || op == "--" || op == "-" && !(n["kind"] == "BinaryOperator" && kids(n).all(|k| ty(k).ends_with('*')));
            });
        }
        !other
    }

    /// Whether a conversion that CBMC complains about, such as `(signed long int)(n + 1)`, may be the one that it makes for `p + n` or `p[n]`. There, a
    /// number that doesn't fit is undefined behaviour. In a cast it is fine. CBMC mentions equal ones only once, so its line doesn't tell them
    /// apart: only the names in it do. Without a function, it is about the first values of variables, or in C++ also about those of members in a
    /// constructor, or about default arguments.
    pub fn offset(&self, function: Option<&str>, conversion: &str) -> bool {
        let (mut any, mut near, mut names) = (false, BTreeSet::new(), BTreeSet::new());
        let named = |n: &'a Json| [name(&n["referencedDecl"]), if ["VarDecl", "ParmVarDecl", "MemberExpr"].contains(&kind(n)) { name(n) } else { "" }];
        let mut read = |i: usize, d: &'a Json| each(d, &mut |n| {
            names.extend(named(n));
            let moves = n["kind"] == "ArraySubscriptExpr" || ["+", "-", "+=", "-="].contains(&n["opcode"].as_str().unwrap_or(""));
            let points = |e: &Json| ty(e).contains(['*', '[']);
            if moves && kids(n).any(points) {
                for e in kids(n).filter(|e| !points(e)) {
                    let (a, b) = span(e);
                    any = true;
                    each(e, &mut |n| near.extend(named(n)));
                    near.extend(text::tokens(self.units[i].text.get(a..b).unwrap_or("")).into_iter().map(|t| t.1));
                }
            }
        });
        match function {
            Some(f) => match self.called(f) {
                Some(ds) => ds.iter().for_each(|(i, d)| read(*i, d)),
                None => return true,
            },
            None => {
                let lasts = |n: &Json| n["storageClass"] == "static" || self.globals.get(name(n)).is_some_and(|ds| ds.iter().any(|d| std::ptr::eq(d.1, n)));
                self.units.iter().enumerate().for_each(|(i, u)| each(&u.ast, &mut |n| if ["CXXCtorInitializer", "ParmVarDecl"].contains(&kind(n)) || n["kind"] == "VarDecl" && lasts(n) { read(i, n) }));
            }
        }
        // CBMC gives names of its own to results of calls and the like.
        let own = |w: &str| w.starts_with("tmp") || w.starts_with("return_value");
        let words = text::tokens(conversion);
        let tag = |i: usize| i > 0 && ["struct", "union", "enum"].contains(&words[i - 1].1);
        any && !words.iter().enumerate().any(|(i, (_, w))| names.contains(w) && !near.contains(w) && !own(w) && !tag(i))
    }

    fn is_enum(&self, t: &str) -> bool {
        let t = t.trim_start_matches("const ");
        if t.contains(['*', '[', '(']) {
            return false;
        }
        t.starts_with("enum ") || self.cpp && self.types.get(t.rsplit("::").next().unwrap_or(t)).is_some_and(|ds| ds.iter().any(|d| d.1["kind"] == "EnumDecl" && self.own_type(d.1).is_none_or(|t| t != "int")))
    }
    /// The type that an enum in C++ asks for.
    fn own_type(&self, d: &Json) -> Option<String> {
        d["fixedUnderlyingType"]["qualType"].as_str().map(|t| self.whole_type(t))
    }
    /// Whether a type has an enum in it whose size CBMC gets wrong. It takes all of them for an `int`.
    fn odd_enum(&self, t: &str) -> bool {
        self.cpp && !t.contains('*') && text::tokens(t).iter().any(|w| self.types.get(w.1).is_some_and(|ds| ds.iter().any(|d| {
            d.1["kind"] == "EnumDecl" && self.own_type(d.1).is_some_and(|t| t != "int") || ["TypedefDecl", "TypeAliasDecl"].contains(&kind(d.1)) && !ty(d.1).contains(w.1) && self.odd_enum(ty(d.1))
        })))
    }

    fn enum_type(&self, t: &str) -> Option<&'a Json> {
        let t = t.trim_start_matches("const ");
        self.types.get(t.rsplit("::").next().unwrap_or(t))?.iter().map(|d| d.1).find(|d| d["kind"] == "EnumDecl" && kids(d).next().is_some())
    }

    /// How a number becomes a value of this enum in C++: a type to convert it to before that, or how many values there are from 0 on.
    fn from_number(&self, t: &str) -> Result<(String, u64), String> {
        let d = self.enum_type(t);
        let own = d.and_then(|d| self.own_type(d));
        match own.as_deref() {
            Some("bool" | "char" | "signed char" | "unsigned char" | "short" | "unsigned short") => return Ok((own.unwrap_or_default(), 128)),
            Some(_) => return no("a number that becomes a value of an enum with this type. Give the enum the type `int`, as in `enum E : int`"),
            None => {}
        }
        let mut last = Some(0_u64);
        let mut largest = 0;
        for c in d.into_iter().flat_map(kids).filter(|c| c["kind"] == "EnumConstantDecl") {
            let given = kids(c).next();
            last = given.map_or(last, |g| constant(g)?.parse().ok());
            largest = largest.max(last.unwrap_or(0));
            match &mut last {
                Some(v) => *v += 1,
                None => return no("a number that becomes a value of an enum with negative values. Give the enum the type `int`, as in `enum E : int`"),
            }
        }
        Ok((String::new(), (largest + 1).next_power_of_two().max(2)))
    }

    fn body(&self, unit: usize, name: &str) -> Vec<(usize, &'a Json)> {
        let all = self.functions.get(name).map_or(&[][..], |v| v);
        let with: Vec<_> = all.iter().copied().filter(|d| has_body(d.1)).collect();
        let here: Vec<_> = with.iter().copied().filter(|d| d.0 == unit).collect();
        if here.is_empty() { with.into_iter().filter(|d| d.1["storageClass"] != "static").collect() } else { here }
    }
}

/// The address of something that nobody reads or writes there. Neither the pointer nor the index in it is checked by CBMC.
struct Formed<'a> {
    /// A pointer that has to lead to something, or an index.
    of: &'a Json,
    /// How many items there are for the index, and one more if it may be just past the end.
    items: Option<u64>,
}

/// Whether a type is a pointer to a function, such as `int (*)(void (**)(int))`, and not one to such a pointer.
fn to_function(t: &str) -> bool {
    let Some((_, mut t)) = t.split_once("(*") else { return false };
    loop {
        t = t.trim_start().trim_start_matches("const").trim_start();
        match t.strip_prefix("(*") {
            // What a function returns stands around it.
            Some(inner) => t = inner,
            None => return t.strip_prefix(')').is_some_and(|t| t.trim_start().starts_with('(')),
        }
    }
}
/// A pointer to something else than a function, which always stays where it is.
fn to_data(e: &Json) -> bool {
    ty(e).contains('*') && !to_function(ty(e))
}
fn nowhere(e: &Json) -> bool {
    ["IntegerLiteral", "GNUNullExpr", "CXXNullPtrLiteralExpr"].contains(&kind(core(e)))
}
/// The two pointers that this compares.
fn compared(n: &Json) -> Option<(&Json, &Json)> {
    let both = n["kind"] == "BinaryOperator" && ["==", "!="].contains(&n["opcode"].as_str().unwrap_or(""));
    let (p, q) = (kids(n).next()?, kids(n).nth(1)?);
    (both && to_data(p) && to_data(q) && !nowhere(p) && !nowhere(q)).then_some((p, q))
}
/// The pointers that this asks for being null.
fn tested(n: &Json, cpp: bool) -> Vec<&Json> {
    let op = n["opcode"].as_str().unwrap_or("");
    let all: Vec<&Json> = match kind(n) {
        "BinaryOperator" if ["==", "!="].contains(&op) && kids(n).any(nowhere) => kids(n).collect(),
        "BinaryOperator" if ["&&", "||"].contains(&op) => kids(n).collect(),
        "UnaryOperator" if op == "!" => kids(n).collect(),
        "IfStmt" | "WhileStmt" | "ConditionalOperator" if !cpp => kids(n).take(1).collect(),
        "DoStmt" if !cpp => kids(n).last().into_iter().collect(),
        "ForStmt" if !cpp => kids(n).nth(2).into_iter().collect(),
        _ if n["castKind"] == "PointerToBoolean" => kids(n).collect(),
        _ => vec![],
    };
    all.into_iter().filter(|e| to_data(e) && !nowhere(e)).collect()
}

/// Whether a number is written in the code, so that CBMC knows it too.
fn written(n: &Json) -> bool {
    let n = core(n);
    match kind(n) {
        "IntegerLiteral" | "CharacterLiteral" | "UnaryExprOrTypeTraitExpr" => true,
        "BinaryOperator" => kids(n).all(written),
        "DeclRefExpr" => n["referencedDecl"]["kind"] == "EnumConstantDecl",
        _ => false,
    }
}

/// An index into an array of known length. CBMC only checks that the address is inside of the whole variable or memory if something leads to the
/// array, not the lower end if it is a part of something, and nothing in `table[i](x)` with a constant table. `own` counts variables, too.
fn into_array(n: &Json, own: bool) -> Option<Formed<'_>> {
    fn led_to(e: &Json) -> bool {
        let e = bare(e);
        let first = kids(e).next();
        match kind(e) {
            "DeclRefExpr" => ty(&e["referencedDecl"]).contains('&'),
            "MemberExpr" => e["isArrow"] == true || first.is_none_or(led_to),
            "ArraySubscriptExpr" => first.is_none_or(|b| bare(b)["castKind"] != "ArrayToPointerDecay" || kids(bare(b)).next().is_none_or(led_to)),
            _ => true,
        }
    }
    let mut all = Vec::new();
    let array = kids(n).next().map(bare).filter(|b| n["kind"] == "ArraySubscriptExpr" && b["castKind"] == "ArrayToPointerDecay").and_then(|b| kids(b).next());
    if array.is_some_and(|a| own || led_to(a)) {
        formed(n, false, &mut all);
    }
    let index = kids(n).nth(1)?;
    all.into_iter().find(|f| std::ptr::eq(f.of, index))
}

/// All of these in an expression that names a place. `last` if nothing follows the item of an array, which then may be the one past the end.
fn formed<'a>(e: &'a Json, last: bool, out: &mut Vec<Formed<'a>>) {
    let e = bare(e);
    let Some(first) = kids(e).next() else { return };
    match kind(e) {
        "MemberExpr" if e["isArrow"] == true => pointer(first, out),
        "MemberExpr" => formed(first, false, out),
        "UnaryOperator" if e["opcode"] == "*" && (!ty(e).contains('(') || ty(e).contains("(*")) => pointer(first, out),
        "UnaryOperator" | "CompoundAssignOperator" => {}
        "ArraySubscriptExpr" => {
            let (base, index) = (bare(first), kids(e).nth(1));
            if base["castKind"] == "ArrayToPointerDecay" {
                let array = kids(base).next().map_or(&Json::Null, bare);
                let size = ty(array).split('[').nth(1).and_then(|n| n.split(']').next()?.parse::<u64>().ok());
                let fits = |n: u64| index.map(core).filter(|i| kind(i) == "IntegerLiteral").and_then(|i| i["value"].as_str()?.parse::<u64>().ok()).is_some_and(|i| i < n);
                // Behind a part of something comes the next part, and CBMC wouldn't notice if that is used.
                let last = last && kind(array) == "DeclRefExpr" && !ty(&array["referencedDecl"]).contains('&');
                if let (Some(n), Some(of)) = (size.map(|n| n + u64::from(last)), index) {
                    if !fits(n) {
                        out.push(Formed { of, items: Some(n) });
                    }
                }
                formed(array, false, out);
            } else if !last {
                // CBMC only looks at the arithmetic, which may go just past the end.
                out.push(Formed { of: e, items: None });
            }
        }
        "ConditionalOperator" => kids(e).skip(1).for_each(|k| formed(k, last, out)),
        "BinaryOperator" if e["opcode"] == "," => kids(e).last().into_iter().for_each(|k| formed(k, last, out)),
        k if k.ends_with("CastExpr") && ["NoOp", "ArrayToPointerDecay"].contains(&e["castKind"].as_str().unwrap_or("")) => formed(first, last, out),
        _ => {}
    }
}
/// A list in a list, which CBMC's C++ doesn't take as something whose address can be checked. `Walk` refuses it.
fn row(f: &Formed) -> bool {
    kind(f.of) == "ArraySubscriptExpr" && ty(f.of).ends_with(']')
}
fn pointer<'a>(p: &'a Json, out: &mut Vec<Formed<'a>>) {
    let c = core(p);
    match kind(c) {
        "CXXThisExpr" => {}
        _ if bare(p)["castKind"] == "ArrayToPointerDecay" => kids(bare(p)).for_each(|k| formed(k, false, out)),
        "UnaryOperator" if c["opcode"] == "&" => kids(c).for_each(|k| formed(k, false, out)),
        _ => out.push(Formed { of: p, items: None }),
    }
}

/// The same for a whole function, from the outside to the inside. Without what has to be constant.
fn each_formed<'a>(n: &'a Json, around: Option<&Json>, cpp: bool, out: &mut Vec<Formed<'a>>) {
    if n["kind"] == "UnaryExprOrTypeTraitExpr" || constant_here(n, cpp) {
        return;
    }
    // The one past the end is fine in `&xs[4]`, and `addresses` has looked at that.
    let address = around.is_some_and(|p| p["opcode"] == "&");
    for f in addresses(n, around).into_iter().chain(into_array(n, !address)) {
        if !out.iter().any(|o| std::ptr::eq(o.of, f.of)) {
            out.push(f);
        }
    }
    let around = if n["kind"] == "ParenExpr" { around } else { Some(n) };
    kids(n).for_each(|k| each_formed(k, around, cpp, out));
}
/// A variable whose first value can't have a call in it.
fn fixed_start(n: &Json, cpp: bool) -> bool {
    n["kind"] == "VarDecl" && !cpp && n["storageClass"] == "static"
}

fn constant_here(n: &Json, cpp: bool) -> bool {
    fixed_start(n, cpp) || n["kind"] == "ConstantExpr"
}

/// What a division of floats divides by, and its type.
fn divides(n: &Json) -> Option<(&Json, &str)> {
    let by = kids(n).nth(1).filter(|_| ["/", "/="].contains(&n["opcode"].as_str().unwrap_or("")))?;
    let t = ty(by).trim_start_matches("const ");
    ["float", "double"].contains(&t).then_some((by, t))
}

/// `(*&table[i])(x)`, `(&xs[i])[0]` and `(&xs[i])->n` need the item itself, and CBMC doesn't always check that.
fn used_at_once(around: Option<&Json>) -> bool {
    around.is_some_and(|p| p["opcode"] == "*" && p["kind"] == "UnaryOperator" || p["kind"] == "ArraySubscriptExpr" || p["isArrow"] == true)
}

/// What a node itself makes an address of.
fn addresses<'a>(n: &'a Json, around: Option<&Json>) -> Vec<Formed<'a>> {
    let mut out = Vec::new();
    let e = kids(n).next();
    match (kind(n), e) {
        // `&*p` is only `p`.
        ("UnaryOperator", Some(e)) if n["opcode"] == "&" && !(kind(bare(e)) == "UnaryOperator" && bare(e)["opcode"] == "*") => formed(e, !used_at_once(around), &mut out),
        ("ImplicitCastExpr", Some(e)) if n["castKind"] == "ArrayToPointerDecay" && !around.is_some_and(|p| kind(p) == "ArraySubscriptExpr") => formed(e, false, &mut out),
        ("CXXMemberCallExpr", Some(f)) => formed(f, false, &mut out),
        // CBMC doesn't check `(*(table + i))(x)` either.
        ("CallExpr", Some(f)) if callee(n).is_none() => {
            let mut f = core(f);
            if let Some(p) = kids(f).next().filter(|p| f["opcode"] == "*" && to_function(ty(p))) {
                f = core(p);
            }
            formed(f, false, &mut out);
            out.retain(|f| f.items.is_none() && kind(f.of) != "ArraySubscriptExpr");
        }
        _ => {}
    }
    kids(n).filter(|k| binds(n, k)).for_each(|k| formed(k, false, &mut out));
    out
}

/// Whether nothing constant can be changed after this conversion. A new `const` below the first pointer needs one at each level above it.
fn keeps_const(from: &str, to: &str) -> bool {
    let levels = |t: &str| t.split('*').map(|l| l.split(' ').any(|w| w == "const")).collect::<Vec<_>>();
    let (from, to) = (levels(from), levels(to));
    let mut above = true;
    from.len() != to.len() || from.iter().zip(&to).rev().skip(1).all(|(f, t)| {
        let fine = f == t || *t && above;
        above &= *t;
        fine
    })
}

struct Walk<'a, 'l> {
    l: &'l Look<'a>,
    unit: usize,
    /// Inside the contract itself.
    contract: bool,
    /// The nodes around the current one.
    stack: Vec<&'a Json>,
    at: (String, u32),
    todo: Vec<(usize, &'a str)>,
    /// Where the functions and variables that were looked at start.
    done: BTreeSet<(usize, usize)>,
    /// Types that were looked at.
    good: BTreeSet<(usize, String)>,
    /// Numbers of parameters by scope and name.
    overloads: BTreeMap<String, BTreeSet<usize>>,
    /// Types whose addresses become `void *`, and types that a `void *` becomes, with the place.
    to_void: Vec<String>,
    from_void: Vec<(String, (String, u32))>,
    /// Types with a pointer to a part of a struct or of a row, with the place, and types with a pointer that moves or becomes bytes.
    parts: Vec<(String, (String, u32))>,
    steps: BTreeSet<String>,
    /// Variables that live longer than a call, and can change.
    lasting: BTreeSet<String>,
    notes: Notes,
    /// The file with the contract.
    proof: String,
}

type Checked = Result<(), String>;

fn no<T>(what: impl std::fmt::Display) -> Result<T, String> {
    Err(format!("this is not supported yet, because the prover would not read it reliably: {what}"))
}

impl<'a> Walk<'a, '_> {
    fn whole(&mut self, label: &str) -> Checked {
        let entry = format!("{}contract_{label}", self.l.key);
        let (&entry, _) = self.l.functions.get_key_value(entry.as_str()).ok_or("clang doesn't see this contract")?;
        for i in 0..self.l.units.len() {
            self.unit = i;
            for d in kids(&self.l.units[i].ast) {
                self.eager(d, "")?;
            }
        }
        self.todo.push((0, entry));
        while let Some((unit, n)) = self.todo.pop() {
            self.reached(unit, n)?;
        }
        self.punning()
    }

    /// What counts even if no contract reaches it. In C, that is only what has no name.
    fn eager(&mut self, d: &'a Json, scope: &str) -> Checked {
        let lazy: &[&str] = if self.l.cpp { &["FunctionDecl"] } else { &["FunctionDecl", "VarDecl", "TypedefDecl", "RecordDecl", "EnumDecl"] };
        if ["NamespaceDecl", "LinkageSpecDecl"].contains(&kind(d)) {
            return kids(d).try_for_each(|k| self.eager(k, &format!("{scope}::{}", name(d))));
        }
        if !self.locate(d) {
            return Ok(());
        }
        if lazy.contains(&kind(d)) {
            return if self.l.cpp { self.overload(d, scope) } else { Ok(()) };
        }
        self.node(d, scope)
    }

    fn reached(&mut self, unit: usize, n: &'a str) -> Checked {
        let l = self.l;
        let (vars, bodies) = (l.globals.get(n), l.body(unit, n));
        for &(i, d) in &bodies {
            if self.done.insert((i, start(d))) {
                self.unit = i;
                self.contract = n.starts_with(l.key);
                self.locate(d);
                self.function(d)?;
                self.node(d, "")?;
            }
        }
        if let Some(vars) = vars {
            let here = vars.iter().any(|v| v.0 == unit && v.1["storageClass"] != "extern");
            let mine = |v: &&(usize, &Json)| if here { v.0 == unit } else { v.0 == unit || v.1["storageClass"] != "static" };
            if !vars.iter().filter(mine).any(|v| v.1["storageClass"] != "extern" || v.1["init"].is_string()) {
                return Err(format!("nobody says what `{n}` contains. If it is yours, name its file in a `holdsup:` comment in the proof file"));
            }
            for &(i, d) in vars.iter().filter(mine) {
                if self.done.insert((i, start(d))) {
                    self.unit = i;
                    self.contract = false;
                    self.locate(d);
                    self.node(d, "")?;
                }
            }
        }
        Ok(())
    }

    /// Whether a line counts for this contract. That is all but the functions that it never gets to.
    fn reaches(&self, r: &Refused) -> bool {
        let l = self.l;
        let lines: Vec<&Line> = l.lines[self.unit].iter().filter(|x| x.line == r.line && x.file == r.file).collect();
        let on = |(a, b): (usize, usize)| lines.iter().any(|x| x.start < b && a < x.start + x.text.len());
        let mut around = l.functions.values().flatten().filter(|(i, d)| *i == self.unit && has_body(d) && on(span(d))).peekable();
        around.peek().is_none() || around.any(|(i, d)| self.done.contains(&(*i, start(d))) || l.cpp && kind(d) != "FunctionDecl")
    }

    /// Whether some code of the user's means what it does only because of the proof file, which is not there in the real program.
    fn borrowed(&mut self, d: &Json) -> Checked {
        let (l, n) = (self.l, name(d));
        if self.at.0 == self.proof {
            return Ok(());
        }
        let all = if d["kind"] == "VarDecl" { &l.globals } else { &l.functions };
        let all = all.get(n).map_or(&[][..], |v| v);
        let Some(one) = all.iter().find(|o| o.0 == self.unit && o.1["id"] == d["id"]) else { return Ok(()) };
        let same = || all.iter().filter(|o| o.1["mangledName"] == one.1["mangledName"]);
        let whole = |o: &Json| has_body(o) || o["kind"] == "VarDecl" && o["storageClass"] != "extern";
        if !same().any(|o| l.file(*o) == Some(&self.proof) && (o.0 == self.unit || whole(o.1))) {
            return Ok(());
        }
        let mut others = same().filter(|o| o.0 == self.unit && l.file(**o).is_some_and(|f| f != self.proof)).peekable();
        let file = self.proof.rsplit('/').next().unwrap_or("").to_owned();
        if others.peek().is_none() {
            return Err(format!("this code uses `{n}`, which only `{file}` declares, so it is something else, or nothing, where this file is compiled without that. Declare it here, or in a header"));
        }
        if d["kind"] == "VarDecl" && others.any(|o| whole(o.1)) {
            return Err(format!("`{n}` gets another first value in `{file}` than the one that it has in the real program. Set it inside the contract, or in a function there"));
        }
        if same().any(|o| l.file(*o) == Some(&self.proof) && whole(o.1)) {
            self.note(&format!("`{n}` does what `{file}` says. The real one was not looked at"));
        }
        Ok(())
    }

    /// Remembers where a node is. False if that is not in the user's own code.
    fn locate(&mut self, n: &Json) -> bool {
        match at(&self.l.lines[self.unit], start(n)) {
            Some(l) => {
                self.at = (l.file.clone(), l.line);
                true
            }
            None => false,
        }
    }

    fn source(&self, n: &Json) -> &'a str {
        let (a, b) = span(n);
        self.l.units[self.unit].text.get(a..b).unwrap_or("")
    }

    /// The node around the current one that is not only brackets.
    fn parent(&self) -> &'a Json {
        self.stack.iter().rev().skip(1).find(|p| !["ParenExpr", "ConstantExpr"].contains(&kind(p))).copied().unwrap_or(&Json::Null)
    }

    /// Whether this is only text for the message of an `assert`, where a wrong one does no harm.
    fn shown(&self) -> bool {
        let mut around = self.stack.iter().rev().skip(1).filter(|p| !kind(p).ends_with("CastExpr") && kind(p) != "ParenExpr" && p["opcode"] != "__extension__");
        around.next().is_some_and(|p| callee(p) == Some("__assert_fail"))
    }

    fn function(&mut self, d: &'a Json) -> Checked {
        let (n, t) = (name(d), ty(d));
        let mine = at(&self.l.lines[self.unit], start(d)).is_some();
        if mine && !self.contract && (self.l.builtin.contains(n) || n == "assert" || n.starts_with("nondet") || (n.starts_with('_') && (d["mangledName"].is_null() || d["mangledName"] == n))) {
            return Err(format!("a function of your own called `{n}` is not supported, because compilers or the prover may use theirs instead. Give it another name"));
        }
        if !self.l.cpp && d["inline"] == true && d["storageClass"] != "static" {
            return Err(format!("`{n}` is `inline` without `static`, so another file may define what really runs"));
        }
        if d["variadic"] == true || t.contains("...") {
            return no("a function with `...`");
        }
        if t.ends_with("()") && !self.l.cpp && kids(d).any(|k| k["kind"] == "ParmVarDecl") {
            return no("a function whose parameters have their types after the `)`");
        }
        self.l.functions[n].iter().flat_map(|f| kids(f.1)).filter(|p| p["kind"] == "ParmVarDecl").try_for_each(|p| self.default_value(p))?;
        let e = self.l.effects.of(n);
        let has = |a: &str| self.l.functions[n].iter().any(|f| kids(f.1).any(|k| k["kind"] == a));
        if (has("PureAttr") || has("ConstAttr")) && (e.writes_anything() || e.allocates) || has("ConstAttr") && e.reads_anything() {
            return Err(format!("`{n}` is marked as `pure` or `const` but uses memory in a way that this doesn't allow"));
        }
        Ok(())
    }

    /// Not every clang shows at a call what a default value does.
    fn default_value(&self, p: &'a Json) -> Checked {
        let e = self.l.effects.in_code(p);
        if e.reads_anything() || e.writes_anything() { no("a default value for a parameter that uses a variable") } else { Ok(()) }
    }

    /// CBMC picks the wrong one of two functions with the same number of parameters.
    fn overload(&mut self, n: &'a Json, scope: &str) -> Checked {
        if n["previousDecl"].is_string() || n["isImplicit"] == true {
            return Ok(());
        }
        let params = kids(n).filter(|k| k["kind"] == "ParmVarDecl").count();
        let defaults = kids(n).any(|k| k["kind"] == "ParmVarDecl" && k["init"].is_string());
        let all = self.overloads.entry(format!("{}{scope}::{}", self.unit, name(n))).or_default();
        if all.contains(&params) || (defaults && !all.is_empty()) || all.contains(&usize::MAX) {
            return no(format!("overloads of `{}` with the same number of parameters", name(n)));
        }
        all.insert(params);
        if defaults {
            all.insert(usize::MAX);
        }
        Ok(())
    }

    fn node(&mut self, n: &'a Json, scope: &str) -> Checked {
        let k = kind(n);
        if k.ends_with("Attr") {
            return if ATTRS.contains(&k) { Ok(()) } else { no(format!("the attribute `{}`", k.trim_end_matches("Attr").to_lowercase())) };
        }
        // An assertion for the compiler does nothing while the code runs.
        if k.is_empty() || k == "StaticAssertDecl" || k.ends_with("Type") || k.ends_with("Comment") || (n["isImplicit"] == true && k != "FieldDecl") {
            return Ok(());
        }
        self.locate(n);
        if !(KNOWN.contains(&k) || if self.l.cpp { KNOWN_CPP } else { KNOWN_C }.contains(&k)) {
            return no(plain_name(k));
        }
        let function = matches!(k, "DeclRefExpr" | "MemberExpr" | "ImplicitCastExpr") && (ty(n).starts_with('<') || ty(n).contains('(') && callee_position(&self.stack, n));
        // The numbers behind DBL_MAX and the like. `expression` looks at those.
        let limit = k == "FloatingLiteral" && ty(n) == "long double";
        if !function && !limit && !n["type"].is_null() {
            self.a_type(ty(n), k == "FieldDecl")?;
        }
        self.stack.push(n);
        let r = self.checked(n, k, scope);
        self.stack.pop();
        r
    }

    fn checked(&mut self, n: &'a Json, k: &str, scope: &str) -> Checked {
        if k.ends_with("Decl") || k == "CXXCtorInitializer" {
            self.declaration(n, k)?;
        } else if k.ends_with("Stmt") {
            self.statement(n, k)?;
        } else {
            self.expression(n, k)?;
            let constant = self.stack.iter().any(|p| fixed_start(p, self.l.cpp)) || !self.stack.iter().any(|p| p["kind"] == "CompoundStmt");
            if (self.contract || constant) && !addresses(n, Some(self.parent())).is_empty() && !self.stack.iter().any(|p| p["kind"] == "UnaryExprOrTypeTraitExpr") {
                return no(format!("an address like this one {}", if self.contract { "in a contract, other than of a whole variable or of an item with a number. Make it in a function of its own" } else { "outside of functions" }));
            }
            if self.contract && into_array(n, false).is_some() && !self.stack.iter().any(|p| p["kind"] == "UnaryExprOrTypeTraitExpr") {
                return no("an index that is not a number, or is too large, for an array that a pointer or a reference leads to, in a contract. Do that in a function of its own");
            }
            if self.l.cpp && addresses(n, Some(self.parent())).iter().any(row) {
                return no("the address of an item of a list of lists that came through a pointer, such as `&grid[i][j]`, in C++");
            }
            if let Some(why) = self.l.effects.unordered(n) {
                return Err(why);
            }
        }
        if ["CXXMethodDecl", "CXXConstructorDecl"].contains(&k) {
            self.overload(n, scope)?;
        }
        let inner = if ["NamespaceDecl", "CXXRecordDecl"].contains(&k) { format!("{scope}::{}", name(n)) } else { scope.to_owned() };
        let marker = callee(n).filter(|c| k == "CallExpr" && c.starts_with(self.l.key));
        // A rule's name is only printed. It may have any letters.
        let skip = if marker.is_some_and(|m| m.ends_with("_rule")) { 2 } else { 0 };
        kids(n).skip(skip).try_for_each(|x| self.node(x, &inner))
    }

    fn declaration(&mut self, n: &'a Json, k: &str) -> Checked {
        let t = ty(n);
        if k.ends_with("VarDecl") || k == "FieldDecl" || k == "FunctionDecl" {
            if t.contains("(&)[") {
                return no("a reference to an array");
            }
            if t.contains("&&") {
                return no("a reference with `&&`");
            }
        }
        match k {
            "VarDecl" => {
                let inside = self.stack.iter().rev().nth(1).is_some_and(|p| p["kind"] == "DeclStmt");
                let own = t.starts_with("const") && self.contract;
                if self.l.cpp && inside && n["storageClass"] == "static" && !own && n["constexpr"] != true {
                    return no("a `static` variable inside a function");
                }
                if t.ends_with('&') && kids(n).any(|k| { let mut made = false; each(k, &mut |x| made |= kind(x) == "MaterializeTemporaryExpr"); made }) {
                    return no("a reference to a value that is in no variable, such as `const int &r = x + 1`. Leave the `&` out");
                }
                if n["tls"].is_string() {
                    return no("a `thread_local` variable");
                }
                if self.l.cpp && t.ends_with(']') && kids(n).any(|k| k["kind"] == "StringLiteral") {
                    return no("an array that starts with the text of a string. Copy the text with `memcpy`");
                }
                if inside && n["storageClass"] == "extern" {
                    self.named(n);
                }
                if self.l.cpp && (!inside || n["storageClass"] == "static") && kids(n).any(|k| { let e = self.l.effects.in_code(k); e.reads_anything() || e.writes_anything() }) {
                    return no("a variable outside of functions whose first value depends on other variables, because it matters which of them is ready first");
                }
                let size = text::tokens(self.source(n)).into_iter().map(|t| t.1).take_while(|t| *t != "=" && *t != "{").skip_while(|t| *t != "[").collect::<Vec<_>>();
                if size.contains(&"/") && size.iter().any(|t| t.contains('.') || t.contains("cast") || ["int", "long", "size_t"].contains(t)) {
                    return no("a list whose length comes from a division with a point or a conversion in it. Write the number");
                }
                let fixed = if t.contains('*') { t.split('[').next().is_some_and(|t| t.trim_end().ends_with("const")) } else { t.starts_with("const ") };
                let local = self.stack.iter().any(|p| p["kind"] == "CompoundStmt");
                if (!local || n["storageClass"] == "static") && !fixed && n["constexpr"] != true && !name(n).starts_with(self.l.key) {
                    self.lasting.insert(name(n).to_owned());
                }
            }
            "ParmVarDecl" => {
                self.default_value(n)?;
                let size: Vec<&str> = text::tokens(self.source(n)).into_iter().map(|t| t.1).skip_while(|t| *t != "[").skip(1).take_while(|t| *t != "]").collect();
                if size.contains(&"static") {
                    return no("`static` in the size of a parameter, because the prover ignores it. Leave it out");
                }
                let fixed = |t: &str| {
                    let mut constant = false;
                    each(&self.l.units[self.unit].ast, &mut |d| constant |= d["kind"] == "EnumConstantDecl" && name(d) == t);
                    constant
                };
                if size.len() > 1 && size.iter().any(|t| t.starts_with(|c: char| c.is_alphabetic() || c == '_') && !fixed(t)) {
                    return no("a calculation in the size of a parameter, because the prover leaves it out. Write only `[]`");
                }
            }
            "FieldDecl" => {
                if n["isBitfield"] == true {
                    return no("a bit-field");
                }
                if n["hasInClassInitializer"] == true {
                    return no("a member with a default value");
                }
            }
            "RecordDecl" | "CXXRecordDecl" => {
                let d = &n["definitionData"];
                if self.l.cpp && n["tagUsed"] == "union" {
                    return no("a `union` in C++");
                }
                if n["tagUsed"] == "union" && !self.whole_numbers(n) {
                    return no("a `union` with something else than whole numbers in it");
                }
                if n["completeDefinition"] == true && !self.l.cpp && !kids(n).any(|k| k["kind"] == "FieldDecl") {
                    return no("a struct without members");
                }
                if n["bases"].is_array() {
                    return no("a class with a base class");
                }
                if d.is_object() && ["copyCtor", "copyAssign", "dtor"].iter().any(|k| d[*k]["trivial"] != true) {
                    return no("a class with its own copy or destructor");
                }
                if d["isPolymorphic"] == true {
                    return no("a virtual function");
                }
            }
            "EnumDecl" => {
                if !self.l.cpp && n["fixedUnderlyingType"].is_object() {
                    return no("an enum with a type of its own");
                }
                if let Some(big) = kids(n).find(|c| c["kind"] == "EnumConstantDecl" && !self.l.cpp && ty(c) != "int") {
                    return no(format!("`{}`, a constant of an enum that doesn't fit an `int`", name(big)));
                }
                let mut large = false;
                each(n, &mut |v| large |= kind(v) == "ConstantExpr" && v["value"].as_str().is_some_and(|v| v.parse::<i32>().is_err()));
                if self.l.cpp && large {
                    return no("a constant of an enum that doesn't fit an `int`");
                }
            }
            "CXXConstructorDecl" if ["copy", "move"].iter().any(|k| n[*k] == true) || n["explicitlyDefaulted"].is_string() => return no("a constructor that copies"),
            _ => {}
        }
        Ok(())
    }

    fn statement(&mut self, n: &'a Json, k: &str) -> Checked {
        match k {
            "IfStmt" | "SwitchStmt" if n["hasInit"] == true || n["hasVar"] == true => return no("a declaration inside a condition"),
            "WhileStmt" if n["hasVar"] == true => return no("a declaration inside a condition"),
            "SwitchStmt" => {
                let mut cases = 0;
                each(n, &mut |x| cases += u32::from(["CaseStmt", "DefaultStmt"].contains(&kind(x))));
                if cases == 0 {
                    return no("a `switch` without a `case`");
                }
                let of = kids(n).next().map_or("", |c| ty(core(c)));
                let largest = match self.l.enum_type(of).and_then(|d| self.l.own_type(d)).as_deref() {
                    Some("unsigned char") if self.l.cpp => 127,
                    Some("unsigned short") if self.l.cpp => 32767,
                    _ => i64::MAX,
                };
                if self.l.enum_type(of).into_iter().flat_map(kids).filter_map(constant).filter_map(|v| v.parse::<i64>().ok()).any(|v| v > largest) {
                    return no(format!("a `switch` over an enum with a value above {largest}. Convert it first, as in `switch (static_cast<int>(kind))`"));
                }
            }
            "ReturnStmt" | "GotoStmt" if self.contract => {
                let line = self.at.1;
                self.notes.0.push(format!("nothing after line {line} matters for the inputs for which the contract stops there"));
            }
            _ => {}
        }
        if k == "IfStmt" { self.assertion(n) } else { Ok(()) }
    }

    /// With NDEBUG, the condition of an `assert` is not worked out.
    /// In C++, `? :` can be a variable. If there is a call in one of its sides, also one from `checks`, CBMC changes a copy. If it needs the address, it makes the calls of both sides.
    fn choice_is_read(&self, n: &Json) -> bool {
        let around = ["ParenExpr", "ConstantExpr", "ExprWithCleanups", "ConditionalOperator"];
        let p = self.stack.iter().rev().skip(1).find(|p| !(around.contains(&kind(p)) || kind(p) == "MemberExpr" && p["isArrow"] != true)).copied().unwrap_or(&Json::Null);
        if n["valueCategory"] == "prvalue" || kind(p).ends_with("Stmt") && kind(p) != "ReturnStmt" || ["LValueToRValue", "ToVoid"].contains(&p["castKind"].as_str().unwrap_or("")) {
            return true;
        }
        // Nobody can change it through this.
        let fixed = [n, p].iter().any(|e| ty(e).starts_with("const ") && !ty(e).contains('*'));
        let mut plain = true;
        kids(n).skip(1).for_each(|side| {
            each(side, &mut |x| {
                plain &= match kind(x) {
                    "DeclRefExpr" | "ParenExpr" | "ImplicitCastExpr" | "CXXThisExpr" | "ConditionalOperator" | "IntegerLiteral" => true,
                    "MemberExpr" => fixed || x["isArrow"] != true,
                    "ArraySubscriptExpr" => fixed,
                    "UnaryOperator" => fixed && !["++", "--"].contains(&x["opcode"].as_str().unwrap_or("")),
                    // `checks` puts a call into divisions.
                    "BinaryOperator" => !["=", "/"].contains(&x["opcode"].as_str().unwrap_or("=")),
                    _ => false,
                }
            });
        });
        plain
    }

    fn assertion(&mut self, n: &'a Json) -> Checked {
        let fails = |x: &Json| callee(core(x)) == Some("__assert_fail");
        let condition = kids(n).next();
        if kids(n).skip(1).any(fails) && condition.is_some_and(|c| self.l.effects.in_code(c).writes_anything()) {
            return Err("an `assert` that also changes something. Compilers leave it out with NDEBUG, so do that before the `assert`".into());
        }
        Ok(())
    }

    fn named(&mut self, d: &'a Json) {
        self.todo.extend(d["name"].as_str().map(|n| (self.unit, n)));
    }

    fn expression(&mut self, n: &'a Json, k: &str) -> Checked {
        let t = ty(n);
        let op = n["opcode"].as_str().unwrap_or("");
        let before = !self.stack.iter().any(|p| ["CompoundStmt", "CXXCtorInitializer"].contains(&kind(p))) || self.stack.iter().any(|p| constant_here(p, self.l.cpp));
        if before && (compared(n).is_some() || !tested(n, self.l.cpp).is_empty()) {
            return no("a comparison of pointers that is worked out before the program starts, or in a default argument");
        }
        match k {
            "BinaryOperator" | "CompoundAssignOperator" => {
                if !BINARY.contains(&if k == "CompoundAssignOperator" { op.trim_end_matches('=') } else { op }) {
                    return no(format!("the operator `{op}`"));
                }
                if op == "=" {
                    self.whole_at_once(n)?;
                }
                if divides(n).is_some() {
                    if self.stack.iter().any(|p| p["kind"] == "ConstantExpr") {
                        return no("a division of numbers like 0.5 where the compiler needs a constant");
                    }
                    self.notes.1 |= self.contract || !self.stack.iter().any(|p| p["kind"] == "CompoundStmt") || self.stack.iter().any(|p| constant_here(p, self.l.cpp));
                }
                if t == "void *" || t == "const void *" {
                    if op == "+" || op == "-" || k == "CompoundAssignOperator" {
                        return no("arithmetic with a `void *`");
                    }
                }
                if k == "CompoundAssignOperator" && self.l.is_enum(kids(n).next().map_or("", ty)) {
                    return no(ENUM);
                }
                if op != "=" && op != "," {
                    self.steps(t);
                }
                self.a_type(n["computeLHSType"]["qualType"].as_str().unwrap_or("int"), false)?;
                if let Some((p, q)) = compared(n) {
                    if [p, q].iter().any(|x| kind(core(x)) == "StringLiteral") {
                        return Err("this asks where a text is, not what it says, and compilers may put it anywhere. Use `strcmp`".into());
                    }
                    if [p, q].iter().any(|x| pointee(&self.l.whole_type(ty(x))).is_none_or(|t| byte(&t.0))) {
                        self.note("no pointer to a text such as \"abc\" is compared with one to another such text");
                    }
                }
            }
            "UnaryOperator" => {
                if !UNARY.contains(&op) {
                    return no(format!("the operator `{op}`"));
                }
                if op == "&" {
                    self.whole_union(n)?;
                    let x = kids(n).next().map_or(&Json::Null, bare);
                    if self.part(x) {
                        if ty(x).ends_with(']') {
                            return no("the address of an array inside a struct or another array");
                        }
                        self.parts.extend(self.target(t).map(|t| (t, self.at.clone())));
                    }
                }
                if ["++", "--"].contains(&op) {
                    self.steps(t);
                }
                if ["++", "--"].contains(&op) && self.l.is_enum(kids(n).next().map_or("", ty)) {
                    let p = self.parent();
                    if n["isPostfix"] != true && !kind(p).ends_with("Stmt") || kind(p) == "ReturnStmt" {
                        return no(ENUM);
                    }
                }
            }
            "ConditionalOperator" => {
                let sides: Vec<&Json> = kids(n).skip(1).collect();
                let wrong = sides.iter().any(|s| converted_small(s)) || sides.last().is_some_and(|s| converts(s));
                if !self.l.cpp && wrong && self.contract && self.stack.iter().any(|p| kind(p) == "VarDecl") {
                    return no("`? :` with a `char` or another small type on both sides in a CALL. Convert one of them with `(int)`");
                }
                if self.l.cpp && wrong && (self.contract || !NUMBERS.contains(&t.trim_start_matches("const "))) {
                    return no("`? :` whose last side gets another type, or with a `bool` or another small type on one side, in a contract or with something else than numbers. Convert one of them, for example with `0.0` or `0L` instead of `0`");
                }
                if self.l.cpp && !self.choice_is_read(n) {
                    return no("`? :` that chooses the variable to change or to refer to, with more than names on its sides. Use `if`");
                }
                self.assertion(n)?;
            }
            "IntegerLiteral" | "FloatingLiteral" | "CharacterLiteral" => {
                let s = self.source(n);
                let double = t == "long double" && matches!(kind(self.parent()), "CStyleCastExpr" | "ImplicitCastExpr") && ty(self.parent()) == "double" && text::limit_of_double(s);
                if !(double || text::plain_literal(s, k)) {
                    return no(format!("the way in which `{s}` is written"));
                }
            }
            "StringLiteral" => {
                if self.stack.iter().rev().any(|p| p["kind"] == "PredefinedExpr") {
                    return Ok(());
                }
                let s = self.source(n);
                if !text::plain_literal(s, k) {
                    return no(format!("the way in which the text {} is written", s.chars().take(40).collect::<String>()));
                }
            }
            "PredefinedExpr" | "SourceLocExpr" if !self.shown() => return no("the name of the function"),
            "ImplicitCastExpr" | "CStyleCastExpr" | "CXXStaticCastExpr" | "CXXFunctionalCastExpr" => self.cast(n)?,
            "UnaryExprOrTypeTraitExpr" => self.size(n)?,
            "CompoundLiteralExpr" if self.parent()["castKind"] != "LValueToRValue" => return no("a compound literal, such as `(int[]){1, 2}`, other than to copy it"),
            "StmtExpr" if self.contract && t != "void" => return no("a block inside an expression, in a contract"),
            "ArraySubscriptExpr" if kids(n).nth(1).is_some_and(|i| ty(i).contains(['*', '['])) => return no("an index before the array, such as `1[xs]`"),
            "ArraySubscriptExpr" => {
                if let Some(base) = kids(n).next().filter(|b| b["castKind"] != "ArrayToPointerDecay") {
                    self.steps(ty(base));
                }
            }
            "CXXThisExpr" if self.parent()["kind"] != "MemberExpr" => self.parts.extend(self.target(t).map(|t| (t, self.at.clone()))),
            "MemberExpr" | "CXXThisExpr" | "InitListExpr" => {}
            "CallExpr" | "CXXMemberCallExpr" | "CXXOperatorCallExpr" => {
                if callee(n) == Some("operator=") {
                    self.whole_at_once(n)?;
                }
                self.call(n)?
            }
            "CXXConstructExpr" | "CXXTemporaryObjectExpr" => {}
            "DeclRefExpr" => self.reference(n)?,
            _ => {}
        }
        Ok(())
    }

    /// CBMC stores a struct from `{...}` one member after the other, so the later ones see the earlier ones changed.
    fn whole_at_once(&self, n: &'a Json) -> Checked {
        let all: Vec<&'a Json> = kids(n).collect();
        let [.., to, value] = all[..] else { return Ok(()) };
        let mut braces = false;
        each(value, &mut |x| braces |= ["InitListExpr", "CXXTemporaryObjectExpr"].contains(&kind(x)));
        if braces && self.l.effects.overlap(to, value) {
            return no("a struct that gets new values in `{}` that may come from itself. Put them in a variable first");
        }
        Ok(())
    }

    fn reference(&mut self, n: &'a Json) -> Checked {
        let r = &n["referencedDecl"];
        let name = r["name"].as_str().unwrap_or("?");
        match kind(r) {
            "FunctionDecl" | "CXXMethodDecl" => {
                if name.starts_with(self.l.key) {
                    return Ok(()); // `call` looks at these
                }
                self.named(r);
                self.borrowed(r)?;
                if !self.l.body(self.unit, name).is_empty() || kind(r) == "CXXMethodDecl" {
                    return Ok(());
                }
                if name.starts_with("__builtin_") {
                    // gcc works `__builtin_isinf(-INFINITY)` out as -1, but gives 1 for the same number in a variable. In C++ it is always clang.
                    return if BUILTINS.contains(&name) && (self.l.cpp || name != "__builtin_isinf") { Ok(()) } else { Err(format!("`{name}` is not supported, because the prover has no exact model of it")) };
                }
                let decls = self.l.functions.get(name).map_or(&[][..], |v| v);
                let mine = decls.iter().any(|(i, d)| at(&self.l.lines[*i], start(d)).is_some());
                if name.starts_with("str") {
                    self.steps.insert("char".to_owned());
                }
                // C++ has two of these under one name.
                if LIBRARY.contains(&name) || MODELS.contains(&name) && !(self.l.cpp && ["strchr", "strrchr"].contains(&name)) {
                    return if mine { Err(format!("`{name}` is declared here instead of in the C library's own header. Include that")) } else { Ok(()) };
                }
                Err(if mine { crate::decide::no_code(name) } else { format!("`{name}` from the {} library is not supported, because the prover has no exact model of it", if self.l.cpp { "C or C++" } else { "C" }) })
            }
            "VarDecl" => {
                self.named(r);
                self.borrowed(r)
            }
            "ParmVarDecl" => Ok(()),
            "EnumConstantDecl" => {
                if !self.l.cpp && (ty(r) != "int" || r["id"].as_str().is_some_and(|id| self.l.large.contains(&(self.unit, id)))) {
                    return no("a constant of an enum that doesn't fit an `int`");
                }
                Ok(())
            }
            other => no(plain_name(other)),
        }
    }

    fn call(&mut self, n: &'a Json) -> Checked {
        let args: Vec<&Json> = kids(n).skip(1).collect();
        let f = kids(n).next().unwrap_or(&Json::Null);
        if ty(core(f)).ends_with("()") && !args.is_empty() && !self.l.cpp && !callee(n).is_some_and(|f| f.starts_with("__builtin_")) {
            return Err("this function was declared with `()`, so nobody checks what it gets. Write the types of its parameters".into());
        }
        if kind(core(f)) == "ConditionalOperator" {
            return no("a call of what `? :` chooses. Use `if`, or put the function in a variable");
        }
        match callee(n).unwrap_or("") {
            "operator==" | "operator!=" if self.l.any_std && kind(n) == "CXXOperatorCallExpr" && args.len() == 2 => {
                let of = |e: &Json| ty(core(e)).replace("const ", "").trim_end_matches(['&', ' ']).to_owned();
                if of(args[0]) != of(args[1]) {
                    return Err("since C++20, this comparison can also use the operator of the other side. Say which standard you use in a comment in the proof file, such as `// holdsup: -std=gnu++17`".into());
                }
            }
            name if name.starts_with(self.l.key) => {
                if !self.contract {
                    return Err(MISPLACED.into());
                }
                let inside = self.stack.iter().any(|p| matches!(kind(p), "IfStmt" | "ForStmt" | "WhileStmt" | "DoStmt" | "SwitchStmt" | "LabelStmt"));
                let line = self.at.1;
                let what = name.trim_start_matches(self.l.key);
                if what == "rule" {
                    let text = args.first().map_or("", |a| core(a)["value"].as_str().unwrap_or(""));
                    if text.contains("|=|") {
                        return Err("the name of a rule can't contain `|=|`".into());
                    }
                }
                if inside && what != "input" {
                    self.notes.0.push(format!("what line {line} says counts only when the contract gets there"));
                }
            }
            f @ ("memcpy" | "memmove" | "memset" | "memcmp") => {
                let pointees: Vec<String> = args.iter().take(2).filter_map(|a| pointee(ty(core(a))).map(|p| p.0).or_else(|| ty(core(a)).rsplit_once('[').map(|p| p.0.trim_start_matches("const ").trim().to_owned()))).collect();
                if pointees.iter().any(|p| self.l.odd_enum(p)) {
                    return no(format!("`{f}` with an enum that has a type of its own"));
                }
                if f != "memcmp" && pointees.first().is_some_and(|p| self.fixed_part(p, 0)) {
                    return Err(format!("`{f}` over something with a `const` member, and the prover doesn't notice when a constant is changed"));
                }
                let zero = callee(n) == Some("memset") && args.get(1).is_some_and(|v| core(v)["value"] == "0");
                let same = f != "memcmp" && pointees.len() == 2 && pointees[0] == pointees[1];
                if !zero && !same && pointees.iter().any(|p| self.fragile(p)) {
                    return Err(format!("`{f}` with single bytes of a `bool`, a pointer, an enum, a `float` or `double`, or a struct with gaps is not supported, because not every byte there means something"));
                }
            }
            // `checks` puts the one that looks at the size there.
            f @ ("malloc" | "calloc" | "realloc") if self.contract || self.source(core(kids(n).next().unwrap_or(&Json::Null))) != f => {
                return no(if self.contract { format!("`{f}` in a contract. Call it in a function of its own") } else { format!("`{f}` with anything else than its name, such as `std::{f}`. Write `{f}`") });
            }
            "__builtin_add_overflow" | "__builtin_sub_overflow" | "__builtin_mul_overflow" => {
                let to = args.get(2).and_then(|a| pointee(ty(a))).unwrap_or_default().0;
                if args.iter().take(2).any(|a| ty(bare(a)) != to) || !["int", "unsigned int", "long", "unsigned long", "long long", "unsigned long long"].contains(&to.as_str()) {
                    return no("a check for overflow with numbers of different types. Convert them first");
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn size(&mut self, n: &'a Json) -> Checked {
        if n["name"] != "sizeof" {
            return no(format!("`{}`", name(n)));
        }
        let (t, e) = match n["argType"]["qualType"].as_str() {
            Some(t) => (n["argType"]["desugaredQualType"].as_str().unwrap_or(t), None),
            None => kids(n).next().map(|e| (ty(e), Some(bare(e)))).unwrap_or(("?", None)),
        };
        self.a_type(t, false)?;
        // These have another type in CBMC than in compilers. `assert` has a `sizeof` that nobody uses.
        let mut other = false;
        if let Some(e) = e.filter(|_| self.parent()["castKind"] != "ToVoid") {
            each(e, &mut |x| {
                other |= ["ConditionalOperator", "BinaryConditionalOperator", "CharacterLiteral", "CXXBoolLiteralExpr", "StmtExpr"].contains(&kind(x))
                    || kind(x) == "UnaryOperator" && x["opcode"] == "!"
                    || kind(x) == "BinaryOperator" && ["<", ">", "<=", ">=", "==", "!=", "&&", "||"].contains(&x["opcode"].as_str().unwrap_or(""))
            });
        }
        if other {
            return no("the size of a condition, a character or `? :`. Write `sizeof` with a type or a variable");
        }
        if t.contains("(") || t == "void" || self.l.cpp && self.has_class(t) || self.l.odd_enum(t) {
            return no(format!("the size of `{t}`"));
        }
        Ok(())
    }

    fn has_class(&self, t: &str) -> bool {
        !t.contains('*') && text::tokens(t).iter().any(|w| self.l.types.get(w.1).is_some_and(|ds| ds.iter().any(|d| d.1["kind"] == "CXXRecordDecl")))
    }

    /// Whether single bytes can give a value of this type that it can't have, or belong to no value at all.
    fn fragile(&self, t: &str) -> bool {
        let mut sizes = BTreeSet::new();
        !self.sizes(t, 0, &mut sizes) || sizes.len() > 1
    }
    /// Whether a union has only whole numbers. A pointer or a `bool` can't have all values, and the bits of a NaN and the gaps of a struct can be anything.
    fn whole_numbers(&self, record: &Json) -> bool {
        kids(record).all(|k| match kind(k) {
            "FieldDecl" if !ty(k).contains(" at ") => !self.fragile(ty(k)),
            "RecordDecl" if k["tagUsed"] == "union" => self.whole_numbers(k),
            "RecordDecl" => {
                let mut sizes = BTreeSet::new();
                kids(k).filter(|f| f["kind"] == "FieldDecl").all(|f| self.sizes(ty(f), 0, &mut sizes)) && sizes.len() < 2
            }
            _ => true,
        })
    }
    /// Whether a struct has a member that is a constant or a reference.
    fn fixed_part(&self, t: &str, depth: u32) -> bool {
        let t = self.l.whole_type(t.split('[').next().unwrap_or(t));
        let n = t.rsplit([' ', ':']).next().unwrap_or("");
        let whole = |n: &str| self.l.types.get(n).into_iter().flatten().filter(|d| kids(d.1).any(|f| f["kind"] == "FieldDecl")).collect::<Vec<_>>();
        let mut all = whole(n);
        if all.is_empty() && self.l.types.contains_key(n) {
            all = whole(""); // One of those without a name
        }
        depth < 9 && !t.contains('*') && all.into_iter().any(|d| {
            kids(d.1).any(|f| f["kind"] == "FieldDecl" && (self.l.whole_type(ty(f)).starts_with("const ") || ty(f).trim_end().ends_with("const") || ty(f).contains('&') || self.fixed_part(ty(f), depth + 1)))
        })
    }
    /// The sizes of the whole numbers in a type. False if it has something else.
    fn sizes(&self, t: &str, depth: u32, out: &mut BTreeSet<u32>) -> bool {
        let t = self.l.whole_type(t.split('[').next().unwrap_or(t)).replace("const", "");
        out.insert(match t.trim() {
            "char" | "signed char" | "unsigned char" => 1,
            "short" | "unsigned short" => 2,
            "int" | "unsigned int" => 4,
            "long" | "unsigned long" | "long long" | "unsigned long long" => 8,
            t => {
                let n = t.rsplit([' ', ':']).next().unwrap_or("");
                let record = self.l.types.get(n).and_then(|ds| ds.iter().find(|d| kind(d.1).ends_with("RecordDecl") && kids(d.1).next().is_some()));
                return depth < 9 && !n.is_empty() && !t.contains(['*', '(']) && record.is_some_and(|d| kids(d.1).filter(|f| f["kind"] == "FieldDecl").all(|f| self.sizes(ty(f), depth + 1, out)));
            }
        });
        true
    }

    /// A union's members share memory, which compilers only expect if they see the union.
    fn whole_union(&mut self, n: &'a Json) -> Checked {
        let mut x = kids(n).next().map_or(&Json::Null, bare);
        while ["MemberExpr", "ArraySubscriptExpr"].contains(&kind(x)) {
            let base = kids(x).next().unwrap_or(&Json::Null);
            if ty(base).trim_start_matches("const ").starts_with("union ") && !self.reads_item(n) {
                return no("the address of a part of a `union`");
            }
            if x["isArrow"] == true {
                break;
            }
            x = if kind(base) == "ImplicitCastExpr" { kids(base).next().map_or(&Json::Null, bare) } else { bare(base) };
        }
        Ok(())
    }
    /// Whether something lies inside a struct or a row, so that a pointer can go on into what comes next to it.
    fn part(&self, x: &Json) -> bool {
        match kind(x) {
            "MemberExpr" => true,
            "ArraySubscriptExpr" => kids(x).next().is_some_and(|b| b["castKind"] == "ArrayToPointerDecay" && kids(b).next().is_some_and(|b| self.part(bare(b)))) || ty(x).ends_with(']'),
            // A row through a pointer to rows
            "UnaryOperator" => ty(x).ends_with(']'),
            "DeclRefExpr" => ty(&x["referencedDecl"]).contains('&'),
            _ => false,
        }
    }
    fn target(&self, t: &str) -> Option<String> {
        Some(pointee(&self.l.whole_type(t))?.0.replace("const", "").split_whitespace().collect::<Vec<_>>().join(" "))
    }
    fn steps(&mut self, t: &str) {
        self.steps.extend(self.target(t));
    }
    /// Neither CBMC nor a sanitizer sees when a pointer goes on from one part of a struct into the next one.
    fn stays(&mut self) -> Checked {
        for (t, place) in std::mem::take(&mut self.parts) {
            if self.steps.iter().any(|s| *s == t || same_size(s, &t)) {
                self.at = place;
                return no(format!("the address of a part of a struct or a row, of the type `{t}`, together with code that moves such a pointer or uses its single bytes. Use a variable of its own for that part"));
            }
        }
        Ok(())
    }
    /// `u.bytes[i]` also makes a pointer, but only to read or write the item.
    fn reads_item(&self, n: &Json) -> bool {
        n["castKind"] == "ArrayToPointerDecay" && self.parent()["kind"] == "ArraySubscriptExpr"
    }

    fn cast(&mut self, n: &'a Json) -> Checked {
        let cast = n["castKind"].as_str().unwrap_or("");
        if !CASTS.contains(&cast) {
            return no(match cast {
                "IntegralToPointer" | "PointerToIntegral" => "a pointer as a number".to_owned(),
                _ => format!("a conversion from `{}` to `{}`", kids(n).next().map_or("?", ty), ty(n)),
            });
        }
        let Some(e) = kids(n).last() else { return Ok(()) };
        let (from, to) = (ty(e), ty(n));
        if cast == "ArrayToPointerDecay" {
            self.whole_union(n)?;
            // Such a pointer is only of use to move it, see `stays`.
            if !self.reads_item(n) && self.part(bare(e)) {
                return no("a pointer to an array inside a struct or another array. Use its items directly, as in `s.items[i]`, or give the function the whole struct");
            }
        }
        let wide = to.trim_start_matches("const ").starts_with("unsigned") || self.l.cpp && to.trim_start_matches("const ") != "int";
        if cast == "IntegralCast" && self.l.is_enum(from) && wide && kind(n) == "ImplicitCastExpr" {
            self.enum_as_number()?;
        }
        if cast == "IntegralToFloating" && self.l.is_enum(from) {
            return no(ENUM);
        }
        if self.l.cpp && self.l.is_enum(to) && cast == "IntegralCast" {
            self.l.from_number(to)?;
        }
        if !["NoOp", "BitCast"].contains(&cast) {
            return Ok(());
        }
        let (from, to) = (self.l.whole_type(from), self.l.whole_type(to));
        let words = |t: &str| text::tokens(t).into_iter().map(|(_, w)| w.to_owned()).collect::<Vec<_>>();
        let consts = |t: &str| words(t).iter().filter(|w| *w == "const").count();
        let strip = |t: &str| words(t).into_iter().filter(|w| w != "const").collect::<Vec<_>>().join(" ").replace(" *", "*");
        if from.contains("(*") || to.contains("(*") {
            // Pointers to functions and to whole arrays
            let fresh = to.contains(") [") && matches!(callee(core(e)), Some("malloc" | "calloc"));
            // A table with functions can become one that nobody changes. Any other `const` could be in the middle of the type.
            let bare = |t: &str| t.replace(' ', "").replace("(*const*", "(**");
            let same = strip(&from) == strip(&to) && consts(&from) <= consts(&to) && (consts(&from) == consts(&to) || to.matches('*').count() == 1 || bare(&from) == bare(&to));
            return if same || fresh { Ok(()) } else { no(format!("a pointer of the type `{from}` as one of the type `{to}`")) };
        }
        let (Some((a, constant)), Some((b, still))) = (pointee(&from), pointee(&to)) else { return Ok(()) };
        let user = self.parent();
        let library = matches!(callee(user), Some("free" | "memcpy" | "memmove" | "memset" | "memcmp" | "realloc"));
        if ((constant && !still) || consts(&a) > consts(&b)) && callee(user) != Some("free") {
            return Err(if kind(core(e)) == "StringLiteral" {
                "a text like \"abc\" can't be changed, so point to it with `const char *`".to_owned()
            } else {
                "this drops a `const`, and the prover doesn't notice when a constant is changed".to_owned()
            });
        }
        // A reference is one more way to get there.
        let place = |t: &str| if n["valueCategory"] != "prvalue" { format!("{t} *") } else { t.to_owned() };
        if callee(user) != Some("free") && !keeps_const(&place(&from), &place(&to)) {
            return Err("this puts a `const` into the middle of a type, or takes one out, as in `(const int **)&p`. Then a pointer without `const` can get to a constant, and the prover doesn't notice when that is changed. `const int *const *` works in C++, and a pointer of the right type everywhere".into());
        }
        // What a `void *` becomes again has to be the same with each `const`.
        let strip = |t: &str| if t.contains('*') && [&from, &to].iter().any(|t| t.starts_with("void") || t.starts_with("const void")) { t.trim().replace(" *", "*") } else { strip(t) };
        let (a, b) = (strip(&a), strip(&b));
        if a != b && a != "void" && callee(user) != Some("free") {
            self.steps.insert(a.clone());
        }
        if a == b || same_size(&a, &b) || library && b == "void" {
            return Ok(());
        }
        if !still && a != "void" && byte(&b) && self.fixed_part(&a, 0) {
            return Err(format!("this makes single bytes of a `{a}`, which has a `const` member, and the prover doesn't notice when a constant is changed"));
        }
        if b == "void" {
            self.to_void.push(a);
            return Ok(());
        }
        if a == "void" {
            if !matches!(callee(core(e)), Some("malloc" | "calloc" | "realloc")) {
                self.from_void.push((b, self.at.clone()));
            }
            return Ok(());
        }
        if byte(&b) && !self.fragile(&a) {
            return Ok(());
        }
        no(format!("a pointer to `{a}` as one to `{b}`"))
    }

    /// C calls the values of most enums unsigned, and CBMC signed. Where all are positive, that only matters to arithmetic.
    fn enum_as_number(&self) -> Checked {
        let p = self.parent();
        let fine = match kind(p) {
            "BinaryOperator" => match p["opcode"].as_str().unwrap_or("") {
                "=" | "&&" | "||" | "," => true,
                "==" | "!=" | "<" | "<=" | ">" | ">=" => kids(p).all(|s| {
                    let c = core(s);
                    self.l.is_enum(ty(c)) || c["referencedDecl"]["kind"] == "EnumConstantDecl" || kind(c) == "IntegerLiteral"
                }),
                _ => false,
            },
            "UnaryOperator" => p["opcode"] == "!",
            // The condition itself, not one of the results.
            "ConditionalOperator" => self.stack.last().zip(kids(p).next()).is_some_and(|(n, c)| std::ptr::eq(*n, bare(c))),
            "CompoundAssignOperator" => false,
            _ => true,
        };
        if fine { Ok(()) } else { no(ENUM) }
    }

    /// A `void *` has to become again what it was.
    fn punning(&mut self) -> Checked {
        let from = std::mem::take(&mut self.from_void);
        if let Some((b, place)) = from.iter().skip(1).find(|f| f.0 != from[0].0 && !same_size(&f.0, &from[0].0)) {
            self.at = place.clone();
            return no(format!("a `void *` that becomes a pointer to `{b}`, while another one becomes a pointer to `{}`", from[0].0));
        }
        for (b, place) in from {
            let other = self.to_void.iter().find(|a| **a != b && !same_size(a, &b) && !(byte(&b) && !self.fragile(a)));
            if let Some(a) = other {
                self.at = place;
                return no(format!("a `void *` that becomes a pointer to `{b}`, while the address of a `{a}` also becomes a `void *`"));
            }
        }
        Ok(())
    }

    fn note(&mut self, what: &str) {
        if !self.notes.0.iter().any(|n| n == what) {
            self.notes.0.push(what.to_owned());
        }
    }

    /// Every word of a type has to be known.
    fn a_type(&mut self, t: &str, field: bool) -> Checked {
        // Types that only the proof file declares are fine only there.
        let known = (self.unit, format!("{t}{}", if self.at.0 == self.proof { "" } else { " in the code" }));
        if self.good.contains(&known) {
            return Ok(());
        }
        let tokens: Vec<&str> = text::tokens(t).into_iter().map(|w| w.1).collect();
        let mut i = 0;
        while i < tokens.len() {
            let (w, next) = (tokens[i], tokens.get(i + 1).copied().unwrap_or(""));
            i += 1;
            match w {
                "double" if i > 1 && tokens[i - 2] == "long" => return Err("`long double` is not supported, because the prover gives it another size than your processor".into()),
                "void" | "_Bool" | "bool" | "char" | "signed" | "unsigned" | "short" | "int" | "long" | "float" | "double" | "const" | "*" | "(" | ")" | "," | "::" | ":" => {}
                "&" if self.l.cpp => {}
                "__attribute__" => {
                    if tokens[i..].iter().take(5).copied().collect::<String>() != "((noreturn))" {
                        return no(format!("the type `{t}`"));
                    }
                    i += 5;
                }
                "[" => {
                    let size = next.parse::<u64>().unwrap_or(0);
                    if size == 0 && !(field && next == "]") {
                        return no(format!("the type `{t}`, an array whose length is zero or only known while it runs"));
                    }
                    i += if next == "]" { 1 } else { 2 };
                }
                "std" if next == ":" && self.l.cpp => {}
                "nullptr_t" => {}
                "struct" | "enum" | "class" if self.l.cpp => {}
                // `struct (unnamed at a.c:3:1)`, `struct Bits::(anonymous at a.c:3:1)`, or in clang 18 `struct (unnamed struct at a.c:3:1)`
                "unnamed" | "anonymous" if next == "at" || tokens.get(i + 1) == Some(&"at") => {
                    while i < tokens.len() && tokens[i] != ")" {
                        i += 1;
                    }
                    self.type_named("", t)?;
                }
                "struct" | "union" | "enum" if !self.l.cpp => {
                    if next != "(" {
                        i += 1;
                        self.type_named(next, t)?;
                    }
                }
                _ if w.starts_with(|c: char| c.is_alphabetic() || c == '_') => self.type_named(w, t)?,
                _ => return no(format!("the type `{t}`")),
            }
        }
        if !field {
            self.good.insert(known);
        }
        Ok(())
    }

    fn type_named(&mut self, n: &str, whole: &str) -> Checked {
        let l = self.l;
        if l.cpp && next_is_scope(whole, n) {
            return Ok(());
        }
        let files: BTreeSet<&str> = l.types.get(n).into_iter().flatten().filter(|d| d.0 == self.unit).filter_map(|d| l.file(*d)).collect();
        if self.at.0 != self.proof && !self.at.0.is_empty() && !n.is_empty() && files.len() == 1 && files.contains(self.proof.as_str()) {
            return Err(format!("this code uses the type `{n}`, which only the proof file declares, so it is something else, or nothing, where this file is compiled without that. Declare it here, or in a header"));
        }
        let key = (self.unit, format!("type {n}"));
        if !self.good.insert(key) {
            return Ok(());
        }
        let all: Vec<&'a Json> = l.types.get(n).map_or(&[][..], |v| v).iter().filter(|d| d.0 == self.unit).map(|d| d.1).collect();
        let mine: Vec<&'a Json> = all.iter().copied().filter(|d| at(&l.lines[self.unit], start(d)).is_some()).collect();
        let theirs = l.cpp && mine.is_empty();
        let found = if n.is_empty() || l.cpp && !theirs { mine } else { all };
        if found.is_empty() || theirs && found.iter().any(|d| kind(d) == "CXXRecordDecl") {
            return no(format!("the type `{whole}`"));
        }
        let (at, stack, contract) = (self.at.clone(), std::mem::take(&mut self.stack), self.contract);
        self.contract = false;
        let mut whole = found.iter().filter(|d| !n.is_empty() && (["TypedefDecl", "TypeAliasDecl"].contains(&kind(d)) || kids(d).next().is_some()) && kind(d) != "CXXConstructorDecl");
        if let Some(one) = whole.next() {
            if whole.any(|d| kind(d) == kind(one) && ty(d) != ty(one) || kind(d).ends_with("RecordDecl") && kind(one).ends_with("RecordDecl") || kind(d) == "EnumDecl" && kind(one) == "EnumDecl") {
                return no(format!("two types that are both called `{n}`"));
            }
        }
        for d in found {
            // In C++, `eager` has looked at the classes.
            if !(l.cpp && kind(d) == "CXXRecordDecl") {
                self.node(d, "")?;
            }
            if n.is_empty() || ["TypedefDecl", "TypeAliasDecl"].contains(&kind(d)) && ty(d).ends_with(name(d)) {
                // A struct that only has the name of the typedef.
                let id = kids(d).next().and_then(|t| t["decl"]["id"].as_str());
                let of: Vec<&'a Json> = l.types.get("").map_or(&[][..], |v| v).iter().filter(|x| x.0 == self.unit && x.1["id"].as_str() == id).map(|x| x.1).collect();
                of.into_iter().try_for_each(|x| self.node(x, ""))?;
            }
        }
        (self.at, self.stack, self.contract) = (at, stack, contract);
        Ok(())
    }

    /// What clang doesn't show, everywhere but in functions that nothing calls.
    fn text(&mut self) -> Checked {
        let l = self.l;
        let mut dead: Vec<(usize, usize)> = Vec::new();
        for (i, d) in l.functions.values().flatten() {
            if *i == self.unit && !self.done.contains(&(*i, start(d))) && (!l.cpp || kind(d) == "FunctionDecl") {
                dead.extend(kids(d).filter(|k| k["kind"] == "CompoundStmt").map(span));
            }
        }
        let lines = &l.lines[self.unit];
        let live = |o: usize| !dead.iter().any(|(a, b)| (*a..*b).contains(&o));
        let mut all: Vec<(usize, &str, &Line)> = Vec::new();
        for line in lines {
            if let Some(p) = line.text.trim_start().strip_prefix("#pragma") {
                if !p.trim().starts_with("once") {
                    self.at = (line.file.clone(), line.line);
                    return Err(format!("`#pragma {}` is not supported, because the prover ignores it", p.trim()));
                }
                continue;
            }
            all.extend(text::tokens(line.text).into_iter().map(|(o, t)| (o + line.start, t, line)));
        }
        let mut i = 0;
        while i < all.len() {
            let (o, w, line) = all[i];
            i += 1;
            if !live(o) {
                continue;
            }
            self.at = (line.file.clone(), line.line);
            if let Some(why) = text::odd(w, all.get(i).filter(|n| n.0 == o + w.len()).map_or("", |n| n.1)) {
                return Err(why);
            }
            if w == "." && all.get(i..i + 2).is_some_and(|n| n[0].1 == "." && n[1].1 == ".") {
                let before = all[..i - 1].iter().rev().map(|t| t.1).find(|t| ["[", "(", "{", "}", ";", ",", "case"].contains(t));
                if before == Some("[") {
                    return no("a value for a range of items, such as `[0 ... 3] = 1`");
                }
            }
            if ["typeof", "__typeof__", "__typeof", "typeof_unqual", "decltype", "__decltype"].contains(&w) {
                // The one that CALL makes is looked at in `call`.
                let own = i > 5 && all[i - 5].1.starts_with(l.key);
                let mut depth = 0;
                for (j, &(o, x, _)) in all.iter().enumerate().skip(i) {
                    depth += i32::from(x == "(") - i32::from(x == ")");
                    if own || depth == 0 {
                        break;
                    }
                    // For anything that is a place, it is a reference.
                    if w.contains("decltype") && (depth > 1 || ["[", "*"].contains(&x)) {
                        return no(format!("`{w}` with more than a name or a member, such as `decltype(items[0])` or `decltype((x))`. Write the type"));
                    }
                    let arrow = x != ">" || all[j - 1].1 == "-" && all[j - 1].0 + 1 == o;
                    if !(arrow && ["(", ")", "[", "]", "*", ".", "-", ">"].contains(&x) || x.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')) {
                        return no(format!("`{w}` with an expression other than a variable or a part of one"));
                    }
                }
            }
            if let Some(why) = forbidden(w, l.cpp).filter(|_| !w.starts_with(['"', '\''])) {
                return Err(why);
            }
            let bracket = w == "[" && all.get(i).is_some_and(|n| n.1 == "[");
            if ["__attribute__", "__attribute"].contains(&w) || bracket {
                // __attribute__((name, name(...))) and [[name, gnu::name(...)]]
                let (mut depth, first) = (0, i - usize::from(bracket));
                for &(o, x, line) in &all[first..] {
                    match x {
                        "(" | "[" => depth += 1,
                        ")" | "]" => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        x if depth == 2 && x.starts_with(|c: char| c.is_alphabetic() || c == '_') && !ATTRIBUTES.contains(&x.trim_matches('_')) && live(o) => {
                            self.at = (line.file.clone(), line.line);
                            return Err(format!("the attribute `{x}` is not supported, because the prover ignores it"));
                        }
                        _ => {}
                    }
                }
            }
        }
        Ok(())
    }
}

const ENUM: &str = "arithmetic with a value of an enum, whose sign the prover gets wrong. Convert it with `(int)` first";

/// Whether this names the function of a call.
fn callee_position(stack: &[&Json], n: &Json) -> bool {
    let Some(p) = stack.last() else { return false };
    matches!(kind(p), "CallExpr" | "CXXMemberCallExpr" | "CXXOperatorCallExpr") && kids(p).next().is_some_and(|f| std::ptr::eq(f, n))
        || matches!(kind(p), "ImplicitCastExpr" | "ParenExpr") && ["FunctionToPointerDecay", "BuiltinFnToFnPtr"].contains(&p["castKind"].as_str().unwrap_or("")) && callee_position(&stack[..stack.len() - 1], p)
}

/// `n` is a namespace or a class in front of `::`.
fn next_is_scope(whole: &str, n: &str) -> bool {
    whole.split_once(n).is_some_and(|(_, r)| r.starts_with("::"))
}

const NUMBERS: &[&str] = &["int", "unsigned int", "long", "unsigned long", "long long", "unsigned long long", "float", "double"];

/// Whether the compiler gives this value another type.
fn converts(n: &Json) -> bool {
    n["kind"] == "ImplicitCastExpr" && !matches!(n["castKind"].as_str(), Some("LValueToRValue" | "NoOp" | "NullToPointer" | "ArrayToPointerDecay" | "FunctionToPointerDecay"))
}

/// Whether the compiler converts this value from a type smaller than `int`. CBMC takes the type of the last side of `? :` instead.
fn converted_small(n: &Json) -> bool {
    converts(n) && kids(n).any(|k| !NUMBERS.contains(&ty(k).trim_start_matches("const ")))
}

/// Which of these names a compiler or the C library already uses for a function.
pub fn taken(cc: &Path, clang: &Path, names: &BTreeSet<(String, bool)>, work: &Path) -> Result<BTreeSet<String>, String> {
    let mut out = BTreeSet::new();
    let names: Vec<&(String, bool)> = names.iter().filter(|n| n.0 != "main" && n.0.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')).collect();
    if names.is_empty() {
        return Ok(out);
    }
    let file = work.join("taken.c");
    let ask = |cc: &Path, text: String, args: &[&str]| {
        std::fs::write(&file, text).map_err(|e| e.to_string())?;
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).chain([file.display().to_string(), "-lm".into()]).collect();
        run(cc, &args, work, Duration::from_secs(20), 0).map_err(|_| "the compiler did not start".to_owned())
    };
    for cc in [cc, clang] {
        let o = ask(cc, names.iter().map(|(n, _)| format!("#if __has_builtin({n})\nyes {n}\n#endif\n")).collect(), &["-E", "-P", "-xc"])?;
        if o.code != Some(0) {
            return Err(format!("`{}` can't say which functions it has. It needs gcc 10 or clang 10, or newer", cc.display()));
        }
        out.extend(o.out.lines().filter_map(|l| l.strip_prefix("yes ")).map(|n| n.trim().to_owned()));
    }
    // Compilers also know functions of the library by name without saying so. The linker finds all names but the user's own.
    let shared: Vec<&str> = names.iter().filter(|n| n.1).map(|n| n.0.as_str()).collect();
    let uses: String = shared.iter().map(|n| format!("extern char {n};\n")).chain(["char *all[] = {".into()]).chain(shared.iter().map(|n| format!("&{n}, "))).collect();
    let o = ask(clang, format!("{uses} 0}};\nint main(void) {{ return 0; }}\n"), &["-w", "-fno-builtin", "-xc", "-o", "taken"])?;
    out.extend(shared.iter().filter(|n| !o.err.contains(&format!("undefined reference to `{n}'"))).map(|n| (*n).to_owned()));
    Ok(out)
}
