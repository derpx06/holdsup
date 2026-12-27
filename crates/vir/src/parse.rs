//! JSON to typed VIR. Anything malformed is a frontend bug and is reported as such; anything the frontend refused stays a
//! refusal and spreads to every function and contract that depends on it.

use crate::*;
use num_bigint::BigInt;
use num_traits::{One, ToPrimitive, Zero};
use serde_json::Value;

#[derive(Clone, Debug)]
pub struct ParseError(pub String);

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid VIR: {}", self.0)
    }
}
impl std::error::Error for ParseError {}

enum Stop {
    Bad(ParseError),
    Refused(Refusal),
}
impl From<ParseError> for Stop {
    fn from(e: ParseError) -> Self {
        Stop::Bad(e)
    }
}

type R<T> = Result<T, ParseError>;
type S<T> = Result<T, Stop>;

fn bad<T>(msg: impl Into<String>) -> R<T> {
    Err(ParseError(msg.into()))
}

fn get<'a>(v: &'a Value, key: &str) -> R<&'a Value> {
    v.get(key).ok_or_else(|| ParseError(format!("missing `{key}` in {}", brief(v))))
}
fn brief(v: &Value) -> String {
    let s = v.to_string();
    if s.chars().count() > 120 { s.chars().take(120).collect::<String>() + "..." } else { s }
}
fn text(v: &Value) -> R<String> {
    v.as_str().map(str::to_owned).ok_or_else(|| ParseError(format!("expected a string, got {}", brief(v))))
}
fn list(v: &Value) -> R<&Vec<Value>> {
    v.as_array().ok_or_else(|| ParseError(format!("expected a list, got {}", brief(v))))
}
fn pair(v: &Value) -> R<(String, &Value)> {
    match v.as_array().map(Vec::as_slice) {
        Some([a, b]) => Ok((text(a)?, b)),
        _ => bad(format!("expected a [name, value] pair, got {}", brief(v))),
    }
}
fn boolean(v: &Value) -> R<bool> {
    v.as_bool().ok_or_else(|| ParseError(format!("expected true or false, got {}", brief(v))))
}
fn big(v: &Value) -> R<BigInt> {
    text(v)?.parse().map_err(|_| ParseError(format!("expected a decimal string, got {}", brief(v))))
}
/// Every field is known. `kinds` has the fields of each form, and the first of them is the one that says which form it is.
fn known_fields(v: &Value, kinds: &[&[&str]]) -> R<()> {
    let Some(o) = v.as_object() else { return bad(format!("expected an object, got {}", brief(v))) };
    // What no form fits is reported where it is read.
    let Some(kind) = kinds.iter().find(|k| o.contains_key(k[0])) else { return Ok(()) };
    match o.keys().find(|k| !kind.contains(&k.as_str())) {
        Some(k) => bad(format!("unknown field `{k}` in {}", brief(v))),
        None => Ok(()),
    }
}
const STATEMENTS: &[&[&str]] = &[
    &["let", "type", "value", "line"],
    &["set", "value", "line"],
    &["set_index", "index", "value", "line"],
    &["push", "value", "line"],
    &["set_field", "field", "value", "line"],
    &["if", "then", "else", "line"],
    &["while", "body", "step", "line"],
    &["break", "line"],
    &["continue", "line"],
    &["return", "line"],
    &["assert", "msg", "line"],
    &["fail", "msg", "line"],
    &["gap", "line"],
    &["eval", "line"],
];
const EXPRESSIONS: &[&[&str]] = &[
    &["bool"],
    &["int"],
    &["f64"],
    &["bv", "bits", "signed"],
    &["unit"],
    &["var"],
    &["op", "args", "bits", "signed"],
    &["and"],
    &["or"],
    &["cond"],
    &["call", "args"],
    &["record"],
    &["field", "of"],
    &["array", "elem", "max"],
    &["index", "of"],
    &["len"],
    &["none"],
    &["some"],
    &["is_some"],
    &["unwrap"],
    &["variant", "value", "type"],
    &["is", "of"],
    &["as", "of"],
    &["let_in", "value", "in"],
    &["gap", "type"],
];
const CONTRACT: &[&str] = &["id", "label", "target", "function", "file", "line", "inputs", "requires", "ensures", "may_fail", "unroll", "timeout_ms", "trusted", "here", "uses", "own", "proof"];

fn size(v: &Value) -> R<usize> {
    v.as_u64().and_then(|n| usize::try_from(n).ok()).ok_or_else(|| ParseError(format!("expected a count, got {}", brief(v))))
}
fn bits64(v: &Value) -> R<u64> {
    let t = text(v)?;
    t.strip_prefix("0x")
        .filter(|h| h.len() == 16)
        .and_then(|h| u64::from_str_radix(h, 16).ok())
        .ok_or_else(|| ParseError(format!("expected 0x and 16 hex digits, got {t}")))
}
fn line_of(v: &Value) -> u32 {
    v.get("line").and_then(Value::as_u64).unwrap_or(0) as u32
}

/// What a list says about being a text. Proofs don't need it, but messages and the gate do. It only makes sense for a list of whole numbers.
fn units(v: &Value, whole: bool) -> R<Option<Units>> {
    let Some(mark) = v.get("text") else { return Ok(None) };
    match Units::of(mark) {
        Some(u) if whole => Ok(Some(u)),
        _ => bad(format!("`text` can only be true, \"utf-16\" or \"utf-8\", and only for a list of integers, in {}", brief(v))),
    }
}

