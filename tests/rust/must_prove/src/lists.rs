pub(crate) fn last(xs: &[i32]) -> Option<i32> {
    xs.get(xs.len().wrapping_sub(1)).copied()
}

pub(crate) fn find(sorted: &[u8], x: u8) -> Option<usize> {
    let (mut lo, mut hi) = (0, sorted.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        match sorted[mid].cmp(&x) {
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
            std::cmp::Ordering::Equal => return Some(mid),
        }
    }
    None
}

pub(crate) fn reverse(mut xs: [u8; 4]) -> [u8; 4] {
    xs.reverse();
    xs
}

pub(crate) fn sort_three(xs: &mut [i16; 3]) {
    if xs[0] > xs[1] {
        xs.swap(0, 1);
    }
    if xs[1] > xs[2] {
        xs.swap(1, 2);
    }
    if xs[0] > xs[1] {
        xs.swap(0, 1);
    }
}

pub(crate) fn or_zero(x: Option<i64>) -> i64 {
    x.unwrap_or_default()
}

pub(crate) fn swap((a, b): (i8, bool)) -> (bool, i8) {
    (b, a)
}

pub(crate) fn sum(xs: &[u8]) -> u32 {
    xs.iter().map(|x| u32::from(*x)).sum()
}
