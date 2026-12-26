//! Turns contracts into verdicts.

pub mod check;
pub mod inputs;
pub mod relate;
pub mod report;
pub mod runner;
pub mod sym;
pub mod texts;

/// For threads that follow code, which can be nested deeply. Only what is used takes up memory.
pub const STACK: usize = 256 << 20;

pub use check::{Options, check_module, test_program};
pub use report::{Report, Verdict};
