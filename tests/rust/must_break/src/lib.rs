#![allow(dead_code, arithmetic_overflow, unconditional_recursion)]

fn add(a: u32, b: u32) -> u32 {
    a + b
}

// Random inputs don't find this one.
fn needle(x: u64) -> u64 {
    if x == 0x1234_5678_9abc { 0 } else { 1 }
}

fn hidden_panic(a: u32, b: u32) -> u32 {
    assert!(a ^ b != 0xdead_beef, "found it");
    a
}

fn divide(a: i32, b: i32) -> i32 {
    a / b
}

fn absolute(x: i32) -> i32 {
    x.abs()
}

fn shift(x: u32, n: u32) -> u32 {
    x << n
}

fn midpoint(a: i32, b: i32) -> i32 {
    (a + b) / 2
}

fn remainder(a: i32) -> i32 {
    a % 3
}

fn cut(x: u32) -> u8 {
    x as u8
}

fn sign(x: i32) -> u32 {
    x as u32
}

fn whole(x: f64) -> i32 {
    x as i32
}

fn back_and_forth(a: f64, b: f64) -> f64 {
    a + b - b
}

fn larger(a: f64, b: f64) -> f64 {
    if a > b { a } else { b }
}

fn thirds(x: f64) -> f64 {
    x / 3.0 * 3.0
}

fn head(xs: &[u8], n: usize) -> u8 {
    xs[..=n].iter().copied().max().unwrap_or(0)
}

fn last(xs: &[u8]) -> u8 {
    xs[xs.len() - 1]
}

fn first_even(xs: &[u8]) -> u8 {
    *xs.iter().find(|x| *x % 2 == 0).unwrap()
}

fn total(xs: &[u8]) -> u8 {
    xs.iter().sum()
}

fn largest(xs: &[i8]) -> i8 {
    let mut m = 0;
    for x in xs {
        m = m.max(*x);
    }
    m
}

fn forever(x: u32) -> u32 {
    forever(std::hint::black_box(x)) + 1
}

fn color(n: u8) -> &'static str {
    match n {
        0 => "red",
        1 => "green",
        _ => unreachable!("only two colors"),
    }
}

fn pair(xs: [u8; 3], extra: Option<(i8, bool)>) -> i8 {
    match extra {
        Some((x, true)) if xs == [7, 8, 9] => -x,
        _ => 0,
    }
}

fn wide(x: i128) -> i64 {
    x as i64
}

#[cfg(feature = "holdsup")]
mod broken_proof;
