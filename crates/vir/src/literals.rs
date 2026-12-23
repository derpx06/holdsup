//! The numbers that a program compares and calculates with. Inputs near them often take a path of their own.

use crate::{Expr, ExprKind, Module, Stmt, StmtKind, bv_value};
use num_bigint::BigInt;

#[derive(Clone, Debug, PartialEq)]
pub enum Number {
    Whole(BigInt),
    Float(f64),
}

/// Those in the functions `roots` and in everything that they call. Each number once, in the order in which they are written.
pub fn literals(m: &Module, roots: &[usize]) -> Vec<Number> {
    let mut w = Walk { m, seen: vec![false; m.functions.len()], out: vec![] };
    roots.iter().for_each(|&f| w.function(f));
    w.out
}

struct Walk<'a> {
    m: &'a Module,
    seen: Vec<bool>,
    out: Vec<Number>,
}

impl Walk<'_> {
    fn function(&mut self, f: usize) {
        if !std::mem::replace(&mut self.seen[f], true) {
            let m = self.m;
            self.block(&m.functions[f].body);
        }
    }

    fn add(&mut self, n: Number) {
        if !self.out.contains(&n) {
            self.out.push(n);
        }
    }

    fn block(&mut self, b: &[Stmt]) {
        for s in b {
            match &s.kind {
                StmtKind::Set(_, e) | StmtKind::Push(_, e) | StmtKind::SetField(_, _, e) | StmtKind::Return(e) | StmtKind::Assert(e, _) | StmtKind::Eval(e) => self.expr(e),
                StmtKind::SetIndex(_, i, e) => [i, e].into_iter().for_each(|e| self.expr(e)),
                StmtKind::If(c, a, b) => {
                    self.expr(c);
                    self.block(a);
                    self.block(b);
                }
                StmtKind::While { cond, body, step } => {
                    self.expr(cond);
                    self.block(body);
                    self.block(step);
                }
                StmtKind::Break | StmtKind::Continue | StmtKind::Fail(..) | StmtKind::Gap(_) => {}
            }
        }
    }

    fn expr(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Int(i) => self.add(Number::Whole(i.clone())),
            ExprKind::F64(b) => self.add(Number::Float(f64::from_bits(*b))),
            ExprKind::Bv(b) => {
                let crate::Type::Bv { bits, signed } = e.ty else { unreachable!("type-checked") };
                self.add(Number::Whole(bv_value(*b, bits, signed).into()));
            }
            ExprKind::Call(f, xs) => {
                xs.iter().for_each(|x| self.expr(x));
                self.function(*f);
            }
            ExprKind::Op(_, xs) | ExprKind::Record(xs) | ExprKind::Array(xs) => xs.iter().for_each(|x| self.expr(x)),
            ExprKind::And(a, b) | ExprKind::Or(a, b) | ExprKind::Index(a, b) | ExprKind::Let(_, a, b) => [a, b].into_iter().for_each(|x| self.expr(x)),
            ExprKind::Cond(a, b, c) => [a, b, c].into_iter().for_each(|x| self.expr(x)),
            ExprKind::Field(_, x) | ExprKind::Len(x) | ExprKind::Some(x) | ExprKind::IsSome(x) | ExprKind::Unwrap(x) | ExprKind::Variant(_, x) | ExprKind::Is(_, x) | ExprKind::As(_, x) => self.expr(x),
            ExprKind::Bool(_) | ExprKind::Unit | ExprKind::Var(_) | ExprKind::None | ExprKind::Gap(_) => {}
        }
    }
}
