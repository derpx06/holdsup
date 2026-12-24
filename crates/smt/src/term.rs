//! A pool of shared terms that simplifies as it builds.

use crate::range::{self, Range};
use num_bigint::BigInt;
use std::collections::HashMap;
use vir::{Op, Type, bv_value, mask};
use vir_interp::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct T(pub(crate) u32);

/// Terms have the scalar VIR types only.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Node {
    Bool(bool),
    Int(BigInt),
    /// NaN is always stored with the same bits.
    F64(u64),
    Bv(u64),
    Sym(String),
    Not(T),
    And(Vec<T>),
    Or(Vec<T>),
    Ite(T, T, T),
    /// The same value. For doubles, NaN is the same as NaN and `-0` differs from `0`.
    Same(T, T),
    /// Total: the caller has ruled out operands for which VIR says the operator fails.
    Op(Op, Vec<T>),
}

#[derive(Default)]
pub struct Pool {
    nodes: Vec<(Node, Type, Range)>,
    index: HashMap<(Node, Type), T>,
}

impl Pool {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn node(&self, t: T) -> &Node {
        &self.nodes[t.0 as usize].0
    }
    pub fn ty(&self, t: T) -> &Type {
        &self.nodes[t.0 as usize].1
    }
    pub fn range(&self, t: T) -> &Range {
        &self.nodes[t.0 as usize].2
    }
    pub fn len(&self) -> usize {
        self.nodes.len()
    }
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    fn add(&mut self, n: Node, ty: Type, r: Range) -> T {
        if let Some(t) = self.index.get(&(n.clone(), ty.clone())) {
            return *t;
        }
        let t = T(self.nodes.len() as u32);
        self.index.insert((n.clone(), ty.clone()), t);
        self.nodes.push((n, ty, r));
        t
    }

    /// An unknown value. The solver is told that it lies in `r`.
    pub fn sym(&mut self, name: &str, ty: Type, r: Range) -> T {
        self.add(Node::Sym(name.to_owned()), ty, r)
    }
    pub fn bool(&mut self, b: bool) -> T {
        self.add(Node::Bool(b), Type::Bool, Range::Bool)
    }
    pub fn int(&mut self, i: impl Into<BigInt>) -> T {
        let i = i.into();
        self.add(Node::Int(i.clone()), Type::Int, Range::Int(Some(i.clone()), Some(i)))
    }
    pub fn f64(&mut self, x: f64) -> T {
        let bits = if x.is_nan() { f64::NAN.to_bits() & !(1 << 63) } else { x.to_bits() };
        let r = if x.is_nan() {
            // No value that isn't NaN: an empty interval would be more exact, but nothing depends on it.
            range::F64Range { neg_zero: false, whole: false, ..range::F64Range::ANY }
        } else {
            range::F64Range { lo: x + 0.0, hi: x + 0.0, nan: false, whole: x.is_finite() && x.fract() == 0.0, neg_zero: x == 0.0 && x.is_sign_negative() }
        };
        self.add(Node::F64(bits), Type::F64, Range::F64(r))
    }
    pub fn bv(&mut self, v: u64, bits: u32, signed: bool) -> T {
        let n = BigInt::from(bv_value(v, bits, signed));
        self.add(Node::Bv(mask(v, bits)), Type::Bv { bits, signed }, Range::Int(Some(n.clone()), Some(n)))
    }

    pub fn constant(&mut self, v: &Value, ty: &Type) -> T {
        match (v, ty) {
            (Value::Bool(b), _) => self.bool(*b),
            (Value::Int(i), _) => self.int(i.clone()),
            (Value::F64(x), _) => self.f64(*x),
            (Value::Bv(b), Type::Bv { bits, signed }) => self.bv(*b, *bits, *signed),
            _ => unreachable!("only scalars are terms"),
        }
    }

