//! VIR: types, and a parser that type-checks. `docs/VIR.md` is the definition.

mod literals;
mod parse;
pub use literals::{Number, literals};
pub use parse::{ParseError, RESULT, compatible, parse_domain, parse_module, parse_project, parse_type};

use num_bigint::BigInt;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Type {
    Bool,
    Int,
    F64,
    Bv { bits: u32, signed: bool },
    Unit,
    Record(Vec<(String, Type)>),
    Array { elem: Box<Type>, max: usize },
    Option(Box<Type>),
    Union(Vec<(String, Type)>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Op {
    BoolNot, BoolEq,
    IntAdd, IntSub, IntMul, IntNeg, IntEq, IntLt, IntLe,
    IntFloorDiv, IntFloorMod, IntTruncDiv, IntTruncMod, IntToF64,
    F64Add, F64Sub, F64Mul, F64Div, F64Rem, F64Neg, F64Abs, F64Sqrt,
    F64Eq, F64Lt, F64Le, F64Same,
    F64Floor, F64Ceil, F64Trunc, F64JsRound, F64JsMin, F64JsMax,
    F64IsNan, F64IsFinite, F64IsWhole, F64ToInt, F64ToInt32, F64ToUint32,
    BvAdd, BvSub, BvMul, BvNeg, BvDiv, BvRem, BvAnd, BvOr, BvXor, BvNot,
    BvShl, BvShr, BvEq, BvLt, BvLe, BvCast, BvToInt, BvToF64,
}

#[derive(Clone, Debug)]
pub struct Expr {
    pub ty: Type,
    pub kind: ExprKind,
}

#[derive(Clone, Debug)]
pub enum ExprKind {
    Bool(bool),
    Int(BigInt),
    /// The bits of the double.
    F64(u64),
    /// The low `bits` bits. Higher bits are zero.
    Bv(u64),
    Unit,
    Var(usize),
    Op(Op, Vec<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Cond(Box<Expr>, Box<Expr>, Box<Expr>),
    /// Index into `Module::functions`.
    Call(usize, Vec<Expr>),
    Record(Vec<Expr>),
    Field(usize, Box<Expr>),
    Array(Vec<Expr>),
    /// The array, then the index: the order in which they are evaluated.
    Index(Box<Expr>, Box<Expr>),
    Len(Box<Expr>),
    None,
    Some(Box<Expr>),
    IsSome(Box<Expr>),
    Unwrap(Box<Expr>),
    Variant(usize, Box<Expr>),
    Is(usize, Box<Expr>),
    As(usize, Box<Expr>),
    /// Bind a slot, then evaluate the last expression.
    Let(usize, Box<Expr>, Box<Expr>),
    /// The frontend can't say what happens here. Nothing may be claimed about executions that get to it.
    Gap(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FailKind {
    Throw, Assert, DivideByZero, Index, Absent, Variant, Overflow, NotWhole,
}

impl FailKind {
    pub fn name(self) -> &'static str {
        match self {
            FailKind::Throw => "throw",
            FailKind::Assert => "assert",
            FailKind::DivideByZero => "divide_by_zero",
            FailKind::Index => "index",
            FailKind::Absent => "absent",
            FailKind::Variant => "variant",
            FailKind::Overflow => "overflow",
            FailKind::NotWhole => "not_whole",
        }
    }
    pub fn from_name(s: &str) -> Option<Self> {
        use FailKind::*;
        [Throw, Assert, DivideByZero, Index, Absent, Variant, Overflow, NotWhole]
            .into_iter()
            .find(|k| k.name() == s)
    }
}

#[derive(Clone, Debug)]
pub struct Stmt {
    pub line: u32,
    pub kind: StmtKind,
}

#[derive(Clone, Debug)]
pub enum StmtKind {
    /// `let` and `set` are the same once names are resolved to slots.
    Set(usize, Expr),
    SetIndex(usize, Expr, Expr),
    Push(usize, Expr),
    SetField(usize, usize, Expr),
    If(Expr, Vec<Stmt>, Vec<Stmt>),
    While { cond: Expr, body: Vec<Stmt>, step: Vec<Stmt> },
    Break,
    Continue,
    Return(Expr),
    Assert(Expr, String),
    Fail(FailKind, String),
    Eval(Expr),
    Gap(String),
}

#[derive(Clone, Debug)]
pub struct Function {
    pub name: String,
    pub file: String,
    pub line: u32,
    /// The parameters are slots `0..params.len()`.
    pub params: Vec<(String, Type)>,
    pub result: Type,
    /// Every slot's name and type, parameters first.
    pub slots: Vec<(String, Type)>,
    pub body: Vec<Stmt>,
}

#[derive(Clone, Debug)]
pub struct Refusal {
    pub function: String,
    pub file: String,
    pub line: u32,
    pub reason: String,
}

/// How the reason starts if a frontend wrote something that makes no sense.
pub const TRANSLATED_WRONGLY: &str = "holdsup translated this function wrongly, which is a bug in holdsup";

/// What the numbers of a text stand for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Units {
    CodePoints,
    Utf16,
    Utf8,
}

impl Units {
    /// What the mark `"text"` of a list says. Nothing if it isn't one of its values.
    pub fn of(mark: &serde_json::Value) -> Option<Units> {
        match (mark.as_bool(), mark.as_str()) {
            (Some(true), _) => Some(Units::CodePoints),
            (_, Some("utf-16")) => Some(Units::Utf16),
            (_, Some("utf-8")) => Some(Units::Utf8),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Domain {
    F64Whole(BigInt, BigInt),
    F64Range(f64, f64),
    F64Any,
    IntRange(Option<BigInt>, Option<BigInt>),
    BvRange { lo: BigInt, hi: BigInt, bits: u32, signed: bool },
    BoolAny,
    Unit,
    /// `text` says that the numbers are a text, and what each of them is. Only messages and the gate look at it.
    Array { elem: Box<Domain>, min: usize, max: usize, text: Option<Units> },
    Record(Vec<(String, Domain)>),
    /// The word for "absent" in the language, if it has more than one.
    Option(Box<Domain>, Option<&'static str>),
    Union(Vec<(String, Domain)>),
}

impl Domain {
    pub fn ty(&self) -> Type {
        let fields = |fs: &[(String, Domain)]| fs.iter().map(|(n, d)| (n.clone(), d.ty())).collect();
        match self {
            Domain::F64Whole(..) | Domain::F64Range(..) | Domain::F64Any => Type::F64,
            Domain::IntRange(..) => Type::Int,
            Domain::BvRange { bits, signed, .. } => Type::Bv { bits: *bits, signed: *signed },
            Domain::BoolAny => Type::Bool,
            Domain::Unit => Type::Unit,
            Domain::Array { elem, max, .. } => Type::Array { elem: Box::new(elem.ty()), max: *max },
            Domain::Record(fs) => Type::Record(fields(fs)),
            Domain::Option(d, _) => Type::Option(Box::new(d.ty())),
            Domain::Union(vs) => Type::Union(fields(vs)),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Rule {
    pub name: String,
    /// Index into `Module::functions`. `None` if the frontend refused it.
    pub function: Result<usize, Refusal>,
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct Contract {
    pub id: String,
    pub function_name: String,
    /// The function's name for people.
    pub label: String,
    /// The index, or why the function can't be checked.
    pub function: Result<usize, Refusal>,
    pub file: String,
    pub line: u32,
    pub inputs: Vec<(String, Domain)>,
    pub requires: Vec<Rule>,
    pub ensures: Vec<Rule>,
    pub may_fail: Option<Rule>,
    pub unroll: usize,
    pub timeout_ms: u64,
    pub trusted: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Module {
    pub language: String,
    pub frontend: String,
    pub functions: Vec<Function>,
    pub contracts: Vec<Contract>,
}

/// Interpret the low `bits` bits of `v` as a number.
pub fn bv_value(v: u64, bits: u32, signed: bool) -> i128 {
    let v = mask(v, bits);
    if signed && bits > 0 && v >> (bits - 1) & 1 == 1 { v as i128 - (1i128 << bits) } else { v as i128 }
}

pub fn mask(v: u64, bits: u32) -> u64 {
    if bits >= 64 { v } else { v & ((1u64 << bits) - 1) }
}
