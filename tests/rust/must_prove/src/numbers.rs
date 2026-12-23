use std::future::Future;
use std::task::{Context, Poll, Waker};

fn midpoint(a: u32, b: u32) -> u32 {
    a + (b - a) / 2
}

fn distance(a: i32, b: i32) -> u32 {
    a.abs_diff(b)
}

fn hash(a: u32, b: u32) -> u32 {
    a.wrapping_mul(31).wrapping_add(b)
}

fn divide(a: i32, b: i32) -> Option<i32> {
    a.checked_div(b)
}

fn shift(x: u32, n: u32) -> u32 {
    x.checked_shl(n).unwrap_or(0)
}

fn to_byte(x: f64) -> u8 {
    x as u8
}

fn larger(a: f64, b: f64) -> f64 {
    a.max(b)
}

fn half(x: f64) -> f64 {
    x / 2.0
}

fn product(a: i64, b: i64) -> i128 {
    a as i128 * b as i128
}

fn pages(items: u32, per_page: u32) -> u32 {
    items / per_page + u32::from(items % per_page != 0)
}

fn weekday(day: i64) -> i64 {
    day.rem_euclid(7)
}

fn low_byte(x: u128) -> u8 {
    x as u8
}

fn to_unsigned(x: i8) -> u32 {
    x as u32
}

fn ones(mut x: u32) -> u32 {
    let mut n = 0;
    while x != 0 {
        n += x & 1;
        x >>= 1;
    }
    n
}

fn factorial(n: u32) -> u32 {
    if n == 0 { 1 } else { n * factorial(n - 1) }
}

fn negate(on: bool, x: isize) -> isize {
    if on { -x } else { x }
}

async fn next(x: u32) -> u32 {
    x + 1
}

fn wait(x: u32) -> u32 {
    let f = std::pin::pin!(next(x));
    match f.poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(r) => r,
        Poll::Pending => 0,
    }
}

fn from_zero(x: f64) -> f64 {
    x.max(0.0)
}

#[cfg(feature = "holdsup")]
#[path = "numbers_proof.rs"]
mod numbers_proof;
