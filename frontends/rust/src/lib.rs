//! Contracts for Rust: say what a function must do, and `holdsup check` proves it for every input or finds one that breaks it.
//!
//! ```text
//! // src/price_proof.rs
//! use super::*;
//! use holdsup::contract;
//!
//! contract!(apply_discount, {
//!     inputs: { price: 0..=1_000_000, off: 0..=100 },
//!     ensures: |result| {
//!         "never negative": result >= 0,
//!         "never above the price": result <= price,
//!     },
//! });
//! ```
//!
//! # Setting it up
//!
//! In `Cargo.toml`:
//!
//! ```toml
//! [dependencies]
//! holdsup = { version = "0.1", optional = true }
//!
//! [dev-dependencies]
//! holdsup = "0.1"
//! ```
//!
//! A test, so that `cargo test` checks the contracts too, see [`check`]:
//!
//! ```no_run
//! #[test]
//! fn contracts() {
//!     holdsup::check("src", &[]);
//! }
//! ```
//!
//! And one line next to the function, so that the proof file belongs to the crate. It is not compiled in a normal build:
//!
//! ```text
//! #[cfg(feature = "holdsup")] mod price_proof;                               // in src/lib.rs
//! #[cfg(feature = "holdsup")] #[path = "price_proof.rs"] mod price_proof;    // at the end of src/price.rs
//! ```
//!
//! The first form reaches everything that is `pub(crate)`. The second makes the proof a child of `price`, so `use super::*` also
//! reaches its private functions. The names of proof files end with `_proof.rs`.
//!
//! # The parts of a contract
//!
//! They come in this order. Only `inputs` and `ensures` are needed.
//!
//! | Part | What it says |
//! |---|---|
//! | `inputs: { price: 0..=100, ... }` | a range for every input, see [`Domain`] |
//! | `requires: { "name": condition, ... }` | what callers promise. Other inputs are not checked |
//! | `may_panic: condition` | the inputs for which the function may panic. Nothing is checked for them, not even the result if there is one |
//! | `call: total(&prices)` | how to call the function, if it isn't simply `name(price, ...)` |
//! | `ensures: \|result\| { "name": condition, ... }` | what the function promises. The inputs can be used too |
//! | `unwind: 20` | how many times to follow each loop and recursion. The default is 16 |
//! | `timeout: 120` | the time limit for the proof, in seconds. The default is 60 |
//!
//! Every rule gets fresh copies of the inputs. A second contract for the same function needs a name of its own:
//! `contract!(large_discount = apply_discount, { ... })`. Inside a contract, `super::` means the proof file itself.
//!
//! Each rule gets the result itself and not a copy, because a copy can be different. So the function runs once for each rule.
//!
//! # What it can't check
//!
//! The answer is `UNKNOWN`, never a proof, for code that uses threads, files, the clock, `catch_unwind`, inline assembly or other
//! languages. Kani calculates some things with floats wrong, so `%`, `sqrt`, `powi`, `sin` and the like are `UNKNOWN` too, and so is `<`
//! between two `bool`s.
//!
//! A proof also has to be about the code that runs. So the answer is `UNKNOWN` if the code is different for Kani (`cfg(kani)`, build
//! scripts, macros, dependencies), with the feature `holdsup`, in a build of the whole workspace or in a release build, other than for
//! `debug_assert!`. The same goes for code that does something that is different in Kani: it looks at addresses in memory, reads memory
//! as another type, uses the program's arguments, prints a type with a `Display` or `Debug` of its own, or has a `#[global_allocator]`.
//! And a proof file can't have an `impl`, because that can change the real code. `#[derive]` is fine.
//!
//! Every `contract!` in a proof file has to be compiled. One behind `#[cfg(...)]` or inside of `macro_rules!` is an error, because it
//! would not be checked.

mod check;
mod domain;
mod json;
mod runner;

pub use check::{check, Accept};
pub use domain::{any, array, option, vec, Any, Array, Basic, Domain, Opt, Ordered, VecOf};
pub use json::Json;
pub use runner::{again, fails, holds, serve, Contract, Reply, Text, TextOfDebug, TextOfValue};

/// Makes a rule see the inputs with the types that they have. Without this, `0..=100` could still be any integer type.
#[doc(hidden)]
pub fn typed<I, R, F: Fn(I) -> R>(_: &I, f: F) -> F {
    f
}

/// The same for a rule that takes the result with it.
#[doc(hidden)]
pub fn once<I, R, F: FnOnce(I) -> R>(_: &I, f: F) -> F {
    f
}

