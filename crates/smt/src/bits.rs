//! Bit-vectors and IEEE-754 floats: exact, so a counterexample is one, and `unsat` is a proof.
//!
//! An `int` is kept in 64 signed bits, which is only allowed when ranges show that no value in the formula can leave 62.

use crate::range::{F64Range, Range, SAFE, small};
use crate::{Node, Pool, Read, Script, T};
use num_bigint::BigInt;
use num_traits::{One, ToPrimitive};
use std::collections::HashMap;
use std::fmt::Write;
use vir::{Op, Type, mask};

const FP: &str = "(_ FloatingPoint 11 53)";
const NAN: &str = "(_ NaN 11 53)";
const ZERO: &str = "(_ +zero 11 53)";
const INT_BITS: u32 = 62;

struct Lower<'a> {
    pool: &'a Pool,
    out: String,
    map: HashMap<T, String>,
}

fn sort(ty: &Type) -> String {
    match ty {
        Type::Bool => "Bool".into(),
        Type::Int => "(_ BitVec 64)".into(),
        Type::F64 => FP.into(),
        Type::Bv { bits, .. } => format!("(_ BitVec {bits})"),
        _ => unreachable!("only scalars are terms"),
    }
}
fn bv_lit(v: u64, bits: u32) -> String {
    format!("(_ bv{} {bits})", mask(v, bits))
}
fn int_lit(i: &BigInt) -> String {
    bv_lit(i.to_i64().expect("ranges keep integers within 62 bits") as u64, 64)
}
fn fp_lit(bits: u64) -> String {
    if f64::from_bits(bits).is_nan() {
        return NAN.into();
    }
    format!("(fp #b{:01b} #b{:011b} #b{:052b})", bits >> 63, bits >> 52 & 0x7ff, bits & ((1 << 52) - 1))
}

pub fn script(pool: &Pool, assertion: T) -> Option<Script> {
    let mut lw = Lower { pool, out: String::new(), map: HashMap::new() };
    let mut reads = Vec::new();
    for t in pool.reachable(&[assertion]) {
        if *pool.ty(t) == Type::Int && !small(pool.range(t), INT_BITS) {
            return None;
        }
        let e = lw.term(t, &mut reads)?;
        lw.map.insert(t, e);
    }
    let goal = lw.map[&assertion].clone();
    let mut text = lw.out;
    let _ = writeln!(text, "(assert {goal})");
    Some(Script { text, reads })
}