pub fn parse_type(v: &Value) -> R<Type> {
    if let Some(s) = v.as_str() {
        return match s {
            "bool" => Ok(Type::Bool),
            "int" => Ok(Type::Int),
            "f64" => Ok(Type::F64),
            "unit" => Ok(Type::Unit),
            _ => bad(format!("unknown type `{s}`")),
        };
    }
    // The word only matters to the gate.
    if let Some(word) = v.get("unit") {
        return if matches!(word.as_str(), Some("null" | "undefined")) { Ok(Type::Unit) } else { bad("`unit` must be \"null\" or \"undefined\"") };
    }
    if let Some(b) = v.get("bv") {
        return bv_type(b);
    }
    if let Some(fs) = v.get("record") {
        return Ok(Type::Record(typed_names(fs)?));
    }
    if let Some(a) = v.get("array") {
        let (elem, max) = (Box::new(parse_type(get(a, "elem")?)?), size(get(a, "max")?)?);
        units(a, *elem == Type::Int)?;
        return Ok(Type::Array { elem, max });
    }
    if let Some(o) = v.get("option") {
        return Ok(Type::Option(Box::new(parse_type(o)?)));
    }
    if let Some(vs) = v.get("union") {
        let vs = typed_names(vs)?;
        return if vs.is_empty() { bad("a union needs a variant") } else { Ok(Type::Union(vs)) };
    }
    bad(format!("unknown type {}", brief(v)))
}

fn bv_type(v: &Value) -> R<Type> {
    let bits = match size(get(v, "bits")?)? {
        bits @ (8 | 16 | 32 | 64) => bits as u32,
        bits => return bad(format!("unsupported width {bits}")),
    };
    Ok(Type::Bv { bits, signed: boolean(get(v, "signed")?)? })
}

fn typed_names(v: &Value) -> R<Vec<(String, Type)>> {
    let mut out: Vec<(String, Type)> = Vec::new();
    for p in list(v)? {
        let (n, t) = pair(p)?;
        if out.iter().any(|(o, _)| *o == n) {
            return bad(format!("duplicate name `{n}`"));
        }
        out.push((n, parse_type(t)?));
    }
    Ok(out)
}

/// The same type, ignoring how many elements an array may hold.
pub fn compatible(a: &Type, b: &Type) -> bool {
    let all = |x: &[(String, Type)], y: &[(String, Type)]| {
        x.len() == y.len() && x.iter().zip(y).all(|(p, q)| p.0 == q.0 && compatible(&p.1, &q.1))
    };
    match (a, b) {
        (Type::Array { elem: x, .. }, Type::Array { elem: y, .. }) => compatible(x, y),
        (Type::Option(x), Type::Option(y)) => compatible(x, y),
        (Type::Record(x), Type::Record(y)) | (Type::Union(x), Type::Union(y)) => all(x, y),
        _ => a == b,
    }
}

/// Stands for the result where two contracts are compared.
pub const RESULT: &str = "result of the function";

struct Sig {
    name: String,
    params: Vec<(String, Type)>,
    result: Type,
}

struct Ctx<'a> {
    sigs: &'a [Sig],
    refusals: &'a [Refusal],
    slots: Vec<(String, Type)>,
    /// Names in scope. Block exit truncates it.
    scope: Vec<usize>,
    result: Type,
    loops: usize,
    calls: Vec<usize>,
}