/// The larger of `-0.0` and `0.0` can be either of them. Kani only looks at one, and it isn't the one that processors return, so a
/// proof uses these instead.
#[cfg(kani)]
#[doc(hidden)]
pub mod zeros {
    macro_rules! either {
        ($($name:ident $t:ident $better:tt)*) => {$(
            pub fn $name(a: $t, b: $t) -> $t {
                if a.is_nan() || a == b && kani::any() {
                    b
                } else if b.is_nan() || a == b || a $better b {
                    a
                } else {
                    b
                }
            }
        )*};
    }
    either!(max64 f64 > min64 f64 < max32 f32 > min32 f32 <);
}

/// `pow` asks whether overflow is checked in this build, and Kani always answers that it isn't. All other functions that ask are refused,
/// see `asks_about_overflow` in crates/backend-kani.
#[cfg(kani)]
#[doc(hidden)]
pub mod powers {
    macro_rules! checked {
        ($($t:ident)*) => {$(
            pub fn $t(a: $t, n: u32) -> $t {
                a.strict_pow(n)
            }
        )*};
    }
    checked!(u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize);
}

/// Everything that is done with the list of inputs. It is passed on as one piece, because `$( )` can't repeat it inside of a
/// repetition of something else.
#[doc(hidden)]
#[macro_export]
macro_rules! __inputs {
    (ranges { $($x:ident : $d:expr),* $(,)? }) => { ($($d,)*) };
    (any { $($x:ident : $d:expr),* $(,)? } $ranges:ident) => {{
        let ($($x,)*) = &$ranges;
        ($($crate::Domain::any($x),)*)
    }};
    (parse { $($x:ident : $d:expr),* $(,)? } $ranges:ident $json:ident) => {{
        let ($($x,)*) = &$ranges;
        ($($crate::Domain::parse($x, $json.get(stringify!($x))).ok_or(concat!("bad input: ", stringify!($x)))?,)*)
    }};
    (describe { $($x:ident : $d:expr),* $(,)? } $ranges:ident) => {{
        let ($($x,)*) = &$ranges;
        vec![$((stringify!($x), $crate::Domain::json($x))),*]
    }};
    (closure { $($x:ident : $d:expr),* $(,)? } $body:expr) => { |($($x,)*)| $body };
    (call { $($x:ident : $d:expr),* $(,)? } $f:expr, $call:expr) => { |($($x,)*)| $call };
    (call { $($x:ident : $d:expr),* $(,)? } $f:expr,) => { |($($x,)*)| $f($($x),*) };
}

/// States what a function must do. The [crate] documentation explains the parts.
#[cfg(kani)]
#[macro_export]
macro_rules! contract {
    ($f:ident, { $($parts:tt)* }) => { $crate::contract!($f = $f, { $($parts)* }); };
    ($name:ident = $f:expr, {
        inputs: $inputs:tt,
        $(requires: { $($rn:literal : $r:expr),* $(,)? },)?
        $(may_panic: $p:expr,)?
        $(call: $call:expr,)?
        ensures: |$result:ident| { $($en:literal : $e:expr),* $(,)? }
        $(, unwind: $u:expr)?
        $(, timeout: $t:expr)?
        $(,)?
    }) => {
        #[allow(unused, clippy::all)]
        mod $name {
            use super::*;

            // crates/backend-kani reads the texts that start with `holdsup|`.
            #[::kani::proof]
            #[kanitool::stub(f64::max, holdsup::zeros::max64)]
            #[kanitool::stub(f64::min, holdsup::zeros::min64)]
            #[kanitool::stub(f32::max, holdsup::zeros::max32)]
            #[kanitool::stub(f32::min, holdsup::zeros::min32)]
            #[kanitool::stub(u8::pow, holdsup::powers::u8)]
            #[kanitool::stub(u16::pow, holdsup::powers::u16)]
            #[kanitool::stub(u32::pow, holdsup::powers::u32)]
            #[kanitool::stub(u64::pow, holdsup::powers::u64)]
            #[kanitool::stub(u128::pow, holdsup::powers::u128)]
            #[kanitool::stub(usize::pow, holdsup::powers::usize)]
            #[kanitool::stub(i8::pow, holdsup::powers::i8)]
            #[kanitool::stub(i16::pow, holdsup::powers::i16)]
            #[kanitool::stub(i32::pow, holdsup::powers::i32)]
            #[kanitool::stub(i64::pow, holdsup::powers::i64)]
            #[kanitool::stub(i128::pow, holdsup::powers::i128)]
            #[kanitool::stub(isize::pow, holdsup::powers::isize)]
            fn proof() {
                let ranges = $crate::__inputs!(ranges $inputs);
                let inputs = $crate::__inputs!(any $inputs ranges);
                let call = $crate::typed(&inputs, $crate::__inputs!(call $inputs $f, $($call)?));
                $($(::kani::assume($crate::typed(&inputs, $crate::__inputs!(closure $inputs $r))(inputs.clone()));)*)?
                $(::kani::assume(!$crate::typed(&inputs, $crate::__inputs!(closure $inputs $p))(inputs.clone()));)?
                let which: usize = ::kani::any();
                ::kani::cover(true, "holdsup|call");
                let result = call(inputs.clone());
                // One rule in each run, because a rule that fails ends the run and would hide the others.
                let mut rule = 0;
                $(
                    if which == rule {
                        let ok: bool = $crate::once(&inputs, $crate::__inputs!(closure $inputs {
                            let $result = result;
                            $e
                        }))(inputs.clone());
                        ::kani::cover(true, concat!("holdsup|reach|", $en));
                        ::kani::assert(ok, concat!("holdsup|rule|", $en));
                        return;
                    }
                    rule += 1;
                )*
            }
        }
    };
    ($($wrong:tt)*) => { $crate::__wrong!(); };
}