impl Lower<'_> {
    fn define(&mut self, t: T, body: String) -> String {
        let n = format!("t{}", t.0);
        let _ = writeln!(self.out, "(define-fun {n} () {} {body})", sort(self.pool.ty(t)));
        n
    }
    fn assert(&mut self, body: &str) {
        let _ = writeln!(self.out, "(assert {body})");
    }
    fn frange(&self, t: T) -> F64Range {
        let Range::F64(r) = self.pool.range(t) else { unreachable!("a double") };
        *r
    }

    fn term(&mut self, t: T, reads: &mut Vec<(String, Read, Vec<String>)>) -> Option<String> {
        let ty = self.pool.ty(t).clone();
        let list = |xs: &[T]| xs.iter().map(|x| self.map[x].as_str()).collect::<Vec<_>>().join(" ");
        let body = match self.pool.node(t).clone() {
            Node::Bool(b) => return Some(b.to_string()),
            Node::Int(i) => return Some(int_lit(&i)),
            Node::F64(b) => return Some(fp_lit(b)),
            Node::Bv(b) => {
                let Type::Bv { bits, .. } = ty else { unreachable!() };
                return Some(bv_lit(b, bits));
            }
            Node::Sym(name) => return Some(self.symbol(&name, t, &ty, reads)),
            Node::Not(a) => format!("(not {})", self.map[&a]),
            Node::And(xs) => format!("(and {})", list(&xs)),
            Node::Or(xs) => format!("(or {})", list(&xs)),
            Node::Ite(c, a, b) => format!("(ite {} {} {})", self.map[&c], self.map[&a], self.map[&b]),
            // On floats, SMT-LIB's `=` is VIR's "same": one NaN, and two zeros.
            Node::Same(a, b) => format!("(= {} {})", self.map[&a], self.map[&b]),
            Node::Op(op, xs) => self.op(op, &xs, &ty)?,
        };
        Some(self.define(t, body))
    }

    fn symbol(&mut self, name: &str, t: T, ty: &Type, reads: &mut Vec<(String, Read, Vec<String>)>) -> String {
        let n = format!("t{}", t.0);
        let mut read = |r: Read, x: &str| reads.push((name.into(), r, vec![x.into()]));
        match ty {
            Type::F64 => {
                let r = self.frange(t);
                if r.safe() && !r.neg_zero {
                    // Building a whole double from a small integer is far easier on the solver than asking for a double
                    // that happens to be whole.
                    let width = 65 - (r.magnitude() as u64).leading_zeros();
                    let (lo, hi) = (r.lo as i64 as u64, r.hi as i64 as u64);
                    let _ = writeln!(self.out, "(declare-const {n}b (_ BitVec {width}))");
                    self.assert(&format!("(and (bvsle {} {n}b) (bvsle {n}b {}))", bv_lit(lo, width), bv_lit(hi, width)));
                    let _ = writeln!(self.out, "(define-fun {n} () {FP} ((_ to_fp 11 53) RNE {n}b))");
                    read(Read::WholeBv(width), &format!("{n}b"));
                    return n;
                }
                let _ = writeln!(self.out, "(declare-const {n} {FP})");
                read(Read::Fp, &n);
                let mut facts = vec![format!("(fp.leq {} {n} {})", fp_lit(r.lo.to_bits()), fp_lit(r.hi.to_bits()))];
                if r.whole {
                    facts.push(format!("(or (fp.isInfinite {n}) (fp.eq {n} (fp.roundToIntegral RTZ {n})))"));
                }
                if !r.neg_zero {
                    facts.push(format!("(not (= {n} (_ -zero 11 53)))"));
                }
                let all = format!("(and {})", facts.join(" "));
                self.assert(&if r.nan { format!("(or (fp.isNaN {n}) {all})") } else { all });
            }
            Type::Bool => {
                let _ = writeln!(self.out, "(declare-const {n} Bool)");
                read(Read::Bool, &n);
            }
            _ => {
                let _ = writeln!(self.out, "(declare-const {n} {})", sort(ty));
                let (bits, le) = match ty {
                    Type::Bv { bits, signed: false } => (*bits, "bvule"),
                    Type::Bv { bits, .. } => (*bits, "bvsle"),
                    _ => (64, "bvsle"),
                };
                read(if *ty == Type::Int { Read::IntBv } else { Read::Bv }, &n);
                let Range::Int(Some(lo), Some(hi)) = self.pool.range(t) else { unreachable!("checked") };
                let lit = |i: &BigInt| {
                    let m: BigInt = BigInt::one() << 64;
                    let i = if *i < BigInt::from(0) { i + m } else { i.clone() };
                    bv_lit(i.to_u64().expect("fits"), bits)
                };
                let fact = format!("(and ({le} {} {n}) ({le} {n} {}))", lit(lo), lit(hi));
                self.assert(&fact);
            }
        }
        n
    }

    fn op(&mut self, op: Op, xs: &[T], ty: &Type) -> Option<String> {
        use Op::*;
        let a = self.map[&xs[0]].as_str();
        let b = xs.get(1).map(|x| self.map[x].as_str()).unwrap_or_default();
        let signed = match self.pool.ty(xs[0]) {
            Type::Bv { signed, .. } => *signed,
            _ => true,
        };
        let pick = |s: &'static str, u: &'static str| if signed { s } else { u };
        let int_operand = *self.pool.ty(xs[0]) == Type::Int;
        Some(match op {
            IntAdd | BvAdd => format!("(bvadd {a} {b})"),
            IntSub | BvSub => format!("(bvsub {a} {b})"),
            IntMul | BvMul => format!("(bvmul {a} {b})"),
            IntNeg | BvNeg => format!("(bvneg {a})"),
            IntLt | BvLt => format!("({} {a} {b})", pick("bvslt", "bvult")),
            IntLe | BvLe => format!("({} {a} {b})", pick("bvsle", "bvule")),
            IntTruncDiv | BvDiv => format!("({} {a} {b})", pick("bvsdiv", "bvudiv")),
            IntTruncMod | BvRem => format!("({} {a} {b})", pick("bvsrem", "bvurem")),
            // `bvsmod` has the divisor's sign.
            IntFloorMod => format!("(bvsmod {a} {b})"),
            IntFloorDiv => format!("(bvsdiv (bvsub {a} (bvsmod {a} {b})) {b})"),
            BvAnd => format!("(bvand {a} {b})"),
            BvOr => format!("(bvor {a} {b})"),
            BvXor => format!("(bvxor {a} {b})"),
            BvNot => format!("(bvnot {a})"),
            BvShl => format!("(bvshl {a} {b})"),
            BvShr => format!("({} {a} {b})", pick("bvashr", "bvlshr")),
            BvCast | BvToInt => {
                let Type::Bv { bits: from, .. } = *self.pool.ty(xs[0]) else { unreachable!() };
                let to = if let Type::Bv { bits, .. } = ty { *bits } else { 64 };
                if to <= from {
                    if to == from { a.to_owned() } else { format!("((_ extract {} 0) {a})", to - 1) }
                } else {
                    format!("((_ {} {}) {a})", pick("sign_extend", "zero_extend"), to - from)
                }
            }
            IntToF64 | BvToF64 => format!("((_ {} 11 53) RNE {a})", if int_operand || signed { "to_fp" } else { "to_fp_unsigned" }),

            F64Add => format!("(fp.add RNE {a} {b})"),
            F64Sub => format!("(fp.sub RNE {a} {b})"),
            F64Mul => format!("(fp.mul RNE {a} {b})"),
            F64Div => format!("(fp.div RNE {a} {b})"),
            F64Neg => format!("(fp.neg {a})"),
            F64Abs => format!("(fp.abs {a})"),
            F64Sqrt => format!("(fp.sqrt RNE {a})"),
            F64Eq => format!("(fp.eq {a} {b})"),
            F64Lt => format!("(fp.lt {a} {b})"),
            F64Le => format!("(fp.leq {a} {b})"),
            F64Floor => format!("(fp.roundToIntegral RTN {a})"),
            F64Ceil => format!("(fp.roundToIntegral RTP {a})"),
            F64Trunc => format!("(fp.roundToIntegral RTZ {a})"),
            F64IsNan => format!("(fp.isNaN {a})"),
            F64IsFinite => format!("(not (or (fp.isNaN {a}) (fp.isInfinite {a})))"),
            F64IsWhole => format!("(and (not (fp.isInfinite {a})) (fp.eq {a} (fp.roundToIntegral RTZ {a})))"),
            F64JsRound => {
                // Where `a` has a fraction, `a - floor(a)` is exact or at least on the right side of a half.
                let (down, half, one) = (format!("(fp.roundToIntegral RTN {a})"), fp_lit(0.5f64.to_bits()), fp_lit(1f64.to_bits()));
                format!(
                    "(ite (fp.eq {a} {down}) {a} (let ((r (ite (fp.geq (fp.sub RNE {a} {down}) {half}) (fp.add RNE {down} {one}) {down}))) (ite (and (fp.isZero r) (fp.isNegative {a})) (_ -zero 11 53) (ite (fp.isNaN {a}) {NAN} r))))"
                )
            }
            F64JsMin | F64JsMax => {
                // `fp.min` may return either zero, so the order of zeros is spelled out.
                let (cmp, sign) = if op == F64JsMin { ("fp.lt", "fp.isNegative") } else { ("fp.gt", "fp.isPositive") };
                format!("(ite (or (fp.isNaN {a}) (fp.isNaN {b})) {NAN} (ite (fp.eq {a} {b}) (ite ({sign} {a}) {a} {b}) (ite ({cmp} {a} {b}) {a} {b})))")
            }
            F64Rem => {
                let (ra, rb) = (self.frange(xs[0]), self.frange(xs[1]));
                if ra.safe() && rb.safe() && ra.magnitude() < SAFE && rb.magnitude() < SAFE {
                    let int = |x: &str| format!("((_ fp.to_sbv 64) RTZ {x})");
                    let r = format!("((_ to_fp 11 53) RNE (bvsrem {} {}))", int(a), int(b));
                    format!("(ite (fp.isZero {b}) {NAN} (let ((r {r})) (ite (and (fp.isZero r) (fp.isNegative {a})) (_ -zero 11 53) r)))")
                } else {
                    // `fp.rem` rounds the quotient to nearest, so its result can be negative where `fmod` is not. Adding
                    // the divisor back is exact, because the answer is always a double.
                    format!(
                        "(ite (or (fp.isNaN {a}) (fp.isNaN {b}) (fp.isInfinite {a}) (fp.isZero {b})) {NAN} (ite (fp.isInfinite {b}) {a} (let ((r (fp.rem (fp.abs {a}) (fp.abs {b})))) (let ((m (fp.abs (ite (fp.lt r {ZERO}) (fp.add RNE r (fp.abs {b})) r)))) (ite (fp.isNegative {a}) (fp.neg m) m)))))"
                    )
                }
            }
            F64ToInt => {
                if self.frange(xs[0]).magnitude() > 4e18 {
                    return None;
                }
                format!("((_ fp.to_sbv 64) RTZ {a})")
            }
            F64ToInt32 | F64ToUint32 => {
                let r = self.frange(xs[0]);
                if r.finite() && r.magnitude() <= SAFE {
                    let low = format!("((_ extract 31 0) ((_ fp.to_sbv 64) RTZ {a}))");
                    if r.nan { format!("(ite (fp.isNaN {a}) {} {low})", bv_lit(0, 32)) } else { low }
                } else {
                    // From 2^84 up, every double is a multiple of 2^32.
                    let big = fp_lit(2f64.powi(84).to_bits());
                    format!("(ite (fp.lt (fp.abs {a}) {big}) ((_ extract 31 0) ((_ fp.to_sbv 86) RTZ {a})) {})", bv_lit(0, 32))
                }
            }
            BoolNot | BoolEq | IntEq | BvEq | F64Same => unreachable!("built as other nodes"),
        })
    }
}
