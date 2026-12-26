use crate::lists::*;
use holdsup::{any, array, contract, option, vec};

contract!(last, {
    inputs: { xs: vec(any(), 0..=4) },
    call: last(&xs),
    ensures: |r| { "nothing from nothing": r.is_none() == xs.is_empty(), "the last": xs.is_empty() || r == Some(xs[xs.len() - 1]) },
});

contract!(find, {
    inputs: { xs: vec(any(), 0..=4), x: any() },
    requires: { "sorted": xs.windows(2).all(|w| w[0] <= w[1]) },
    call: find(&xs, x),
    ensures: |r| { "right": r.is_none_or(|i| xs[i] == x), "complete": r.is_some() == xs.iter().any(|y| *y == x) },
    timeout: 240, // for slow Macs
});

contract!(reverse, {
    inputs: { xs: array(any()) },
    ensures: |r| { "ends change places": r[0] == xs[3] && r[3] == xs[0], "twice is nothing": reverse(r) == xs },
});

contract!(sort_three, {
    inputs: { xs: array(any()) },
    call: { let mut ys = xs; sort_three(&mut ys); ys },
    ensures: |r| { "in order": r[0] <= r[1] && r[1] <= r[2], "keeps the first": r.contains(&xs[0]) },
});

contract!(or_zero, {
    inputs: { x: option(-5..=5) },
    ensures: |r| { "in range": (-5..=5).contains(&r), "zero": x.is_some() || r == 0 },
});

contract!(swap, {
    inputs: { pair: (any(), any()) },
    ensures: |r| { "same": r.0 == pair.1 && r.1 == pair.0 },
});

contract!(sum, {
    inputs: { xs: vec(any(), 0..=5) },
    call: sum(&xs),
    ensures: |r| { "no more than possible": r <= 255 * xs.len() as u32 },
});