impl Ctx<'_> {
    fn slot(&self, name: &str) -> R<usize> {
        self.scope
            .iter()
            .copied()
            .find(|&i| self.slots[i].0 == name)
            .ok_or_else(|| ParseError(format!("`{name}` is not in scope")))
    }

    fn declare(&mut self, name: String, ty: Type) -> R<usize> {
        if self.slots.iter().any(|(n, _)| *n == name) {
            return bad(format!("`{name}` is declared twice"));
        }
        self.slots.push((name, ty));
        self.scope.push(self.slots.len() - 1);
        Ok(self.slots.len() - 1)
    }

    fn expect(&mut self, v: &Value, ty: &Type) -> S<Expr> {
        let e = self.expr(v)?;
        if !compatible(&e.ty, ty) {
            return Err(ParseError(format!("expected {ty:?} but {} is {:?}", brief(v), e.ty)).into());
        }
        Ok(e)
    }

    fn block(&mut self, v: &Value) -> S<Vec<Stmt>> {
        let depth = self.scope.len();
        let mut out = Vec::new();
        for s in list(v)? {
            out.push(self.stmt(s)?);
        }
        self.scope.truncate(depth);
        Ok(out)
    }

    fn stmt(&mut self, v: &Value) -> S<Stmt> {
        known_fields(v, STATEMENTS)?;
        let line = line_of(v);
        let msg = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
        let kind = if let Some(n) = v.get("let") {
            let ty = parse_type(get(v, "type")?)?;
            let e = self.expect(get(v, "value")?, &ty)?;
            StmtKind::Set(self.declare(text(n)?, ty)?, e)
        } else if let Some(n) = v.get("set") {
            let s = self.slot(&text(n)?)?;
            let ty = self.slots[s].1.clone();
            StmtKind::Set(s, self.expect(get(v, "value")?, &ty)?)
        } else if let Some(n) = v.get("set_index") {
            let s = self.slot(&text(n)?)?;
            let elem = self.elem_of(s)?;
            let i = self.expect(get(v, "index")?, &Type::Int)?;
            StmtKind::SetIndex(s, i, self.expect(get(v, "value")?, &elem)?)
        } else if let Some(n) = v.get("push") {
            let s = self.slot(&text(n)?)?;
            let elem = self.elem_of(s)?;
            StmtKind::Push(s, self.expect(get(v, "value")?, &elem)?)
        } else if let Some(n) = v.get("set_field") {
            let s = self.slot(&text(n)?)?;
            let f = text(get(v, "field")?)?;
            let Type::Record(fs) = &self.slots[s].1 else {
                return Err(ParseError(format!("`{}` is not a record", self.slots[s].0)).into());
            };
            let i = name_index(fs, &f)?;
            let ty = fs[i].1.clone();
            StmtKind::SetField(s, i, self.expect(get(v, "value")?, &ty)?)
        } else if let Some(c) = v.get("if") {
            let c = self.expect(c, &Type::Bool)?;
            let empty = Value::Array(vec![]);
            StmtKind::If(c, self.block(get(v, "then")?)?, self.block(v.get("else").unwrap_or(&empty))?)
        } else if let Some(c) = v.get("while") {
            let cond = self.expect(c, &Type::Bool)?;
            self.loops += 1;
            let body = self.block(get(v, "body")?)?;
            self.loops -= 1;
            // `break` inside a step would belong to an outer loop, which no language here means.
            let outer = std::mem::take(&mut self.loops);
            let empty = Value::Array(vec![]);
            let step = self.block(v.get("step").unwrap_or(&empty))?;
            self.loops = outer;
            StmtKind::While { cond, body, step }
        } else if v.get("break").is_some() || v.get("continue").is_some() {
            if self.loops == 0 {
                return Err(ParseError("`break` or `continue` outside a loop".into()).into());
            }
            if v.get("break").is_some() { StmtKind::Break } else { StmtKind::Continue }
        } else if let Some(e) = v.get("return") {
            let ty = self.result.clone();
            StmtKind::Return(self.expect(e, &ty)?)
        } else if let Some(e) = v.get("assert") {
            StmtKind::Assert(self.expect(e, &Type::Bool)?, msg("msg"))
        } else if let Some(k) = v.get("fail") {
            let k = text(k)?;
            let kind = FailKind::from_name(&k).ok_or_else(|| ParseError(format!("unknown failure `{k}`")))?;
            StmtKind::Fail(kind, msg("msg"))
        } else if v.get("gap").is_some() {
            StmtKind::Gap(msg("gap"))
        } else if let Some(e) = v.get("eval") {
            StmtKind::Eval(self.expr(e)?)
        } else {
            return Err(ParseError(format!("unknown statement {}", brief(v))).into());
        };
        Ok(Stmt { line, kind })
    }

    fn elem_of(&self, slot: usize) -> R<Type> {
        match &self.slots[slot].1 {
            Type::Array { elem, .. } => Ok((**elem).clone()),
            _ => bad(format!("`{}` is not an array", self.slots[slot].0)),
        }
    }

    fn expr(&mut self, v: &Value) -> S<Expr> {
        known_fields(v, EXPRESSIONS)?;
        let made = |ty: Type, kind: ExprKind| Ok(Expr { ty, kind });
        if let Some(b) = v.get("bool") {
            return made(Type::Bool, ExprKind::Bool(boolean(b)?));
        }
        if let Some(i) = v.get("int") {
            return made(Type::Int, ExprKind::Int(big(i)?));
        }
        if let Some(f) = v.get("f64") {
            return made(Type::F64, ExprKind::F64(bits64(f)?));
        }
        if let Some(b) = v.get("bv") {
            let ty = bv_type(v)?;
            let Type::Bv { bits, signed } = ty else { unreachable!() };
            let n = big(b)?;
            let (lo, hi) = bv_bounds(bits, signed);
            if n < lo || n > hi {
                return Err(ParseError(format!("{n} does not fit in {bits} bits")).into());
            }
            let raw = if n < BigInt::zero() { n + (BigInt::one() << bits) } else { n };
            return made(ty, ExprKind::Bv(raw.to_u64().expect("in range")));
        }
        if v.get("unit").is_some() {
            return made(Type::Unit, ExprKind::Unit);
        }
        if let Some(n) = v.get("var") {
            let s = self.slot(&text(n)?)?;
            return made(self.slots[s].1.clone(), ExprKind::Var(s));
        }
        if let Some(op) = v.get("op") {
            let name = text(op)?;
            if name != "bv.cast" && (v.get("bits").is_some() || v.get("signed").is_some()) {
                return Err(ParseError(format!("`{name}` has no width of its own, in {}", brief(v))).into());
            }
            let mut args = Vec::new();
            for a in list(get(v, "args")?)? {
                args.push(self.expr(a)?);
            }
            let (op, ty) = typed_op(&name, &args, v)?;
            return made(ty, ExprKind::Op(op, args));
        }
        for (key, is_and) in [("and", true), ("or", false)] {
            if let Some(xs) = v.get(key) {
                let [a, b] = list(xs)?.as_slice() else {
                    return Err(ParseError(format!("`{key}` takes two operands")).into());
                };
                let (a, b) = (Box::new(self.expect(a, &Type::Bool)?), Box::new(self.expect(b, &Type::Bool)?));
                return made(Type::Bool, if is_and { ExprKind::And(a, b) } else { ExprKind::Or(a, b) });
            }
        }
        if let Some(xs) = v.get("cond") {
            let [c, a, b] = list(xs)?.as_slice() else {
                return Err(ParseError("`cond` takes three operands".into()).into());
            };
            let c = self.expect(c, &Type::Bool)?;
            let a = self.expr(a)?;
            let ty = a.ty.clone();
            let b = self.expect(b, &ty)?;
            return made(ty, ExprKind::Cond(Box::new(c), Box::new(a), Box::new(b)));
        }
        if let Some(f) = v.get("call") {
            let name = text(f)?;
            let Some(i) = self.sigs.iter().position(|s| s.name == name) else {
                return Err(match self.refusals.iter().find(|r| r.function == name) {
                    Some(r) => Stop::Refused(r.clone()),
                    None => ParseError(format!("call to unknown function `{name}`")).into(),
                });
            };
            let params: Vec<Type> = self.sigs[i].params.iter().map(|p| p.1.clone()).collect();
            let given = list(get(v, "args")?)?;
            if given.len() != params.len() {
                return Err(ParseError(format!("`{name}` takes {} arguments", params.len())).into());
            }
            let mut args = Vec::new();
            for (a, t) in given.iter().zip(&params) {
                args.push(self.expect(a, t)?);
            }
            self.calls.push(i);
            return made(self.sigs[i].result.clone(), ExprKind::Call(i, args));
        }
        if let Some(fs) = v.get("record") {
            let (mut tys, mut vals) = (Vec::new(), Vec::new());
            for f in list(fs)? {
                let (n, e) = pair(f)?;
                let e = self.expr(e)?;
                if tys.iter().any(|(o, _)| *o == n) {
                    return Err(ParseError(format!("duplicate field `{n}`")).into());
                }
                tys.push((n, e.ty.clone()));
                vals.push(e);
            }
            return made(Type::Record(tys), ExprKind::Record(vals));
        }
        if let Some(f) = v.get("field") {
            let of = self.expr(get(v, "of")?)?;
            let Type::Record(fs) = &of.ty else {
                return Err(ParseError(format!("{} is not a record", brief(v))).into());
            };
            let i = name_index(fs, &text(f)?)?;
            return made(fs[i].1.clone(), ExprKind::Field(i, Box::new(of)));
        }
        if let Some(xs) = v.get("array") {
            let elem = parse_type(get(v, "elem")?)?;
            let max = size(get(v, "max")?)?;
            let mut out = Vec::new();
            for x in list(xs)? {
                out.push(self.expect(x, &elem)?);
            }
            if out.len() > max {
                return Err(ParseError("array literal longer than its maximum".into()).into());
            }
            return made(Type::Array { elem: Box::new(elem), max }, ExprKind::Array(out));
        }
        if let Some(i) = v.get("index") {
            let of = self.expr(get(v, "of")?)?;
            let Type::Array { elem, .. } = &of.ty else {
                return Err(ParseError(format!("{} is not an array", brief(v))).into());
            };
            let ty = (**elem).clone();
            let i = self.expect(i, &Type::Int)?;
            return made(ty, ExprKind::Index(Box::new(of), Box::new(i)));
        }
        if let Some(a) = v.get("len") {
            let of = self.expr(a)?;
            if !matches!(of.ty, Type::Array { .. }) {
                return Err(ParseError(format!("{} is not an array", brief(v))).into());
            }
            return made(Type::Int, ExprKind::Len(Box::new(of)));
        }
        if let Some(t) = v.get("none") {
            return made(Type::Option(Box::new(parse_type(t)?)), ExprKind::None);
        }
        if let Some(e) = v.get("some") {
            let e = self.expr(e)?;
            return made(Type::Option(Box::new(e.ty.clone())), ExprKind::Some(Box::new(e)));
        }
        for (key, test) in [("is_some", true), ("unwrap", false)] {
            if let Some(e) = v.get(key) {
                let e = self.expr(e)?;
                let Type::Option(t) = &e.ty else {
                    return Err(ParseError(format!("{} is not an option", brief(v))).into());
                };
                let t = (**t).clone();
                let e = Box::new(e);
                return if test { made(Type::Bool, ExprKind::IsSome(e)) } else { made(t, ExprKind::Unwrap(e)) };
            }
        }
        if let Some(n) = v.get("variant") {
            let ty = parse_type(get(v, "type")?)?;
            let Type::Union(vs) = &ty else {
                return Err(ParseError(format!("{} is not a union", brief(v))).into());
            };
            let i = name_index(vs, &text(n)?)?;
            let vt = vs[i].1.clone();
            let e = self.expect(get(v, "value")?, &vt)?;
            return made(ty, ExprKind::Variant(i, Box::new(e)));
        }
        for (key, test) in [("is", true), ("as", false)] {
            if let Some(n) = v.get(key) {
                let of = self.expr(get(v, "of")?)?;
                let Type::Union(vs) = &of.ty else {
                    return Err(ParseError(format!("{} is not a union", brief(v))).into());
                };
                let i = name_index(vs, &text(n)?)?;
                let t = vs[i].1.clone();
                let of = Box::new(of);
                return if test { made(Type::Bool, ExprKind::Is(i, of)) } else { made(t, ExprKind::As(i, of)) };
            }
        }
        if let Some(n) = v.get("let_in") {
            let e = self.expr(get(v, "value")?)?;
            let depth = self.scope.len();
            let slot = self.declare(text(n)?, e.ty.clone())?;
            let body = self.expr(get(v, "in")?)?;
            self.scope.truncate(depth);
            return made(body.ty.clone(), ExprKind::Let(slot, Box::new(e), Box::new(body)));
        }
        if let Some(why) = v.get("gap") {
            return made(parse_type(get(v, "type")?)?, ExprKind::Gap(text(why)?));
        }
        Err(ParseError(format!("unknown expression {}", brief(v))).into())
    }
}