    pub fn as_const(&self, t: T) -> Option<Value> {
        Some(match self.node(t) {
            Node::Bool(b) => Value::Bool(*b),
            Node::Int(i) => Value::Int(i.clone()),
            Node::F64(b) => Value::F64(f64::from_bits(*b)),
            Node::Bv(b) => Value::Bv(*b),
            _ => return None,
        })
    }
    pub fn as_bool(&self, t: T) -> Option<bool> {
        match self.node(t) {
            Node::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn not(&mut self, a: T) -> T {
        match *self.node(a) {
            Node::Bool(b) => self.bool(!b),
            Node::Not(x) => x,
            _ => self.add(Node::Not(a), Type::Bool, Range::Bool),
        }
    }

    fn junction(&mut self, xs: &[T], is_and: bool) -> T {
        let mut out: Vec<T> = Vec::new();
        for &x in xs {
            match self.node(x) {
                Node::Bool(b) if *b == is_and => {}
                Node::Bool(_) => return self.bool(!is_and),
                Node::And(ys) if is_and => out.extend(ys),
                Node::Or(ys) if !is_and => out.extend(ys),
                _ => out.push(x),
            }
        }
        out.sort();
        out.dedup();
        for &x in &out {
            if let Node::Not(y) = self.node(x)
                && out.binary_search(y).is_ok()
            {
                return self.bool(!is_and);
            }
        }
        match out.as_slice() {
            [] => self.bool(is_and),
            [x] => *x,
            _ => self.add(if is_and { Node::And(out) } else { Node::Or(out) }, Type::Bool, Range::Bool),
        }
    }
    pub fn and(&mut self, xs: &[T]) -> T {
        self.junction(xs, true)
    }
    pub fn or(&mut self, xs: &[T]) -> T {
        self.junction(xs, false)
    }

    pub fn ite(&mut self, c: T, a: T, b: T) -> T {
        debug_assert_eq!(self.ty(a), self.ty(b));
        if a == b {
            return a;
        }
        if let Some(c) = self.as_bool(c) {
            return if c { a } else { b };
        }
        if let Node::Not(c) = *self.node(c) {
            return self.ite(c, b, a);
        }
        if *self.ty(a) == Type::Bool {
            let nc = self.not(c);
            let (x, y) = (self.or(&[nc, a]), self.or(&[c, b]));
            return self.and(&[x, y]);
        }
        let a = match *self.node(a) {
            Node::Ite(d, x, _) if d == c => x,
            _ => a,
        };
        let b = match *self.node(b) {
            Node::Ite(d, _, y) if d == c => y,
            _ => b,
        };
        if a == b {
            return a;
        }
        let r = range::join(self.range(a), self.range(b));
        self.add(Node::Ite(c, a, b), self.ty(a).clone(), r)
    }

    pub fn same(&mut self, a: T, b: T) -> T {
        if a == b {
            return self.bool(true);
        }
        if let (Some(x), Some(y)) = (self.as_const(a), self.as_const(b)) {
            return self.bool(x == y);
        }
        if *self.ty(a) == Type::Bool {
            for (x, y) in [(a, b), (b, a)] {
                if let Some(c) = self.as_bool(x) {
                    return if c { y } else { self.not(y) };
                }
            }
        }
        let op = if *self.ty(a) == Type::F64 { Op::F64Same } else { Op::IntEq };
        if let Some(d) = range::decide(op, self.range(a), self.range(b)) {
            return self.bool(d);
        }
        let (a, b) = if a < b { (a, b) } else { (b, a) };
        self.add(Node::Same(a, b), Type::Bool, Range::Bool)
    }

    pub fn op(&mut self, op: Op, args: &[T], result: &Type) -> T {
        use Op::*;
        match op {
            BoolNot => return self.not(args[0]),
            BoolEq | IntEq | BvEq | F64Same => return self.same(args[0], args[1]),
            BvToInt | BvCast if self.ty(args[0]) == result => return args[0],
            _ => {}
        }
        let operand = self.ty(args[0]).clone();
        let consts: Option<Vec<Value>> = args.iter().map(|&a| self.as_const(a)).collect();
        if let Some(vals) = consts.filter(|vals| !vir_interp::too_long(op, vals))
            && let Ok(v) = vir_interp::apply_op(op, &operand, result, vals)
        {
            return self.constant(&v, result);
        }
        // A choice between constants, as loop counters often are, is worked out branch by branch.
        for (i, &a) in args.iter().enumerate() {
            if let Node::Ite(c, x, y) = *self.node(a)
                && self.as_const(x).is_some()
                && self.as_const(y).is_some()
                && args.iter().enumerate().all(|(j, &b)| i == j || self.as_const(b).is_some())
            {
                let with = |t: T| args.iter().enumerate().map(|(j, &b)| if i == j { t } else { b }).collect::<Vec<_>>();
                let (xs, ys) = (with(x), with(y));
                let (x, y) = (self.op(op, &xs, result), self.op(op, &ys, result));
                return self.ite(c, x, y);
            }
        }
        if let [a, b] = *args {
            if matches!(op, F64Eq | F64Lt | F64Le) {
                // These don't tell the two zeros apart.
                let (x, y) = (self.without_zero(a), self.without_zero(b));
                if (x, y) != (a, b) {
                    return self.op(op, &[x, y], result);
                }
            }
            if let Some(d) = range::decide(op, self.range(a), self.range(b)) {
                return self.bool(d);
            }
            if let Some(t) = self.identity(op, a, b, result) {
                return t;
            }
        } else if let Range::F64(r) = self.range(args[0]) {
            if let Some(d) = range::decide_test(op, r) {
                return self.bool(d);
            }
            if matches!(op, F64Floor | F64Ceil | F64Trunc | F64JsRound) && r.whole {
                return args[0];
            }
        }
        let ranges: Vec<&Range> = args.iter().map(|&a| self.range(a)).collect();
        let r = range::of_op(op, &ranges, result);
        self.add(Node::Op(op, args.to_vec()), result.clone(), r)
    }

    /// `x + 0`, which is `x`, except that `-0` becomes `0`.
    fn plus_zero(&mut self, x: T) -> T {
        if matches!(self.range(x), Range::F64(r) if !r.neg_zero) {
            return x;
        }
        let zero = self.f64(0.0);
        let is_zero = self.op(Op::F64Eq, &[x, zero], &Type::Bool);
        self.ite(is_zero, zero, x)
    }
    /// The `x` of [`Self::plus_zero`].
    fn without_zero(&self, t: T) -> T {
        if let Node::Ite(c, zero, x) = *self.node(t)
            && matches!(self.node(zero), Node::F64(0))
            && matches!(self.node(c), Node::Op(Op::F64Eq, xs) if xs.contains(&x) && xs.contains(&zero))
        {
            return x;
        }
        t
    }

    /// Identities that hold for every operand.
    fn identity(&mut self, op: Op, a: T, b: T, result: &Type) -> Option<T> {
        use Op::*;
        let zero = |t: T| match self.as_const(t) {
            Some(Value::Int(i)) => i == BigInt::from(0),
            Some(Value::Bv(b)) => b == 0,
            _ => false,
        };
        let one = |t: T| match self.as_const(t) {
            Some(Value::Int(i)) => i == BigInt::from(1),
            Some(Value::Bv(b)) => b == 1,
            // `x * 1` is `x` for every double, since all NaNs are one value.
            Some(Value::F64(x)) => x == 1.0,
            _ => false,
        };
        // `x + -0` and `x - 0` are `x` for every double.
        let float = |t: T| match self.as_const(t) {
            Some(Value::F64(x)) if x == 0.0 => Some(x.is_sign_negative()),
            _ => None,
        };
        match (op, float(a), float(b)) {
            (F64Add, _, Some(true)) | (F64Sub, _, Some(false)) => return Some(a),
            (F64Add, Some(true), _) => return Some(b),
            (F64Add, _, Some(false)) | (F64Sub, _, Some(true)) => return Some(self.plus_zero(a)),
            (F64Add, Some(false), _) => return Some(self.plus_zero(b)),
            _ => {}
        }
        match op {
            IntAdd | BvAdd | BvOr | BvXor if zero(a) => Some(b),
            IntAdd | IntSub | BvAdd | BvSub | BvOr | BvXor | BvShl | BvShr if zero(b) => Some(a),
            IntMul | BvMul | F64Mul if one(a) => Some(b),
            IntMul | BvMul | F64Mul | F64Div if one(b) => Some(a),
            IntLe | BvLe if a == b => Some(self.bool(true)),
            IntLt | BvLt | F64Lt if a == b => Some(self.bool(false)),
            BvAnd if zero(a) || zero(b) => {
                let Type::Bv { bits, signed } = *result else { return None };
                Some(self.bv(0, bits, signed))
            }
            _ => None,
        }
    }

    /// Every term that `roots` depend on, operands before users.
    pub fn reachable(&self, roots: &[T]) -> Vec<T> {
        let mut seen = vec![false; self.nodes.len()];
        let mut todo: Vec<T> = roots.to_vec();
        while let Some(t) = todo.pop() {
            if std::mem::replace(&mut seen[t.0 as usize], true) {
                continue;
            }
            match self.node(t) {
                Node::Not(a) => todo.push(*a),
                Node::And(xs) | Node::Or(xs) | Node::Op(_, xs) => todo.extend(xs),
                Node::Ite(a, b, c) => todo.extend([*a, *b, *c]),
                Node::Same(a, b) => todo.extend([*a, *b]),
                _ => {}
            }
        }
        // Operands are always created first, so index order is dependency order.
        (0..self.nodes.len() as u32).filter(|&i| seen[i as usize]).map(T).collect()
    }
}