/// States what a function must do. The [crate] documentation explains the parts.
#[cfg(not(kani))]
#[macro_export]
macro_rules! contract {
    ($f:ident, { $($parts:tt)* }) => { $crate::contract!($f = $f, { $($parts)* }); };
    ($name:ident = $f:expr, {
        inputs: $inputs:tt,
        $(requires: { $($rn:literal : $r:expr),* $(,)? },)?
        $(may_panic: $p:expr,)?
        $(call: $call:expr,)?
        ensures: |$result:ident| { $($en:literal : $e:expr),* $(,)? }
        $(, unwind: $u:expr)?
        $(, timeout: $t:expr)?
        $(,)?
    }) => {
        #[allow(unused, clippy::all)]
        mod $name {
            use super::*;

            // crates/backend-kani finds the contracts of a crate by these names.
            #[unsafe(export_name = concat!("holdsup!", module_path!(), "!"))]
            pub fn holdsup() -> $crate::Contract {
                let (mut unwind, mut timeout) = (16u32, 60u32);
                $(unwind = $u;)?
                $(timeout = $t;)?
                $crate::Contract {
                    name: stringify!($name),
                    path: module_path!(),
                    file: file!(),
                    line: line!(),
                    requires: vec![$($(($rn, stringify!($r))),*)?],
                    ensures: vec![$(($en, stringify!($e))),*],
                    may_panic: [$(stringify!($p))?].first().copied(),
                    unwind,
                    timeout,
                    // The ranges get their types from the call of the function, so describing them belongs here too.
                    run: |json| {
                        let ranges = $crate::__inputs!(ranges $inputs);
                        let Some(json) = json else {
                            return Ok($crate::Reply::Inputs($crate::__inputs!(describe $inputs ranges)));
                        };
                        let inputs = $crate::__inputs!(parse $inputs ranges json);
                        let call = $crate::typed(&inputs, $crate::__inputs!(call $inputs $f, $($call)?));
                        $($(
                            if !$crate::holds($rn, || $crate::typed(&inputs, $crate::__inputs!(closure $inputs $r))(inputs.clone()))? {
                                return Ok($crate::Reply::NotAllowed);
                            }
                        )*)?
                        $(
                            if $crate::holds("may_panic", || $crate::typed(&inputs, $crate::__inputs!(closure $inputs $p))(inputs.clone()))? {
                                return Ok($crate::Reply::NotAllowed);
                            }
                        )?
                        use $crate::{TextOfDebug, TextOfValue};
                        let run = || {
                            let result = $crate::fails(|| call(inputs.clone()))?;
                            let returned = (&$crate::Text(&result)).json();
                            Ok::<_, String>((result, returned))
                        };
                        let (mut first, returned) = match run() {
                            Ok((r, text)) => (Some(r), text),
                            Err(how) => return Ok($crate::Reply::Panicked(how)),
                        };
                        let mut rules: Vec<(&str, bool)> = vec![];
                        $(
                            let result = match first.take() {
                                Some(r) => r,
                                None => $crate::again(run(), &returned)?,
                            };
                            rules.push(($en, $crate::fails(|| -> bool {
                                $crate::once(&inputs, $crate::__inputs!(closure $inputs {
                                    let $result = result;
                                    $e
                                }))(inputs.clone())
                            }) == Ok(true)));
                        )*
                        Ok($crate::Reply::Returned { returned, rules })
                    },
                }
            }
        }
    };
    ($($wrong:tt)*) => { $crate::__wrong!(); };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __wrong {
    () => {
        compile_error!("a contract is `contract!(function, { ... })` with these parts in this order: inputs: { x: range }, requires: { \"name\": condition }, may_panic: condition, call: function(&x), ensures: |result| { \"name\": condition }, unwind: 16, timeout: 60. Only `inputs` and `ensures` are needed");
    };
}
