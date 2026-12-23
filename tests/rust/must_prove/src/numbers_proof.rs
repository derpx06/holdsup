use super::*;
use holdsup::{any, contract};

contract!(midpoint, {
    inputs: { a: any(), b: any() },
    requires: { "in order": a <= b },
    ensures: |m| { "between": a <= m && m <= b, "in the middle": (m - a).abs_diff(b - m) <= 1 },
});

contract!(distance, {
    inputs: { a: any(), b: any() },
    ensures: |d| { "zero only for equal": (d == 0) == (a == b), "exact": d as i64 == (a as i64 - b as i64).abs() },
});

// Overflow that is asked for is no mistake.
contract!(hash, {
    inputs: { a: any(), b: any() },
    ensures: |h| { "the low half": h as u64 == (a as u64 * 31 + b as u64) % (1 << 32) },
});

contract!(divide, {
    inputs: { a: any(), b: any() },
    ensures: |q| {
        "nothing where it makes no sense": q.is_none() == (b == 0 || (a == i32::MIN && b == -1)),
        "rounds to zero": b != 2 || q == Some(if a < 0 && a % 2 != 0 { (a + 1) / 2 } else { a / 2 }),
    },
});

contract!(shift, {
    inputs: { x: any(), n: any() },
    ensures: |r| { "nothing is left": n < 32 || r == 0, "no shift": n != 0 || r == x, "one": n != 1 || r == x.wrapping_add(x) },
});

// `as` stops at the ends, and NaN is 0.
contract!(to_byte, {
    inputs: { x: any() },
    ensures: |b| {
        "NaN": !x.is_nan() || b == 0,
        "too large": !(x >= 255.0) || b == 255,
        "too small": !(x < 1.0) || b == 0,
        "rounds down": !(1.0..255.0).contains(&x) || (b as f64 <= x && x < b as f64 + 1.0),
    },
});

contract!(larger, {
    inputs: { a: any(), b: any() },
    ensures: |r| { "NaN only from two": r.is_nan() == (a.is_nan() && b.is_nan()), "one of them": r.is_nan() || r == a || r == b },
});

contract!(half, {
    inputs: { x: -1e6..=1e6 },
    ensures: |r| { "not further from zero": r.abs() <= x.abs(), "comes back": r + r == x || x.abs() < 1e-300 },
});

contract!(product, {
    inputs: { a: any(), b: -1000..=1000 },
    ensures: |r| { "same sign": (r > 0) == ((a > 0 && b > 0) || (a < 0 && b < 0)) },
});

contract!(pages, {
    inputs: { items: 0..=10_000, per_page: 0..=100 },
    may_panic: per_page == 0,
    ensures: |r| { "enough": r * per_page >= items, "not one too many": r == 0 || (r - 1) * per_page < items },
});

contract!(weekday, {
    inputs: { day: any() },
    ensures: |r| { "in a week": (0..7).contains(&r) },
});

contract!(low_byte, {
    inputs: { x: any() },
    ensures: |r| { "same bits": r as u128 == x & 0xff },
});

contract!(to_unsigned, {
    inputs: { x: any() },
    ensures: |r| { "keeps the sign bits": x >= 0 || r > u32::MAX - 128, "and back": r as i8 == x },
});

// Exactly as many rounds as the limit allows.
contract!(ones, {
    inputs: { x: any() },
    ensures: |n| { "at most all": n <= 32, "none": (n == 0) == (x == 0) },
    unwind: 32,
});

contract!(factorial, {
    inputs: { n: 0..=12 },
    ensures: |r| { "at least one": r >= 1, "grows": r >= n },
});

contract!(negate, {
    inputs: { on: any(), x: -5..=isize::MAX },
    ensures: |r| { "same size": r.unsigned_abs() == x.unsigned_abs() },
});

contract!(wait, {
    inputs: { x: 0..=1000 },
    ensures: |r| { "the next one": r == x + 1 },
});

contract!(from_zero, {
    inputs: { x: any() },
    ensures: |r| { "not below zero": r >= 0.0, "keeps the rest": !(x > 0.0) || r == x },
});
