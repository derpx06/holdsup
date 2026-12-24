//! What is known about a term's value without asking the solver. Every range is an over-approximation.

use num_bigint::BigInt;
use num_traits::{One, Signed, Zero};
use vir::{Op, Type};
use vir_interp::big_to_f64;

#[derive(Clone, Debug, PartialEq)]
pub enum Range {
    Bool,
    /// Also used for fixed-width integers, where it holds the signed or unsigned value.
    Int(Option<BigInt>, Option<BigInt>),
    F64(F64Range),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct F64Range {
    /// Bounds for every value that isn't NaN. They may be infinite.
    pub lo: f64,
    pub hi: f64,
    pub nan: bool,
    /// Every finite value is a whole number.
    pub whole: bool,
    /// May be `-0`.
    pub neg_zero: bool,
}

pub const SAFE: f64 = 9007199254740992.0;

impl F64Range {
    pub const ANY: Self = Self { lo: f64::NEG_INFINITY, hi: f64::INFINITY, nan: true, whole: false, neg_zero: true };

    pub fn finite(&self) -> bool {
        self.lo.is_finite() && self.hi.is_finite()
    }
    pub fn magnitude(&self) -> f64 {
        self.lo.abs().max(self.hi.abs())
    }
    pub fn has_zero(&self) -> bool {
        self.lo <= 0.0 && self.hi >= 0.0
    }
    /// Whole, finite, a number, and small enough that whole-number arithmetic on it is exact.
    pub fn safe(&self) -> bool {
        self.whole && !self.nan && self.magnitude() <= SAFE
    }
    fn negative(&self) -> bool {
        self.lo < 0.0 || self.neg_zero
    }
    fn norm(mut self) -> Self {
        if !self.has_zero() {
            self.neg_zero = false;
        }
        // Keep plain zeros in the bounds, so that no corner calculation picks up a sign that isn't there.
        self.lo += 0.0;
        self.hi += 0.0;
        self
    }
}

pub fn full(ty: &Type) -> Range {
    match ty {
        Type::F64 => Range::F64(F64Range::ANY),
        Type::Bv { bits, signed } => {
            let (lo, hi) = bv_bounds(*bits, *signed);
            Range::Int(Some(lo), Some(hi))
        }
        Type::Int => Range::Int(None, None),
        _ => Range::Bool,
    }
}

pub fn bv_bounds(bits: u32, signed: bool) -> (BigInt, BigInt) {
    let one = BigInt::one();
    if signed {
        let h: BigInt = one.clone() << (bits - 1);
        (-h.clone(), h - one)
    } else {
        (BigInt::zero(), (one.clone() << bits) - one)
    }
}

pub fn join(a: &Range, b: &Range) -> Range {
    match (a, b) {
        (Range::Int(al, ah), Range::Int(bl, bh)) => Range::Int(
            al.as_ref().zip(bl.as_ref()).map(|(a, b)| a.min(b).clone()),
            ah.as_ref().zip(bh.as_ref()).map(|(a, b)| a.max(b).clone()),
        ),
        (Range::F64(a), Range::F64(b)) => Range::F64(F64Range {
            lo: a.lo.min(b.lo),
            hi: a.hi.max(b.hi),
            nan: a.nan || b.nan,
            whole: a.whole && b.whole,
            neg_zero: a.neg_zero || b.neg_zero,
        }),
        _ => Range::Bool,
    }
}

type Ends = (Option<BigInt>, Option<BigInt>);

fn int_corners(a: &Ends, b: &Ends, f: impl Fn(&BigInt, &BigInt) -> BigInt) -> Ends {
    let (Some(al), Some(ah), Some(bl), Some(bh)) = (&a.0, &a.1, &b.0, &b.1) else { return (None, None) };
    // Numbers this long cost more than the range is worth.
    if [al, ah, bl, bh].iter().any(|x| x.bits() > 4096) {
        return (None, None);
    }
    let c = [f(al, bl), f(al, bh), f(ah, bl), f(ah, bh)];
    (c.iter().min().cloned(), c.iter().max().cloned())
}

/// The range before any wrapping.
pub fn int_op(op: Op, a: &Ends, b: Option<&Ends>) -> Ends {
    use Op::*;
    let add = |x: &Option<BigInt>, y: &Option<BigInt>| x.as_ref().zip(y.as_ref()).map(|(x, y)| x + y);
    let neg = |x: &Ends| -> Ends { (x.1.as_ref().map(|v| -v), x.0.as_ref().map(|v| -v)) };
    let size = |x: &Ends| x.0.as_ref().zip(x.1.as_ref()).map(|(l, h)| l.abs().max(h.abs()));
    match (op, b) {
        (IntAdd | BvAdd, Some(b)) => (add(&a.0, &b.0), add(&a.1, &b.1)),
        (IntSub | BvSub, Some(b)) => {
            let b = neg(b);
            (add(&a.0, &b.0), add(&a.1, &b.1))
        }
        (IntMul | BvMul, Some(b)) => int_corners(a, b, |x, y| x * y),
        (IntNeg | BvNeg, None) => neg(a),
        // The quotient never has a larger magnitude than the dividend, give or take the rounding direction.
        (IntFloorDiv | IntTruncDiv | BvDiv, Some(b)) => {
            let nonneg = a.0.as_ref().is_some_and(|l| !l.is_negative()) && b.0.as_ref().is_some_and(|l| !l.is_negative());
            match size(a) {
                Some(m) if nonneg => {
                    // A divisor of zero has already failed, so the smallest one that matters is 1.
                    let d = b.0.clone().unwrap_or_default().max(BigInt::one());
                    (Some(BigInt::zero()), Some(m / d))
                }
                Some(m) => (Some(-m.clone() - 1), Some(m)),
                None => (None, None),
            }
        }
        (IntTruncMod | BvRem | IntFloorMod, Some(b)) => {
            let Some(m) = size(b).map(|m| (m - 1i32).max(BigInt::zero())) else { return (None, None) };
            let sign = if op == IntFloorMod { b } else { a };
            let lo = if sign.0.as_ref().is_some_and(|l| !l.is_negative()) { BigInt::zero() } else { -m.clone() };
            let hi = if sign.1.as_ref().is_some_and(|h| !h.is_positive()) { BigInt::zero() } else { m };
            (Some(lo), Some(hi))
        }
        _ => (None, None),
    }
}

fn f64_corners(a: &F64Range, b: &F64Range, f: impl Fn(f64, f64) -> f64) -> Option<(f64, f64)> {
    let c = [f(a.lo, b.lo), f(a.lo, b.hi), f(a.hi, b.lo), f(a.hi, b.hi)];
    if c.iter().any(|x| x.is_nan()) {
        return None;
    }
    Some((c.iter().copied().fold(f64::INFINITY, f64::min), c.iter().copied().fold(f64::NEG_INFINITY, f64::max)))
}

fn f64_op(op: Op, a: &F64Range, b: Option<&F64Range>) -> F64Range {
    use Op::*;
    let any = F64Range::ANY;
    let map = |f: fn(f64) -> f64, whole: bool, neg_zero: bool| F64Range { lo: f(a.lo), hi: f(a.hi), nan: a.nan, whole, neg_zero }.norm();
    // Rounding to nearest is monotonic, so rounded corners bound rounded results.
    match (op, b) {
        (F64Add | F64Sub | F64Mul, Some(b)) => {
            let ends = match op {
                F64Add => f64_corners(a, b, |x, y| x + y),
                F64Sub => f64_corners(a, b, |x, y| x - y),
                _ => f64_corners(a, b, |x, y| x * y),
            };
            // Infinities can meet as `inf - inf` or `0 * inf` away from the corners too.
            let mixes = !a.finite() || !b.finite();
            let (lo, hi) = if mixes { (f64::NEG_INFINITY, f64::INFINITY) } else { ends.unwrap_or((f64::NEG_INFINITY, f64::INFINITY)) };
            let neg_zero = match op {
                F64Add => a.neg_zero && b.neg_zero,
                F64Sub => a.neg_zero && b.has_zero(),
                _ => a.negative() || b.negative(),
            };
            F64Range { lo, hi, nan: a.nan || b.nan || mixes, whole: a.whole && b.whole, neg_zero }.norm()
        }
        (F64Div, Some(b)) => {
            if b.has_zero() || !a.finite() || !b.finite() {
                return any;
            }
            match f64_corners(a, b, |x, y| x / y) {
                Some((lo, hi)) => {
                    F64Range { lo, hi, nan: a.nan || b.nan, whole: false, neg_zero: a.negative() || b.negative() }.norm()
                }
                None => any,
            }
        }
        (F64Rem, Some(b)) => {
            let mut m = a.magnitude().min(b.magnitude());
            if a.whole && b.whole && b.magnitude() <= SAFE {
                m = m.min((b.magnitude() - 1.0).max(0.0));
            }
            F64Range {
                lo: if a.lo < 0.0 { -m } else { 0.0 },
                hi: if a.hi > 0.0 { m } else { 0.0 },
                nan: a.nan || b.nan || !a.finite() || b.has_zero(),
                whole: a.whole && b.whole,
                neg_zero: a.negative(),
            }
            .norm()
        }
        (F64Neg, None) => F64Range { lo: -a.hi, hi: -a.lo, neg_zero: a.has_zero(), ..*a }.norm(),
        (F64Abs, None) => F64Range { lo: if a.has_zero() { 0.0 } else { a.lo.abs().min(a.hi.abs()) }, hi: a.magnitude(), neg_zero: false, ..*a }.norm(),
        (F64Sqrt, None) => F64Range { lo: a.lo.max(0.0).sqrt(), hi: a.hi.max(0.0).sqrt(), nan: a.nan || a.lo < 0.0, whole: false, neg_zero: a.neg_zero }.norm(),
        (F64Floor, None) => map(f64::floor, true, a.neg_zero),
        (F64Ceil, None) => map(f64::ceil, true, a.negative()),
        (F64Trunc, None) => map(f64::trunc, true, a.negative()),
        (F64JsRound, None) => map(vir_interp::js_round, true, a.negative()),
        (F64JsMin, Some(b)) | (F64JsMax, Some(b)) => {
            let pick = if op == F64JsMin { f64::min } else { f64::max };
            F64Range { lo: pick(a.lo, b.lo), hi: pick(a.hi, b.hi), nan: a.nan || b.nan, whole: a.whole && b.whole, neg_zero: a.neg_zero || b.neg_zero }.norm()
        }
        _ => any,
    }
}

fn down(i: &Option<BigInt>) -> f64 {
    i.as_ref().and_then(big_to_f64).unwrap_or(f64::NEG_INFINITY)
}
fn up(i: &Option<BigInt>) -> f64 {
    i.as_ref().and_then(big_to_f64).unwrap_or(f64::INFINITY)
}

pub fn of_op(op: Op, args: &[&Range], result: &Type) -> Range {
    use Op::*;
    match (args, result) {
        ([Range::F64(a), rest @ ..], Type::F64) => {
            let b = match rest {
                [Range::F64(b)] => Some(b),
                _ => None,
            };
            Range::F64(f64_op(op, a, b))
        }
        ([Range::Int(lo, hi)], Type::F64) => {
            // Rounding is monotonic, so rounding the ends is enough. An integer beyond every double has already failed.
            Range::F64(F64Range { lo: down(lo), hi: up(hi), nan: false, whole: true, neg_zero: false })
        }
        ([Range::F64(a)], Type::Int) => {
            let end = |x: f64| num_traits::FromPrimitive::from_f64(x);
            Range::Int(end(a.lo.ceil()), end(a.hi.floor()))
        }
        // Cut off at the point. What doesn't fit wraps around, and NaN and the infinities give 0.
        ([Range::F64(a)], Type::Bv { bits, signed }) => {
            let (min, max) = bv_bounds(*bits, *signed);
            let end = |x: f64| num_traits::FromPrimitive::from_f64(x.trunc());
            match (end(a.lo), end(a.hi)) {
                (Some(lo), Some(hi)) if !a.nan && min <= lo && hi <= max => Range::Int(Some(lo), Some(hi)),
                _ => full(result),
            }
        }
        ([Range::Int(lo, hi), rest @ ..], Type::Int | Type::Bv { .. }) => {
            let a = (lo.clone(), hi.clone());
            let b = match rest {
                [Range::Int(l, h)] => Some((l.clone(), h.clone())),
                _ => None,
            };
            let (lo, hi) = match op {
                BvToInt | BvCast => a,
                _ => int_op(op, &a, b.as_ref()),
            };
            match result {
                Type::Bv { bits, signed } => {
                    let (min, max) = bv_bounds(*bits, *signed);
                    match (lo, hi) {
                        (Some(lo), Some(hi)) if lo >= min && hi <= max => Range::Int(Some(lo), Some(hi)),
                        _ => full(result),
                    }
                }
                _ => Range::Int(lo, hi),
            }
        }
        _ => full(result),
    }
}

/// `Some(b)` if a comparison is decided by ranges alone.
pub fn decide(op: Op, a: &Range, b: &Range) -> Option<bool> {
    use Op::*;
    match (a, b) {
        (Range::Int(al, ah), Range::Int(bl, bh)) => {
            let lt = |x: &Option<BigInt>, y: &Option<BigInt>| x.as_ref().zip(y.as_ref()).is_some_and(|(x, y)| x < y);
            let le = |x: &Option<BigInt>, y: &Option<BigInt>| x.as_ref().zip(y.as_ref()).is_some_and(|(x, y)| x <= y);
            match op {
                IntLt | BvLt if lt(ah, bl) => Some(true),
                IntLt | BvLt if le(bh, al) => Some(false),
                IntLe | BvLe if le(ah, bl) => Some(true),
                IntLe | BvLe if lt(bh, al) => Some(false),
                IntEq | BvEq if lt(ah, bl) || lt(bh, al) => Some(false),
                _ => None,
            }
        }
        (Range::F64(a), Range::F64(b)) => {
            let ordered = !a.nan && !b.nan;
            match op {
                // A NaN makes every comparison false, so "false" needs no check.
                F64Lt if a.lo >= b.hi => Some(false),
                F64Le if a.lo > b.hi => Some(false),
                F64Eq | F64Same if a.hi < b.lo || b.hi < a.lo => (op == F64Eq || !(a.nan && b.nan)).then_some(false),
                F64Lt if ordered && a.hi < b.lo => Some(true),
                F64Le if ordered && a.hi <= b.lo => Some(true),
                _ => None,
            }
        }
        _ => None,
    }
}

pub fn decide_test(op: Op, a: &F64Range) -> Option<bool> {
    match op {
        Op::F64IsNan if !a.nan => Some(false),
        Op::F64IsFinite if !a.nan && a.finite() => Some(true),
        Op::F64IsWhole if !a.nan && a.finite() && a.whole => Some(true),
        _ => None,
    }
}

pub fn small(r: &Range, limit_bits: u32) -> bool {
    let limit: BigInt = BigInt::one() << limit_bits;
    match r {
        Range::Int(Some(lo), Some(hi)) => *lo >= -limit.clone() && *hi <= limit,
        Range::Int(..) => false,
        _ => true,
    }
}
