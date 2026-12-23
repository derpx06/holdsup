pub fn apply_discount(price: i32, off: i32) -> i32 {
    price - off
}

pub fn apply_discount_fixed(price: i32, off: i32) -> i32 {
    (price - off).max(0)
}

// Private, but the proof file is a child of this module and can reach it.
fn total(prices: &[i32]) -> i32 {
    let mut sum = 0;
    for p in prices {
        sum += p;
    }
    sum
}

/// How many payments of `each` it takes to pay `price`.
pub fn payments(price: u32, each: u32) -> u32 {
    let (mut left, mut n) = (price, 0);
    while left > 0 {
        left = left.saturating_sub(each);
        n += 1;
    }
    n
}

#[cfg(feature = "holdsup")]
#[path = "discount_proof.rs"]
mod discount_proof;
