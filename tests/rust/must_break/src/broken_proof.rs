use super::*;
use holdsup::{any, array, contract, option, vec};

contract!(add, { inputs: { a: 0..=0x8000_0000, b: 0..=0x8000_0000 }, ensures: |_r| {} });

contract!(needle, { inputs: { x: any() }, ensures: |r| { "not zero": r != 0, "ok: at most one": r <= 1 } });

contract!(hidden_panic, { inputs: { a: any(), b: any() }, ensures: |_r| {} });

contract!(divide, { inputs: { a: any(), b: any() }, requires: { "not by zero": b != 0 }, ensures: |_r| {} });

contract!(by_zero = divide, { inputs: { a: 0..=9, b: 0..=9 }, may_panic: b == 1, ensures: |_r| {} });

contract!(absolute, { inputs: { x: any() }, ensures: |_r| {} });

contract!(shift, { inputs: { x: any(), n: 0..=32 }, ensures: |_r| {} });

contract!(midpoint, { inputs: { a: 0..=i32::MAX, b: 0..=i32::MAX }, ensures: |_r| {} });

contract!(remainder, { inputs: { a: any() }, ensures: |r| { "not negative": r >= 0, "ok: small": r.abs() < 3 } });

contract!(cut, { inputs: { x: 0..=256 }, ensures: |r| { "same": r as u32 == x } });

contract!(sign, { inputs: { x: any() }, ensures: |r| { "same": r as i64 == x as i64 } });

contract!(whole, { inputs: { x: any() }, ensures: |r| { "close": (r as f64 - x).abs() < 1.0, "ok: zero": x != 0.5 || r == 0 } });

contract!(back_and_forth, { inputs: { a: -1e9..=1e9, b: -1e9..=1e9 }, ensures: |r| { "same": r == a } });

contract!(larger, {
    inputs: { a: any(), b: any() },
    ensures: |r| { "at least a": a.is_nan() || r >= a, "ok: one of them": r.to_bits() == a.to_bits() || r.to_bits() == b.to_bits() },
});

contract!(thirds, { inputs: { x: 0.0..=1e6 }, ensures: |r| { "same": r == x } });

contract!(head, {
    inputs: { xs: vec(any(), 0..=4), n: 0..=4 },
    requires: { "inside": n <= xs.len() },
    call: head(&xs, n),
    ensures: |_r| {},
});

contract!(last, { inputs: { xs: vec(any(), 0..=4) }, call: last(&xs), ensures: |_r| {} });

contract!(first_even, { inputs: { xs: vec(any(), 1..=3) }, call: first_even(&xs), ensures: |_r| {} });

contract!(total, { inputs: { xs: vec(any(), 0..=3) }, call: total(&xs), ensures: |_r| {} });

contract!(largest, {
    inputs: { xs: vec(any(), 1..=3) },
    call: largest(&xs),
    ensures: |r| { "one of them": xs.iter().any(|x| *x == r), "ok: not less than any": xs.iter().all(|x| r >= *x) },
});

contract!(forever, { inputs: { x: any() }, ensures: |_r| {} });

contract!(color, { inputs: { n: 0..=2 }, ensures: |_r| {} });

contract!(pair, { inputs: { xs: array(any()), extra: option((any(), any())) }, ensures: |_r| {} });

contract!(wide, { inputs: { x: any() }, ensures: |r| { "same": r as i128 == x } });

// A rule that fails itself is not kept.
contract!(rule_panics = cut, { inputs: { x: 0..=300 }, ensures: |r| { "has a share": 100 / r > 0 } });