fn name_index(fs: &[(String, Type)], name: &str) -> R<usize> {
    fs.iter().position(|(n, _)| n == name).ok_or_else(|| ParseError(format!("no field or variant `{name}`")))
}

fn bv_bounds(bits: u32, signed: bool) -> (BigInt, BigInt) {
    let one = BigInt::one();
    if signed { (-(one.clone() << (bits - 1)), (one.clone() << (bits - 1)) - one) } else { (BigInt::zero(), (one.clone() << bits) - one) }
}

fn typed_op(name: &str, args: &[Expr], v: &Value) -> R<(Op, Type)> {
    use Op::*;
    let (b, i, f) = (Type::Bool, Type::Int, Type::F64);
    let bv32 = |signed| Type::Bv { bits: 32, signed };
    // name, operator, operand type, operand count, result type
    let fixed: &[(&str, Op, &Type, usize, Type)] = &[
        ("bool.not", BoolNot, &b, 1, Type::Bool),
        ("bool.eq", BoolEq, &b, 2, Type::Bool),
        ("int.add", IntAdd, &i, 2, Type::Int),
        ("int.sub", IntSub, &i, 2, Type::Int),
        ("int.mul", IntMul, &i, 2, Type::Int),
        ("int.neg", IntNeg, &i, 1, Type::Int),
        ("int.eq", IntEq, &i, 2, Type::Bool),
        ("int.lt", IntLt, &i, 2, Type::Bool),
        ("int.le", IntLe, &i, 2, Type::Bool),
        ("int.floordiv", IntFloorDiv, &i, 2, Type::Int),
        ("int.floormod", IntFloorMod, &i, 2, Type::Int),
        ("int.truncdiv", IntTruncDiv, &i, 2, Type::Int),
        ("int.truncmod", IntTruncMod, &i, 2, Type::Int),
        ("int.to_f64", IntToF64, &i, 1, Type::F64),
        ("f64.add", F64Add, &f, 2, Type::F64),
        ("f64.sub", F64Sub, &f, 2, Type::F64),
        ("f64.mul", F64Mul, &f, 2, Type::F64),
        ("f64.div", F64Div, &f, 2, Type::F64),
        ("f64.rem", F64Rem, &f, 2, Type::F64),
        ("f64.neg", F64Neg, &f, 1, Type::F64),
        ("f64.abs", F64Abs, &f, 1, Type::F64),
        ("f64.sqrt", F64Sqrt, &f, 1, Type::F64),
        ("f64.eq", F64Eq, &f, 2, Type::Bool),
        ("f64.lt", F64Lt, &f, 2, Type::Bool),
        ("f64.le", F64Le, &f, 2, Type::Bool),
        ("f64.same", F64Same, &f, 2, Type::Bool),
        ("f64.floor", F64Floor, &f, 1, Type::F64),
        ("f64.ceil", F64Ceil, &f, 1, Type::F64),
        ("f64.trunc", F64Trunc, &f, 1, Type::F64),
        ("f64.js_round", F64JsRound, &f, 1, Type::F64),
        ("f64.js_min", F64JsMin, &f, 2, Type::F64),
        ("f64.js_max", F64JsMax, &f, 2, Type::F64),
        ("f64.is_nan", F64IsNan, &f, 1, Type::Bool),
        ("f64.is_finite", F64IsFinite, &f, 1, Type::Bool),
        ("f64.is_whole", F64IsWhole, &f, 1, Type::Bool),
        ("f64.to_int", F64ToInt, &f, 1, Type::Int),
        ("f64.to_int32", F64ToInt32, &f, 1, bv32(true)),
        ("f64.to_uint32", F64ToUint32, &f, 1, bv32(false)),
    ];
    if let Some((_, op, operand, count, result)) = fixed.iter().find(|r| r.0 == name) {
        if args.len() != *count || args.iter().any(|a| a.ty != **operand) {
            return bad(format!("`{name}` takes {count} {operand:?}, in {}", brief(v)));
        }
        return Ok((*op, result.clone()));
    }
    let Some(Expr { ty: ty @ Type::Bv { bits, .. }, .. }) = args.first() else {
        return bad(format!("unknown operator or operand type for `{name}` in {}", brief(v)));
    };
    let (op, count, result) = match name {
        "bv.add" => (BvAdd, 2, ty.clone()),
        "bv.sub" => (BvSub, 2, ty.clone()),
        "bv.mul" => (BvMul, 2, ty.clone()),
        "bv.div" => (BvDiv, 2, ty.clone()),
        "bv.rem" => (BvRem, 2, ty.clone()),
        "bv.and" => (BvAnd, 2, ty.clone()),
        "bv.or" => (BvOr, 2, ty.clone()),
        "bv.xor" => (BvXor, 2, ty.clone()),
        "bv.neg" => (BvNeg, 1, ty.clone()),
        "bv.not" => (BvNot, 1, ty.clone()),
        "bv.shl" => (BvShl, 2, ty.clone()),
        "bv.shr" => (BvShr, 2, ty.clone()),
        "bv.eq" => (BvEq, 2, Type::Bool),
        "bv.lt" => (BvLt, 2, Type::Bool),
        "bv.le" => (BvLe, 2, Type::Bool),
        "bv.cast" => (BvCast, 1, bv_type(v)?),
        "bv.to_int" => (BvToInt, 1, Type::Int),
        "bv.to_f64" => (BvToF64, 1, Type::F64),
        _ => return bad(format!("unknown operator `{name}`")),
    };
    if args.len() != count {
        return bad(format!("`{name}` takes {count} operands"));
    }
    if count == 2 {
        let want = if matches!(op, BvShl | BvShr) { Type::Bv { bits: *bits, signed: false } } else { ty.clone() };
        if args[1].ty != want {
            return bad(format!("the second operand of `{name}` should be {want:?}, in {}", brief(v)));
        }
    }
    Ok((op, result))
}

