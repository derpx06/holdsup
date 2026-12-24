# Rust

Proven with [Kani](https://model-checking.github.io/kani/install-guide.html), which has to be installed. The names of proof files end with `_proof.rs`.

```rust
// src/price_proof.rs
use super::*;
use holdsup::{contract, vec};

contract!(apply_discount, {
    inputs: { price: 0..=1_000_000, off: 0..=100 },
    requires: { "it fits": off <= price }, // what callers promise
    may_panic: price == 0,
    ensures: |result| {
        "never negative": result >= 0,
        "never above the price": result <= price,
    },
});

contract!(total, {
    inputs: { prices: vec(0..=1000, 0..=4) }, // up to 4 items
    call: total(&prices),
    ensures: |result| { "never negative": result >= 0 },
});
```

The proof file belongs to the crate through one line in `src/lib.rs`. A normal build leaves it out:

```rust
#[cfg(feature = "holdsup")]
mod price_proof;
```

To reach private functions of `src/price.rs`, put it at the end of that file instead: `#[cfg(feature = "holdsup")] #[path = "price_proof.rs"] mod price_proof;`

- `Cargo.toml` needs `holdsup` twice: under `[dependencies]` with `optional = true`, and under `[dev-dependencies]`. Don't declare the feature
- The parts of a contract come in this order: `inputs`, `requires`, `may_panic`, `call`, `ensures`, `unwind`, `timeout`
- Ranges: `0..=100`, `any()`, `option(range)`, `vec(range, sizes)`, `array(range)`
- `may_panic` is the only place for panics that are fine. "never fails" covers all others, and overflow too, also where a release build would go on
- A second contract for the same function: `contract!(large = apply_discount, { ... })`
- A proof takes 5 to 20 seconds. If a loop needs more than 16 rounds, the answer is `BOUNDED`: raise `unwind`
- Code has to be in a library, not in `src/main.rs`
- Every rule gets the result itself, so the function runs once for each rule. It doesn't have to be `Clone`
- `UNKNOWN` for good reason: floats with `%`, `sqrt` or `powi`, `<` between two `bool`s, `{:?}` of text, `is_alphabetic` or `to_uppercase` with Rust 1.100 (use the ones with `ascii`), threads, files, `cfg(kani)`, unions, a struct whose last field is a `dyn Trait`, and code that looks at addresses in memory
- `sort`, `HashMap` and `BTreeMap` are usually too much for Kani, so it ends with `UNKNOWN`. Prove the code around them
- Every `contract!` has to be compiled, and in a `*_proof.rs`. One behind `#[cfg(...)]`, inside of `macro_rules!` or in another file is an `ERROR`
- `holdsup::check` proves the code that the tests are built with, so `cargo test --features fast` checks that feature. `holdsup check` checks what `cargo build` makes, with the default features
- "built from another version of" a file: Cargo missed a change because the file has an old date. `touch` it and run the tests again
- "a macro in `shop` reads a file": the same, for a file that only a macro knows. `touch src/lib.rs`
- "is other code when the whole workspace is built" or "in the build of these tests": something there switches on more features of a crate. Ask for the same ones under `[dependencies]`
- If `holdsup::check` gets a folder, a contract of this package outside of it is an `ERROR`, so name the folder that has all of them

```rust
// tests/contracts.rs: `cargo test` shows one test, whose message has every rule that didn't pass
#[test]
fn contracts() {
    holdsup::check("src", &[]);
}
```
