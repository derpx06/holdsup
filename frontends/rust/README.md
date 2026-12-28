# holdsup for Rust

Write down what a function promises. holdsup proves it for every input you allow, or shows you one that breaks it.
The proofs are done by [Kani](https://model-checking.github.io/kani/install-guide.html).

You need the `holdsup` command (`pip install holdsup`, `npm install -g holdsup`, or the
[releases](https://github.com/derpx06/holdsup/releases)) and Kani:

```sh
cargo install --locked kani-verifier --version 0.68.0 && cargo kani setup
cargo add --optional holdsup && cargo add --dev holdsup
```

```rust
// src/price_proof.rs
use super::*;
use holdsup::contract;

contract!(apply_discount, {
    inputs: { price: 0..=1_000_000, off: 0..=100 },
    ensures: |result| {
        "never above the price": result <= price,
    },
});
```

```rust
// At the end of the file that has `apply_discount`:
#[cfg(feature = "holdsup")]
mod price_proof;
```

`holdsup init` writes `tests/contracts.rs`, so that `cargo test` checks every contract. Kani doesn't run on Windows itself; use WSL.