/// Whether control can't run past the end of `body`.
fn ends(body: &[Stmt]) -> bool {
    body.iter().any(|s| match &s.kind {
        StmtKind::Return(_) | StmtKind::Fail(..) | StmtKind::Gap(_) | StmtKind::Break | StmtKind::Continue => true,
        StmtKind::If(_, a, b) => ends(a) && ends(b),
        StmtKind::While { cond, body, .. } => matches!(cond.kind, ExprKind::Bool(true)) && !breaks(body),
        _ => false,
    })
}
fn breaks(body: &[Stmt]) -> bool {
    body.iter().any(|s| match &s.kind {
        StmtKind::Break => true,
        StmtKind::If(_, a, b) => breaks(a) || breaks(b),
        _ => false,
    })
}

pub fn parse_domain(v: &Value) -> R<Domain> {
    let named = |x: &Value| -> R<Vec<(String, Domain)>> {
        list(x)?.iter().map(|p| pair(p).and_then(|(n, d)| Ok((n, parse_domain(d)?)))).collect()
    };
    let two = |x: &'_ Value| -> R<(Value, Value)> {
        match list(x)?.as_slice() {
            [a, b] => Ok((a.clone(), b.clone())),
            _ => bad("a range takes two bounds"),
        }
    };
    if let Some(r) = v.get("f64_whole") {
        let (lo, hi) = two(r)?;
        let (lo, hi) = (big(&lo)?, big(&hi)?);
        let safe: BigInt = BigInt::one() << 53;
        if lo < -safe.clone() || hi > safe {
            return bad("a whole-number range must stay within 2^53");
        }
        return Ok(Domain::F64Whole(lo, hi));
    }
    if let Some(r) = v.get("f64_range") {
        let (lo, hi) = two(r)?;
        let (lo, hi) = (f64::from_bits(bits64(&lo)?), f64::from_bits(bits64(&hi)?));
        return if lo.is_finite() && hi.is_finite() { Ok(Domain::F64Range(lo, hi)) } else { bad("bounds must be finite") };
    }
    if v.get("f64_any").is_some() {
        return Ok(Domain::F64Any);
    }
    if let Some(r) = v.get("int_range") {
        let (lo, hi) = two(r)?;
        let end = |x: &Value| if x.is_null() { Ok(None) } else { big(x).map(Some) };
        return Ok(Domain::IntRange(end(&lo)?, end(&hi)?));
    }
    if let Some(r) = v.get("bv_range") {
        let Type::Bv { bits, signed } = bv_type(v)? else { unreachable!() };
        let (lo, hi) = two(r)?;
        let (lo, hi) = (big(&lo)?, big(&hi)?);
        let (min, max) = bv_bounds(bits, signed);
        if lo < min || hi > max {
            return bad("the range does not fit the width");
        }
        return Ok(Domain::BvRange { lo, hi, bits, signed });
    }
    if v.get("bool_any").is_some() {
        return Ok(Domain::BoolAny);
    }
    if v.get("unit_any").is_some() {
        return Ok(Domain::Unit);
    }
    if let Some(d) = v.get("array_of") {
        let (min, max) = (size(get(v, "min")?)?, size(get(v, "max")?)?);
        let elem = Box::new(parse_domain(d)?);
        let text = units(v, matches!(*elem, Domain::IntRange(..)))?;
        return Ok(Domain::Array { elem, min, max, text });
    }
    if let Some(fs) = v.get("record_of") {
        return Ok(Domain::Record(named(fs)?));
    }
    if let Some(d) = v.get("option_of") {
        let word = match v.get("absent").map(|w| w.as_str()) {
            None => None,
            Some(Some("null")) => Some("null"),
            Some(Some("undefined")) => Some("undefined"),
            Some(Some("missing")) => Some("missing"),
            _ => return bad("`absent` must be \"null\", \"undefined\" or \"missing\""),
        };
        return Ok(Domain::Option(Box::new(parse_domain(d)?), word));
    }
    if let Some(vs) = v.get("union_of") {
        let vs = named(vs)?;
        return if vs.is_empty() { bad("a union needs a variant") } else { Ok(Domain::Union(vs)) };
    }
    bad(format!("unknown input range {}", brief(v)))
}

