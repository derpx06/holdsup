//! Terms, two ways of putting them to a solver, and the solver process.
//!
//! * [`arith`] uses integers and reals. Rounded results are only bounded, so it can prove a claim, but its counterexamples
//!   may not be real.
//! * [`bits`] uses bit-vectors and IEEE-754 floats. It is exact, and often slow.
//!
//! `unsat` from either one is a proof. Every counterexample is confirmed by the caller.

pub mod arith;
pub mod bits;
pub mod known;
mod range;
pub mod solve;
mod term;

pub use range::{F64Range, Range};
pub use term::{Node, Pool, T};

use vir_interp::Value;

/// A script, and how to read the inputs back from the solver's model.
pub struct Script {
    pub text: String,
    /// Each symbol, how to read it, and the solver terms to ask for.
    pub(crate) reads: Vec<(String, Read, Vec<String>)>,
}

#[derive(Clone, Debug)]
pub(crate) enum Read {
    Bool,
    Int,
    /// Flags for NaN, +infinity, -infinity and `-0`, then the value.
    Real,
    Fp,
    /// A signed bit-vector of this width that holds a whole double.
    WholeBv(u32),
    /// A signed 64-bit vector that holds an `int`.
    IntBv,
    /// A fixed-width integer of this width.
    Bv,
    /// The value of a fixed-width integer of this width.
    BvAsInt(u32),
}

pub type Model = Vec<(String, Value)>;
