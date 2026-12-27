use super::*;
use holdsup::{contract, vec};

// BROKEN: a discount can be larger than the price.
contract!(apply_discount, {
    inputs: { price: 0..=1_000_000, off: 0..=1_000_000 },
    ensures: |result| {
        "never negative": result >= 0,
        "never above the price": result <= price,
    },
});

// PROVEN
contract!(apply_discount_fixed, {
    inputs: { price: 0..=1_000_000, off: 0..=1_000_000 },
    ensures: |result| {
        "never negative": result >= 0,
        "never above the price": result <= price,
    },
});

// VACUOUS: no input can satisfy both.
contract!(contradiction = apply_discount, {
    inputs: { price: 0..=100, off: 0..=100 },
    requires: {
        "the price is above the discount": price > off,
        "the discount is above the price": off > price,
    },
    ensures: |result| { "never negative": result >= 0 },
});

// PROVEN, for lists of up to 8 prices. It takes Kani a while, on a slow computer longer than the minute that a contract gets by default.
contract!(total, {
    inputs: { prices: vec(0..=1000, 0..=8) },
    call: total(&prices),
    ensures: |result| {
        "never negative": result >= 0,
        "nothing costs nothing": !prices.is_empty() || result == 0,
    },
    timeout: 300,
});

// BOUNDED: it can take 1000 payments, but only 8 rounds of the loop are followed.
contract!(payments, {
    inputs: { price: 0..=1000, each: 1..=100 },
    ensures: |result| { "enough": result * each >= price },
    unwind: 8,
});