pub fn parse_module(v: &Value) -> R<Module> {
    parse(v, true)
}

/// Like `parse_module`, but a function that makes no sense is only refused, so that the other contracts of the project still get their results.
pub fn parse_project(v: &Value) -> R<Module> {
    parse(v, false)
}

fn parse(v: &Value, strict: bool) -> R<Module> {
    if get(v, "vir")?.as_u64() != Some(1) {
        return bad("this version of holdsup reads VIR version 1");
    }
    let mut refusals = Vec::new();
    for r in list(get(v, "refusals")?)? {
        refusals.push(Refusal {
            function: text(get(r, "function")?)?,
            file: text(get(r, "file")?)?,
            line: line_of(r),
            reason: text(get(r, "reason")?)?,
        });
    }
    let raw = list(get(v, "functions")?)?;
    let mut sigs: Vec<Sig> = Vec::new();
    for f in raw {
        let name = text(get(f, "name")?)?;
        if sigs.iter().any(|s| s.name == name) || refusals.iter().any(|r| r.function == name) {
            return bad(format!("function `{name}` appears twice"));
        }
        sigs.push(Sig { name, params: typed_names(get(f, "params")?)?, result: parse_type(get(f, "result")?)? });
    }

    let mut functions = Vec::new();
    let mut status: Vec<Result<Vec<usize>, Refusal>> = Vec::new();
    for (f, sig) in raw.iter().zip(&sigs) {
        let mut cx = Ctx {
            sigs: &sigs,
            refusals: &refusals,
            slots: sig.params.clone(),
            scope: (0..sig.params.len()).collect(),
            result: sig.result.clone(),
            loops: 0,
            calls: vec![],
        };
        let body = match cx.block(get(f, "body")?) {
            Ok(body) if sig.result != Type::Unit && !ends(&body) => Err(Stop::Bad(ParseError("it can reach its end without returning".into()))),
            body => body,
        };
        let body = match body {
            Ok(body) => {
                status.push(Ok(cx.calls));
                body
            }
            Err(Stop::Refused(r)) => {
                status.push(Err(r));
                vec![]
            }
            Err(Stop::Bad(e)) if strict => return bad(format!("in `{}`: {}", sig.name, e.0)),
            Err(Stop::Bad(e)) => {
                status.push(Err(Refusal {
                    function: sig.name.clone(),
                    file: text(get(f, "file")?)?,
                    line: line_of(f),
                    reason: format!("{TRANSLATED_WRONGLY}: {}", e.0),
                }));
                vec![]
            }
        };
        functions.push(Function {
            name: sig.name.clone(),
            file: text(get(f, "file")?)?,
            line: line_of(f),
            params: sig.params.clone(),
            result: sig.result.clone(),
            slots: cx.slots,
            body,
        });
    }
    refuse_recursion(&functions, &mut status);
    spread_refusals(&mut status);

    let resolve = |name: &str| -> R<Result<usize, Refusal>> {
        if let Some(r) = refusals.iter().find(|r| r.function == name) {
            return Ok(Err(r.clone()));
        }
        match functions.iter().position(|f| f.name == name) {
            Some(i) => Ok(status[i].clone().map(|_| i)),
            None => bad(format!("contract names unknown function `{name}`")),
        }
    };
    let mut contracts: Vec<Contract> = Vec::new();
    for c in list(get(v, "contracts")?)? {
        known_fields(c, &[CONTRACT])?;
        let id = text(get(c, "id")?)?;
        if contracts.iter().any(|o| o.id == id) {
            return bad(format!("contract `{id}` appears twice"));
        }
        let fname = text(get(c, "function")?)?;
        let function = resolve(&fname)?;
        let mut inputs = Vec::new();
        for p in list(get(c, "inputs")?)? {
            let (n, d) = pair(p)?;
            // The solver knows the parts of an input by names such as `xs[0]` and `m?`. Two that share one would count as equal.
            if inputs.iter().any(|(o, _)| *o == n) || n.contains(['.', '[', '?', '!', '#']) || n == RESULT {
                return bad(format!("an input of `{id}` can't be called `{n}`, or two have that name"));
            }
            inputs.push((n, parse_domain(d)?));
        }
        let input_types: Vec<Type> = inputs.iter().map(|(_, d)| d.ty()).collect();
        let result = if let Ok(i) = function {
            check_params(&functions[i], &input_types, &id)?;
            Some(functions[i].result.clone())
        } else {
            None
        };
        let rule = |r: &Value, takes_result: bool| -> R<Rule> {
            let function = resolve(&text(get(r, "function")?)?)?;
            if let Ok(i) = function {
                let mut want = input_types.clone();
                if takes_result && let Some(t) = &result {
                    want.insert(0, t.clone());
                }
                if functions[i].result != Type::Bool {
                    return bad(format!("a rule of `{id}` does not return a boolean"));
                }
                if !takes_result || result.is_some() {
                    check_params(&functions[i], &want, &id)?;
                }
            }
            Ok(Rule { name: text(get(r, "name")?)?, function, text: text(get(r, "text")?)? })
        };
        let rules = |key: &str, takes_result: bool| -> R<Vec<Rule>> {
            list(get(c, key)?)?.iter().map(|r| rule(r, takes_result)).collect()
        };
        let (requires, ensures) = (rules("requires", false)?, rules("ensures", true)?);
        // The real program answers by name, so one of two that share a name would never be looked at.
        if let Some(r) = ensures.iter().enumerate().find_map(|(i, r)| ensures[..i].iter().any(|o| o.name == r.name).then_some(r)) {
            return bad(format!("two rules of `{id}` are called `{}`. Give each its own name", r.name));
        }
        let may_fail = match c.get("may_fail") {
            None | Some(Value::Null) => None,
            Some(r) => Some(rule(r, false)?),
        };
        contracts.push(Contract {
            id,
            label: c.get("label").map_or(Ok(fname.clone()), text)?,
            function_name: fname,
            function,
            file: text(get(c, "file")?)?,
            line: line_of(c),
            inputs,
            requires,
            ensures,
            may_fail,
            unroll: c.get("unroll").map(size).transpose()?.unwrap_or(16),
            timeout_ms: c.get("timeout_ms").map(size).transpose()?.unwrap_or(10_000) as u64,
            // What `here` says is shown like the rest, but it can differ on another machine, so `describe` in the CLI leaves it out of the lock.
            trusted: ["trusted", "here"].iter().filter_map(|k| c.get(*k)).map(list).collect::<R<Vec<_>>>()?.into_iter().flatten().map(text).collect::<R<_>>()?,
        });
    }
    Ok(Module { language: text(get(v, "language")?)?, frontend: text(get(v, "frontend")?)?, functions, contracts })
}

