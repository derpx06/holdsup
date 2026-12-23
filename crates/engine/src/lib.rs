//! Turns contracts into verdicts.

pub mod check;
pub mod inputs;
pub mod relate;
pub mod report;
pub mod runner;
pub mod sym;

pub use check::{Options, check_module, test_program};
pub use report::{Report, Verdict};