fn check_params(f: &Function, want: &[Type], id: &str) -> R<()> {
    let ok = f.params.len() == want.len() && f.params.iter().zip(want).all(|((_, a), b)| compatible(a, b));
    if ok { Ok(()) } else { bad(format!("`{}` in contract `{id}` takes {:?}, not {want:?}", f.name, f.params)) }
}

fn refuse_recursion(functions: &[Function], status: &mut [Result<Vec<usize>, Refusal>]) {
    let reaches_itself = |start: usize| {
        let (mut todo, mut seen) = (vec![start], vec![false; status.len()]);
        while let Some(i) = todo.pop() {
            for &c in status[i].as_deref().unwrap_or(&[]) {
                if c == start {
                    return true;
                }
                if !std::mem::replace(&mut seen[c], true) {
                    todo.push(c);
                }
            }
        }
        false
    };
    let recursive: Vec<usize> = (0..status.len()).filter(|&i| reaches_itself(i)).collect();
    for i in recursive {
        let f = &functions[i];
        status[i] = Err(Refusal {
            function: f.name.clone(),
            file: f.file.clone(),
            line: f.line,
            reason: "recursion is not supported yet".into(),
        });
    }
}

fn spread_refusals(status: &mut [Result<Vec<usize>, Refusal>]) {
    loop {
        let next = status.iter().enumerate().find_map(|(i, s)| {
            let calls = s.as_ref().ok()?;
            calls.iter().find_map(|&c| status[c].as_ref().err()).map(|r| (i, r.clone()))
        });
        match next {
            Some((i, r)) => status[i] = Err(r),
            None => return,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn module(functions: Value, refusals: Value) -> Value {
        json!({"vir": 1, "language": "t", "frontend": "t", "functions": functions, "refusals": refusals, "contracts": [
            {"id": "c", "function": "f", "file": "p", "line": 1, "inputs": [["x", {"f64_any": true}]], "requires": [], "ensures": []}
        ]})
    }
    fn func(name: &str, body: Value) -> Value {
        json!({"name": name, "file": "a.ts", "line": 7, "params": [["x", "f64"]], "result": "f64", "body": body})
    }

    #[test]
    fn refusals_reach_every_caller() {
        let m = parse_module(&module(
            json!([func("f", json!([{"return": {"call": "g", "args": [{"var": "x"}]}}])),
                   func("g", json!([{"return": {"call": "h", "args": [{"var": "x"}]}}]))]),
            json!([{"function": "h", "file": "a.ts", "line": 9, "reason": "async"}]),
        ))
        .unwrap();
        assert_eq!(m.contracts[0].function.as_ref().unwrap_err().line, 9);
    }

    #[test]
    fn recursion_is_refused() {
        let m = parse_module(&module(json!([func("f", json!([{"return": {"call": "f", "args": [{"var": "x"}]}}]))]), json!([])));
        assert!(m.unwrap().contracts[0].function.as_ref().unwrap_err().reason.contains("recursion"));
    }

    #[test]
    fn malformed_programs_are_rejected() {
        for body in [
            json!([]),
            json!([{"return": {"bool": true}}]),
            json!([{"return": {"var": "nope"}}]),
            json!([{"break": true}]),
            json!([{"return": {"op": "int.add", "args": [{"var": "x"}, {"var": "x"}]}}]),
            json!([{"if": {"bool": true}, "then": [{"let": "y", "type": "f64", "value": {"var": "x"}}]}, {"return": {"var": "y"}}]),
        ] {
            assert!(parse_module(&module(json!([func("f", body.clone())]), json!([]))).is_err(), "{body}");
        }
    }

    /// Two inputs that share one unknown make a rule about them look true.
    #[test]
    fn inputs_have_names_of_their_own() {
        for (a, b, fine) in [("a", "b", true), ("a", "a", false), ("xs", "xs[0]", false), ("o", "o.0:a", false), ("m", "m!", false), ("m", "m?", false), ("u", "u#", false), ("x", "result of the function", false)] {
            let mut j = module(json!([{"name": "f", "file": "a.ts", "line": 7, "params": [["p", "f64"], ["q", "f64"]], "result": "f64", "body": [{"return": {"var": "p"}}]}]), json!([]));
            j["contracts"][0]["inputs"] = json!([[a, {"f64_any": true}], [b, {"f64_any": true}]]);
            assert_eq!(parse_module(&j).is_ok(), fine, "{a} {b}");
        }
    }

    #[test]
    fn rules_have_names_of_their_own() {
        let yes = json!({"name": "r", "file": "a.ts", "line": 7, "params": [["r", "f64"], ["x", "f64"]], "result": "bool", "body": [{"return": {"bool": true}}]});
        for (other, fine) in [("in range", false), ("in range ", true)] {
            let mut j = module(json!([func("f", json!([{"return": {"var": "x"}}])), yes]), json!([]));
            j["contracts"][0]["ensures"] = json!([{"name": "in range", "function": "r", "text": ""}, {"name": other, "function": "r", "text": ""}]);
            assert_eq!(parse_module(&j).is_ok(), fine, "{other}");
        }
    }

    #[test]
    fn a_text_is_a_list_of_whole_numbers() {
        let range = |of: Value, text: Value| parse_domain(&json!({"array_of": of, "min": 0, "max": 3, "text": text}));
        let whole = json!({"int_range": ["0", "127"]});
        for (mark, units) in [(json!(true), Units::CodePoints), (json!("utf-16"), Units::Utf16), (json!("utf-8"), Units::Utf8)] {
            assert!(matches!(range(whole.clone(), mark.clone()), Ok(Domain::Array { text: Some(u), .. }) if u == units));
            assert!(range(json!({"bool_any": true}), mark.clone()).is_err());
            assert_eq!(parse_type(&json!({"array": {"elem": "int", "max": 3, "text": mark}})).unwrap(), parse_type(&json!({"array": {"elem": "int", "max": 3}})).unwrap());
        }
        assert!(matches!(parse_domain(&json!({"array_of": whole, "min": 0, "max": 3})), Ok(Domain::Array { text: None, .. })));
        for text in [json!(false), json!(null), json!("true"), json!(1), json!("utf16"), json!("UTF-8"), json!(""), json!(["utf-8"])] {
            assert!(range(whole.clone(), text.clone()).is_err(), "{text}");
            assert!(parse_type(&json!({"array": {"elem": "int", "max": 3, "text": text}})).is_err(), "{text}");
        }
        for of in [json!({"f64_whole": ["0", "9"]}), json!({"bool_any": true}), json!({"array_of": whole, "min": 0, "max": 3}), json!({"bv_range": ["0", "9"], "bits": 8, "signed": false})] {
            assert!(range(of.clone(), json!(true)).is_err(), "{of}");
        }
        // A type stays the same type.
        assert_eq!(parse_type(&json!({"array": {"elem": "int", "max": 3, "text": true}})).unwrap(), parse_type(&json!({"array": {"elem": "int", "max": 3}})).unwrap());
        assert!(parse_type(&json!({"array": {"elem": "f64", "max": 3, "text": true}})).is_err());
    }

    /// Otherwise a misspelt `else` would silently mean that there is none.
    #[test]
    fn nothing_has_two_words() {
        assert_eq!(parse_type(&serde_json::json!({"unit": "null"})).unwrap(), Type::Unit);
        assert!(parse_type(&serde_json::json!({"unit": "nil"})).is_err());
    }

    #[test]
    fn unknown_fields_are_an_error() {
        let ret = json!({"return": {"var": "x"}});
        for body in [
            json!([{"if": {"bool": true}, "then": [ret], "esle": []}, ret]),
            json!([{"while": {"bool": false}, "body": [], "steps": []}, ret]),
            json!([{"return": {"var": "x"}, "eval": {"var": "x"}}]),
            json!([{"return": {"var": "x", "field": "y"}}]),
            json!([{"return": {"op": "f64.neg", "args": [{"var": "x"}], "bits": 8}}]),
            json!([{"assume": {"bool": false}}, ret]),
        ] {
            assert!(parse_module(&module(json!([func("f", body.clone())]), json!([]))).is_err(), "{body}");
        }
        let mut j = module(json!([func("f", json!([ret]))]), json!([]));
        assert!(parse_module(&j).is_ok());
        j["contracts"][0]["trustet"] = json!(["the moon"]);
        assert!(parse_module(&j).is_err());
        assert!(parse_type(&json!({"bv": {"bits": 4294967304u64, "signed": false}})).is_err());
    }

    #[test]
    fn a_malformed_function_only_stops_its_callers() {
        let mut j = module(
            json!([func("f", json!([{"return": {"call": "bad", "args": [{"var": "x"}]}}])),
                   func("bad", json!([{"return": {"var": "nope"}}])),
                   func("empty", json!([])),
                   func("fine", json!([{"return": {"var": "x"}}]))]),
            json!([]),
        );
        for name in ["empty", "fine"] {
            let mut c = j["contracts"][0].clone();
            (c["id"], c["function"]) = (json!(name), json!(name));
            j["contracts"].as_array_mut().unwrap().push(c);
        }
        assert!(parse_module(&j).is_err());
        let m = parse_project(&j).unwrap();
        for (c, fine) in m.contracts.iter().zip([false, false, true]) {
            assert_eq!(c.function.is_ok(), fine, "{}", c.id);
            assert!(c.function.as_ref().err().is_none_or(|r| r.reason.contains("a bug in holdsup")));
        }
    }
}
