//! Concrete inputs: picking them, making them smaller, and moving them in and out of JSON.

use num_bigint::BigInt;
use num_traits::{FromPrimitive, Signed, ToPrimitive, Zero};
use serde_json::{Map, Value as Json, json};
use vir::{Domain, Number, Type, bv_value, mask};
use vir_interp::{Value, big_to_f64, in_domain};

pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed ^ 0x9e37_79b9_7f4a_7c15)
    }
    /// SplitMix64.
    pub fn draw(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ z >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ z >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ z >> 31
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.draw() % n.max(1) as u64) as usize
    }
}

/// The name of a range that no value fits, if there is one anywhere in `d`.
pub fn empty_part(name: &str, d: &Domain) -> Option<String> {
    let here = |yes: bool| yes.then(|| name.to_owned());
    let named = |fs: &[(String, Domain)]| fs.iter().find_map(|(n, d)| empty_part(&format!("{name}.{n}"), d));
    match d {
        Domain::F64Whole(lo, hi) | Domain::BvRange { lo, hi, .. } | Domain::IntRange(Some(lo), Some(hi)) => here(lo > hi),
        Domain::F64Range(lo, hi) => here(lo > hi),
        Domain::Array { elem, min, max, .. } => here(min > max).or_else(|| empty_part(&format!("{name}[]"), elem)),
        Domain::Record(fs) | Domain::Union(fs) => named(fs),
        Domain::Option(d, _) => empty_part(name, d),
        _ => None,
    }
}

fn clamp(i: BigInt, lo: Option<&BigInt>, hi: Option<&BigInt>) -> BigInt {
    let i = lo.map_or(i.clone(), |lo| i.max(lo.clone()));
    hi.map_or(i.clone(), |hi| i.min(hi.clone()))
}
fn whole(i: &BigInt) -> Value {
    Value::F64(big_to_f64(i).expect("within 2^53"))
}
fn bv(i: &BigInt, bits: u32) -> Value {
    Value::Bv(mask(i.to_i128().expect("fits") as u64, bits))
}

/// The value a person would pick first: near zero, short, absent.
pub fn simplest(d: &Domain) -> Value {
    let zero = BigInt::zero;
    match d {
        Domain::F64Whole(lo, hi) => whole(&clamp(zero(), Some(lo), Some(hi))),
        Domain::F64Range(lo, hi) => Value::F64(0f64.max(*lo).min(*hi)),
        Domain::F64Any => Value::F64(0.0),
        Domain::IntRange(lo, hi) => Value::Int(clamp(zero(), lo.as_ref(), hi.as_ref())),
        Domain::BvRange { lo, hi, bits, .. } => bv(&clamp(zero(), Some(lo), Some(hi)), *bits),
        Domain::BoolAny => Value::Bool(false),
        Domain::Unit => Value::Unit,
        Domain::Array { elem, min, .. } => Value::Array(vec![simplest(elem); *min]),
        Domain::Record(fs) => Value::Record(fs.iter().map(|f| simplest(&f.1)).collect()),
        Domain::Option(..) => Value::Option(None),
        Domain::Union(vs) => Value::Union(0, Box::new(simplest(&vs[0].1))),
    }
}

/// How many values a range has. `None` if that is unlimited or absurdly large.
pub fn count(d: &Domain) -> Option<u64> {
    let all = |fs: &[(String, Domain)]| fs.iter().map(|f| count(&f.1)).collect::<Option<Vec<u64>>>();
    match d {
        Domain::F64Whole(lo, hi) | Domain::BvRange { lo, hi, .. } | Domain::IntRange(Some(lo), Some(hi)) => (hi - lo + 1i32).to_u64(),
        Domain::F64Range(..) | Domain::F64Any | Domain::IntRange(..) => None,
        Domain::BoolAny => Some(2),
        Domain::Unit => Some(1),
        Domain::Array { elem, min, max, .. } => {
            let n = count(elem)?;
            (*min..=*max).try_fold(0u64, |sum, len| sum.checked_add(n.checked_pow(len as u32)?))
        }
        Domain::Record(fs) => all(fs)?.into_iter().try_fold(1u64, u64::checked_mul),
        Domain::Option(d, _) => count(d)?.checked_add(1),
        Domain::Union(vs) => all(vs)?.into_iter().try_fold(0u64, u64::checked_add),
    }
}

/// Value number `i` of a range that can be counted. What is left of `i` picks the values of the other inputs.
pub fn nth(d: &Domain, i: &mut u64) -> Value {
    let total = count(d).expect("only called for ranges that can be counted");
    let mut k = *i % total;
    *i /= total;
    match d {
        Domain::F64Whole(lo, _) => whole(&(lo + k)),
        Domain::BvRange { lo, bits, .. } => bv(&(lo + k), *bits),
        Domain::IntRange(lo, _) => Value::Int(lo.as_ref().expect("counted") + k),
        Domain::F64Range(..) | Domain::F64Any => unreachable!("not countable"),
        Domain::BoolAny => Value::Bool(k == 1),
        Domain::Unit => Value::Unit,
        Domain::Array { elem, min, .. } => {
            let n = count(elem).expect("counted");
            let mut len = *min;
            while k >= n.pow(len as u32) {
                k -= n.pow(len as u32);
                len += 1;
            }
            Value::Array((0..len).map(|_| nth(elem, &mut k)).collect())
        }
        Domain::Record(fs) => Value::Record(fs.iter().map(|f| nth(&f.1, &mut k)).collect()),
        Domain::Option(d, _) => Value::Option((k > 0).then(|| {
            k -= 1;
            Box::new(nth(d, &mut k))
        })),
        Domain::Union(vs) => {
            let mut v = 0;
            while k >= count(&vs[v].1).expect("counted") {
                k -= count(&vs[v].1).expect("counted");
                v += 1;
            }
            Value::Union(v, Box::new(nth(&vs[v].1, &mut k)))
        }
    }
}

fn some_int(rng: &mut Rng, lo: Option<&BigInt>, hi: Option<&BigInt>) -> BigInt {
    let far: BigInt = BigInt::from(1u64) << 70;
    let lo = lo.cloned().unwrap_or_else(|| hi.map_or(-far.clone(), |h| h - &far));
    let hi = hi.cloned().unwrap_or_else(|| &lo + &far);
    let near = |rng: &mut Rng| BigInt::from(rng.below(7) as i64 - 3);
    let i = match rng.below(8) {
        0 | 1 => &lo + near(rng).abs(),
        2 | 3 => &hi - near(rng).abs(),
        4 => near(rng),
        5 => BigInt::from(rng.below(2001) as i64 - 1000),
        _ => &lo + (BigInt::from(rng.draw()) * BigInt::from(rng.draw())) % (&hi - &lo + 1),
    };
    clamp(i, Some(&lo), Some(&hi))
}

const FLOATS: &[f64] = &[
    0.0, -0.0, 1.0, -1.0, 0.5, -0.5, 0.1, 0.2, 0.3, 1.5, 2.5, 100.0, 1e-9, -1e-9, 9007199254740991.0, 9007199254740992.0, 4294967296.0, 2147483648.0, -2147483649.0, 1e16,
    1e300, -1e300, f64::MAX, f64::MIN, f64::MIN_POSITIVE, 5e-324, f64::INFINITY, f64::NEG_INFINITY, f64::NAN,
];

/// An input that leans towards edges and small numbers.
pub fn sample(d: &Domain, rng: &mut Rng) -> Value {
    match d {
        Domain::F64Whole(lo, hi) => whole(&some_int(rng, Some(lo), Some(hi))),
        Domain::F64Range(lo, hi) => {
            // Written so that the widest range doesn't overflow.
            let between = |rng: &mut Rng| {
                let k = rng.draw() as f64 / u64::MAX as f64;
                lo * (1.0 - k) + hi * k
            };
            let x = match rng.below(6) {
                0 => *lo,
                1 => *hi,
                2 => FLOATS[rng.below(FLOATS.len())],
                3 => (rng.below(20001) as f64 - 10000.0) / 100.0,
                4 => between(rng).round(),
                _ => between(rng),
            };
            Value::F64(if *lo <= x && x <= *hi { x } else { lo.max(0.0).min(*hi) })
        }
        Domain::F64Any => Value::F64(match rng.below(4) {
            0 => FLOATS[rng.below(FLOATS.len())],
            1 => rng.below(201) as f64 - 100.0,
            2 => (rng.below(20001) as f64 - 10000.0) / 100.0,
            _ => f64::from_bits(rng.draw()),
        }),
        Domain::IntRange(lo, hi) => Value::Int(some_int(rng, lo.as_ref(), hi.as_ref())),
        Domain::BvRange { lo, hi, bits, .. } => bv(&some_int(rng, Some(lo), Some(hi)), *bits),
        Domain::BoolAny => Value::Bool(rng.below(2) == 1),
        Domain::Unit => Value::Unit,
        Domain::Array { elem, min, max, .. } => {
            let n = match rng.below(4) {
                0 => *min,
                1 => *max,
                _ => min + rng.below(max - min + 1),
            };
            let mut xs: Vec<Value> = (0..n).map(|_| sample(elem, rng)).collect();
            // Repeats are where searching and counting go wrong.
            if n > 1 && rng.below(3) == 0 {
                let (a, b) = (rng.below(n), rng.below(n));
                xs[a] = xs[b].clone();
            }
            Value::Array(xs)
        }
        Domain::Record(fs) => Value::Record(fs.iter().map(|f| sample(&f.1, rng)).collect()),
        Domain::Option(d, _) => Value::Option((rng.below(3) > 0).then(|| Box::new(sample(d, rng)))),
        Domain::Union(vs) => {
            let i = rng.below(vs.len());
            Value::Union(i, Box::new(sample(&vs[i].1, rng)))
        }
    }
}

/// At most this many inputs come from `edges`, before the random ones.
pub const EDGES: usize = 40;

/// The first item of every list, then the second ones, and so on, each with the number of its list.
fn in_turn(lists: Vec<Vec<Value>>) -> Vec<(usize, Value)> {
    let most = lists.iter().map(Vec::len).max().unwrap_or(0);
    let mut lists: Vec<_> = lists.into_iter().map(Vec::into_iter).collect();
    (0..most).flat_map(|_| lists.iter_mut().enumerate().filter_map(|(i, l)| Some((i, l.next()?))).collect::<Vec<_>>()).collect()
}

/// The simplest value, and then the ones at the edge: a list with one item of each kind, what is absent and what is there, the ends
/// of a range. Code that does something once too often, or not at all, is often only wrong for one of these.
fn edges(d: &Domain) -> Vec<Value> {
    let mut out = vec![simplest(d)];
    let far = |sign: i32| (BigInt::from(1) << 64) * sign;
    match d {
        Domain::F64Whole(lo, hi) => out.extend([whole(lo), whole(hi)]),
        Domain::F64Range(lo, hi) => out.extend([*lo, *hi].map(Value::F64)),
        Domain::F64Any => out.extend([f64::NAN, -0.0, f64::INFINITY, f64::NEG_INFINITY, 1.0].map(Value::F64)),
        Domain::IntRange(lo, hi) => out.extend([-1, 1].map(|sign| Value::Int(clamp(far(sign), lo.as_ref(), hi.as_ref())))),
        Domain::BvRange { lo, hi, bits, .. } => out.extend([bv(lo, *bits), bv(hi, *bits)]),
        Domain::BoolAny => out.push(Value::Bool(true)),
        Domain::Array { elem, min, max, .. } if *max > 0 => out.extend(edges(elem).into_iter().map(|x| Value::Array(vec![x; (*min).max(1)]))),
        Domain::Unit | Domain::Array { .. } => {}
        Domain::Record(fs) => out.extend(one_each(fs).into_iter().map(Value::Record)),
        Domain::Option(d, _) => out.extend(edges(d).into_iter().map(|x| Value::Option(Some(Box::new(x))))),
        Domain::Union(vs) => out.extend(in_turn(vs.iter().map(|v| edges(&v.1)).collect()).into_iter().map(|(i, x)| Value::Union(i, Box::new(x)))),
    }
    // The simplest number is often the end of its range, too.
    out.dedup_by_key(|v| format!("{v:?}"));
    out.truncate(EDGES);
    out
}

/// One part at an edge, and the others as simple as possible.
fn one_each(ds: &[(String, Domain)]) -> Vec<Vec<Value>> {
    let plain: Vec<Value> = ds.iter().map(|d| simplest(&d.1)).collect();
    let put = |(i, x)| {
        let mut vs = plain.clone();
        vs[i] = x;
        vs
    };
    in_turn(ds.iter().map(|d| edges(&d.1).split_off(1)).collect()).into_iter().take(EDGES).map(put).collect()
}

/// A set of inputs: the simplest one, the ones at the edge, then samples. Inputs that share a range are sometimes equal.
pub fn samples(ds: &[(String, Domain)], n: usize, seed: u64) -> Vec<Vec<Value>> {
    let mut rng = Rng::new(seed);
    let mut out = vec![ds.iter().map(|d| simplest(&d.1)).collect::<Vec<_>>()];
    // All parts at an edge at once, because a contract may not allow the simplest ones.
    let all: Vec<Vec<Value>> = ds.iter().map(|d| edges(&d.1)).collect();
    let most = if ds.len() > 1 { all.iter().map(Vec::len).max().unwrap_or(0) } else { 0 };
    let together = (1..most).map(|k| all.iter().map(|vs| vs[k % vs.len()].clone()).collect());
    let mut single = one_each(ds).into_iter();
    for v in together {
        out.push(v);
        out.extend(single.by_ref().take(ds.len()));
    }
    out.extend(single);
    // Some values are on both ends of their range, or the simplest one.
    let mut seen = std::collections::HashSet::new();
    out.retain(|v| seen.insert(format!("{v:?}")));
    out.truncate(EDGES.min(n.div_ceil(2)).max(1));
    while out.len() < n {
        let mut v: Vec<Value> = ds.iter().map(|d| sample(&d.1, &mut rng)).collect();
        if v.len() > 1 && rng.below(4) == 0 {
            let (a, b) = (rng.below(v.len()), rng.below(v.len()));
            if in_domain(&ds[b].1, &v[a]) {
                v[b] = v[a].clone();
            }
        }
        out.push(v);
    }
    out
}

/// The numbers that are written in a program, for languages that holdsup doesn't read itself. Finding too many does no harm.
pub fn numbers_in(text: &str) -> Vec<Number> {
    let mut out: Vec<Number> = Vec::new();
    let word = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '\'');
    for w in text.split(|c| !word(c)).filter(|w| w.starts_with(|c: char| c.is_ascii_digit())) {
        let w = w.replace(['_', '\''], "").to_ascii_lowercase();
        let radix = |p: &str, r: u32| {
            let digits: String = w.strip_prefix(p)?.chars().take_while(|c| c.is_digit(r)).collect();
            BigInt::parse_bytes(digits.as_bytes(), r).map(Number::Whole)
        };
        let decimal = || {
            let whole: String = w.chars().take_while(char::is_ascii_digit).collect();
            let float = || w.trim_end_matches(['f', 'd', 'l']).parse().ok().filter(|_| w.contains(['.', 'e'])).map(Number::Float);
            float().or_else(|| BigInt::parse_bytes(whole.as_bytes(), 10).map(Number::Whole))
        };
        if let Some(n) = radix("0x", 16).or_else(|| radix("0b", 2)).or_else(decimal).filter(|n| !out.contains(n)) {
            out.push(n);
        }
    }
    out
}

/// Inputs where one part is one of `numbers`, or right next to it. A branch such as `if (x == 7654321)` is never met by chance.
/// First every number itself, and then up to a smaller limit what is next to them, and all of it again with other values for the rest.
pub fn near(ds: &[(String, Domain)], numbers: &[Number], seed: u64) -> Vec<Vec<Value>> {
    let mut rng = Rng::new(seed);
    let whole = |f: f64| BigInt::from_f64(f).map(Number::Whole);
    // Each of these gives one candidate, if it makes sense for the number.
    let steps: [fn(f64) -> f64; 8] = [|f| f, |f| f + 1.0, |f| f - 1.0, f64::next_up, f64::next_down, f64::floor, |f| f.floor() + 1.0, |f| f.floor() - 1.0];
    let candidate = |x: &Number, k: usize| match x {
        Number::Whole(i) => [0, 1, -1].get(k).map(|d| Number::Whole(i + d)),
        Number::Float(f) if !f.is_finite() => None,
        Number::Float(f) if k < 5 => Some(Number::Float(steps[k](*f))),
        Number::Float(f) => whole(steps[k](*f)),
    };
    let mut out = Vec::new();
    for (round, k) in (0..steps.len()).chain(0..steps.len()).enumerate() {
        // Large files are full of numbers. The one that matters may be the last.
        let n = if round == 0 { 5000 } else { 300 };
        for x in numbers.iter().filter_map(|x| candidate(x, k)) {
            for i in 0..ds.len() {
                if out.len() >= n {
                    return out;
                }
                let rest: Vec<Value> = ds.iter().map(|d| sample(&d.1, &mut rng)).collect();
                for v in with(&rest[i], &ds[i].1, &x, &mut rng) {
                    let mut vs = rest.clone();
                    vs[i] = v;
                    out.push(vs);
                }
            }
        }
    }
    out
}

/// `v` with `x` in the place of one of its parts, once for each part where it fits.
fn with(v: &Value, d: &Domain, x: &Number, rng: &mut Rng) -> Vec<Value> {
    let own = match (d, x) {
        (Domain::F64Whole(..) | Domain::F64Range(..) | Domain::F64Any, Number::Float(f)) => Some(Value::F64(*f)),
        (Domain::F64Whole(..) | Domain::F64Range(..) | Domain::F64Any, Number::Whole(i)) => big_to_f64(i).map(Value::F64),
        (Domain::IntRange(..), Number::Whole(i)) => Some(Value::Int(i.clone())),
        (Domain::BvRange { lo, hi, bits, .. }, Number::Whole(i)) if lo <= i && i <= hi => Some(bv(i, *bits)),
        _ => None,
    };
    if let Some(own) = own {
        return if in_domain(d, &own) { vec![own] } else { vec![] };
    }
    match (d, v) {
        (Domain::Record(fs), Value::Record(vs)) => (0..fs.len())
            .flat_map(|i| {
                let put = |w| {
                    let mut vs = vs.clone();
                    vs[i] = w;
                    Value::Record(vs)
                };
                with(&vs[i], &fs[i].1, x, rng).into_iter().map(put).collect::<Vec<_>>()
            })
            .collect(),
        (Domain::Array { elem, max, .. }, Value::Array(vs)) if *max > 0 => {
            let mut vs = vs.clone();
            if vs.is_empty() {
                vs.push(sample(elem, rng));
            }
            let i = rng.below(vs.len());
            let put = |w| {
                let mut vs = vs.clone();
                vs[i] = w;
                Value::Array(vs)
            };
            with(&vs[i], elem, x, rng).into_iter().map(put).collect()
        }
        (Domain::Option(d, _), _) => {
            let v = sample(d, rng);
            with(&v, d, x, rng).into_iter().map(|w| Value::Option(Some(Box::new(w)))).collect()
        }
        (Domain::Union(ds), _) => (0..ds.len())
            .flat_map(|i| {
                let v = sample(&ds[i].1, rng);
                with(&v, &ds[i].1, x, rng).into_iter().map(move |w| Value::Union(i, Box::new(w))).collect::<Vec<_>>()
            })
            .collect(),
        _ => vec![],
    }
}

/// Simpler variations of `v`, simplest first.
fn smaller(d: &Domain, v: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    let ints = |i: &BigInt| -> Vec<BigInt> {
        let mut c: Vec<BigInt> = [0i64, 1, 2, 10, 100, 1000].map(BigInt::from).into_iter().filter(|k| *k < i.abs()).collect();
        let mut step = i / 2i32;
        while !step.is_zero() {
            c.push(i - &step);
            step /= 2;
        }
        if i.is_negative() {
            c.push(-i);
        }
        c
    };
    match (d, v) {
        (Domain::F64Whole(..) | Domain::F64Range(..) | Domain::F64Any, Value::F64(x)) => {
            if !x.is_finite() || (*x == 0.0 && x.is_sign_negative()) {
                out.extend([0.0, 1.0, -1.0].map(Value::F64));
            } else {
                // Fewer digits first.
                for scale in [1.0, 10.0, 100.0] {
                    let y = (x * scale).trunc() / scale;
                    if y != *x && y.is_finite() {
                        out.push(Value::F64(y + 0.0));
                    }
                }
                if x.fract() == 0.0 {
                    let i: BigInt = num_traits::FromPrimitive::from_f64(*x).expect("finite");
                    out.extend(ints(&i).iter().filter_map(|i| big_to_f64(i).map(Value::F64)));
                } else if x.abs() > 1.0 {
                    out.push(Value::F64(x / 2.0));
                }
            }
        }
        (Domain::IntRange(..), Value::Int(i)) => out.extend(ints(i).into_iter().map(Value::Int)),
        (Domain::BvRange { bits, signed, .. }, Value::Bv(b)) => {
            let i = BigInt::from(bv_value(*b, *bits, *signed));
            out.extend(ints(&i).iter().map(|i| bv(i, *bits)));
        }
        (Domain::BoolAny, Value::Bool(true)) => out.push(Value::Bool(false)),
        (Domain::Array { elem, .. }, Value::Array(xs)) => {
            if xs.len() > 2 {
                out.push(Value::Array(xs[..xs.len() / 2].to_vec()));
            }
            for i in 0..xs.len() {
                let mut ys = xs.clone();
                ys.remove(i);
                out.push(Value::Array(ys));
            }
            for (i, x) in xs.iter().enumerate() {
                for y in smaller(elem, x) {
                    let mut ys = xs.clone();
                    ys[i] = y;
                    out.push(Value::Array(ys));
                }
            }
        }
        (Domain::Record(ds), Value::Record(xs)) => {
            for (i, x) in xs.iter().enumerate() {
                for y in smaller(&ds[i].1, x) {
                    let mut ys = xs.clone();
                    ys[i] = y;
                    out.push(Value::Record(ys));
                }
            }
        }
        (Domain::Option(d, _), Value::Option(Some(x))) => {
            out.push(Value::Option(None));
            out.extend(smaller(d, x).into_iter().map(|y| Value::Option(Some(Box::new(y)))));
        }
        (Domain::Union(ds), Value::Union(i, x)) => {
            out.extend(smaller(&ds[*i].1, x).into_iter().map(|y| Value::Union(*i, Box::new(y))));
        }
        _ => {}
    }
    out.retain(|y| in_domain(d, y) && y != v);
    out
}

/// Keeps replacing one input with a simpler one while `fails` still holds.
pub fn shrink(ds: &[(String, Domain)], mut v: Vec<Value>, budget: usize, mut fails: impl FnMut(&[Value]) -> bool) -> Vec<Value> {
    let mut left = budget;
    'again: loop {
        for i in 0..v.len() {
            for y in smaller(&ds[i].1, &v[i]) {
                if left == 0 {
                    return v;
                }
                left -= 1;
                let old = std::mem::replace(&mut v[i], y);
                if fails(&v) {
                    continue 'again;
                }
                v[i] = old;
            }
        }
        return v;
    }
}

const EXACT: i64 = 1 << 53;

fn float_json(x: f64) -> Json {
    if x.is_nan() {
        json!("NaN")
    } else if x.is_infinite() {
        json!(if x > 0.0 { "Infinity" } else { "-Infinity" })
    } else if x == 0.0 && x.is_sign_negative() {
        json!("-0")
    } else if x.fract() == 0.0 && x.abs() <= EXACT as f64 {
        json!(x as i64)
    } else {
        json!(x)
    }
}
fn int_json(i: &BigInt) -> Json {
    match i.to_i64() {
        Some(n) if (-EXACT..=EXACT).contains(&n) => json!(n),
        _ => json!(i.to_string()),
    }
}

/// See `protocol/PROTOCOL.md`.
pub fn to_json(v: &Value, ty: &Type) -> Json {
    match (v, ty) {
        (Value::Bool(b), _) => json!(b),
        (Value::Int(i), _) => int_json(i),
        (Value::F64(x), _) => float_json(*x),
        (Value::Bv(b), Type::Bv { bits, signed }) => int_json(&bv_value(*b, *bits, *signed).into()),
        (Value::Unit, _) => Json::Null,
        (Value::Record(xs), Type::Record(fs)) if is_tuple(fs) => Json::Array(xs.iter().zip(fs).map(|(x, f)| to_json(x, &f.1)).collect()),
        (Value::Record(xs), Type::Record(fs)) => Json::Object(xs.iter().zip(fs).map(|(x, f)| (f.0.clone(), to_json(x, &f.1))).collect()),
        (Value::Array(xs), Type::Array { elem, .. }) => Json::Array(xs.iter().map(|x| to_json(x, elem)).collect()),
        (Value::Option(x), Type::Option(t)) => x.as_ref().map_or(Json::Null, |x| to_json(x, t)),
        (Value::Union(i, _), Type::Union(vs)) if is_enum(vs) => json!(vs[*i].0),
        (Value::Union(i, x), Type::Union(vs)) => json!({"variant": vs[*i].0, "value": to_json(x, &vs[*i].1)}),
        _ => unreachable!("the value has the type"),
    }
}

/// Named choices with nothing in them are written as their name.
fn is_enum(vs: &[(String, Type)]) -> bool {
    vs.iter().all(|v| v.1 == Type::Unit)
}

fn is_tuple(fs: &[(String, Type)]) -> bool {
    !fs.is_empty() && fs.iter().enumerate().all(|(i, f)| f.0 == i.to_string())
}

/// `None` if the JSON is not a value of the type.
pub fn from_json(j: &Json, ty: &Type) -> Option<Value> {
    let int = |j: &Json| -> Option<BigInt> {
        match j {
            Json::Number(n) => n.as_i64().map(BigInt::from).or_else(|| n.as_u64().map(BigInt::from)),
            Json::String(s) => s.parse().ok(),
            _ => None,
        }
    };
    Some(match ty {
        Type::Bool => Value::Bool(j.as_bool()?),
        Type::Int => Value::Int(int(j)?),
        Type::F64 => Value::F64(match j {
            Json::Number(n) => n.as_f64()?,
            Json::String(s) => match s.as_str() {
                "NaN" => f64::NAN,
                "Infinity" => f64::INFINITY,
                "-Infinity" => f64::NEG_INFINITY,
                "-0" => -0.0,
                _ => return None,
            },
            _ => return None,
        }),
        Type::Bv { bits, signed } => {
            let n = int(j)?.to_i128()?;
            let v = mask(n as u64, *bits);
            if bv_value(v, *bits, *signed) != n {
                return None;
            }
            Value::Bv(v)
        }
        Type::Unit => j.is_null().then_some(Value::Unit)?,
        Type::Record(fs) if is_tuple(fs) => {
            let xs = j.as_array().filter(|xs| xs.len() == fs.len())?;
            Value::Record(xs.iter().zip(fs).map(|(x, f)| from_json(x, &f.1)).collect::<Option<_>>()?)
        }
        Type::Record(fs) => {
            // A missing field is the same as an absent value.
            let o = j.as_object().filter(|o| o.keys().all(|k| fs.iter().any(|f| f.0 == *k)))?;
            Value::Record(fs.iter().map(|(n, t)| from_json(o.get(n).unwrap_or(&Json::Null), t)).collect::<Option<_>>()?)
        }
        Type::Array { elem, .. } => Value::Array(j.as_array()?.iter().map(|x| from_json(x, elem)).collect::<Option<_>>()?),
        Type::Option(t) => Value::Option(if j.is_null() { None } else { Some(Box::new(from_json(j, t)?)) }),
        Type::Union(vs) if is_enum(vs) => Value::Union(vs.iter().position(|v| Some(v.0.as_str()) == j.as_str())?, Box::new(Value::Unit)),
        Type::Union(vs) => {
            let name = j.get("variant")?.as_str()?;
            let i = vs.iter().position(|v| v.0 == name)?;
            Value::Union(i, Box::new(from_json(j.get("value")?, &vs[i].1)?))
        }
    })
}

pub fn inputs_json(ds: &[(String, Domain)], vals: &[Value]) -> Json {
    Json::Object(ds.iter().zip(vals).map(|((n, d), v)| (n.clone(), to_json(v, &d.ty()))).collect::<Map<_, _>>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_found_in_text() {
        let whole = |i: i64| Number::Whole(i.into());
        let found = numbers_in("if (x1 == 7654321L || y > 0xFF) return 1'000 + 2_5 - 1.5e3f * 0b11; // x == 7654321");
        assert_eq!(found, [whole(7654321), whole(255), whole(1000), whole(25), Number::Float(1500.0), whole(3)]);
        let ds = [("x".to_owned(), Domain::BvRange { lo: 0.into(), hi: 7654321.into(), bits: 32, signed: true })];
        let tried = near(&ds, &found, 1);
        let many: Vec<Number> = (1000..5000).map(whole).collect();
        assert!(near(&ds, &many, 1).contains(&vec![Value::Bv(4999)]));
        assert!([7654321, 7654320, 2, 1500].iter().all(|n| tried.contains(&vec![Value::Bv(*n)])) && !tried.contains(&vec![Value::Bv(7654322)]));
    }

    #[test]
    fn what_is_at_the_edge_comes_first() {
        let digit = || Domain::IntRange(Some(0.into()), Some(9.into()));
        let list = |elem: Domain, min: usize| Domain::Array { elem: Box::new(elem), min, max: 3, text: None };
        let first = |ds: Vec<Domain>| {
            let ds: Vec<_> = ds.into_iter().map(|d| ("x".to_owned(), d)).collect();
            let all = samples(&ds, 200, 1);
            assert!(all.len() == 200 && all.iter().flat_map(|v| v.iter().zip(&ds)).all(|(x, d)| in_domain(&d.1, x)));
            assert_eq!(samples(&ds, 1, 1).len(), 1);
            all.into_iter().map(|v| inputs_json(&ds, &v)["x"].clone()).collect::<Vec<_>>()
        };
        assert_eq!(first(vec![list(Domain::Option(Box::new(digit()), None), 0)])[..4], [json!([]), json!([null]), json!([0]), json!([9])]);
        assert_eq!(first(vec![list(Domain::F64Any, 2)])[..3], [json!([0, 0]), json!(["NaN", "NaN"]), json!(["-0", "-0"])]);
        let item = Domain::Record(vec![("a".into(), Domain::Option(Box::new(Domain::BoolAny), None)), ("b".into(), digit())]);
        assert_eq!(first(vec![item])[..4], [json!({"a": null, "b": 0}), json!({"a": false, "b": 0}), json!({"a": null, "b": 9}), json!({"a": true, "b": 0})]);
        let either = Domain::Union(vec![("n".into(), digit()), ("none".into(), Domain::Unit)]);
        assert_eq!(first(vec![either])[..3], [json!({"variant": "n", "value": 0}), json!({"variant": "none", "value": null}), json!({"variant": "n", "value": 9})]);
        // Each one alone, and all of them together.
        let two = [("p".to_owned(), list(digit(), 0)), ("q".to_owned(), list(digit(), 0))];
        let all: Vec<Json> = samples(&two, 200, 1).iter().take(EDGES).map(|v| inputs_json(&two, v)).collect();
        for want in [json!({"p": [0], "q": []}), json!({"p": [], "q": [9]}), json!({"p": [9], "q": [9]})] {
            assert!(all.contains(&want), "{want}");
        }
        // A large record doesn't push out the random ones.
        let wide = [("w".to_owned(), list(Domain::Record((0..200).map(|i| (format!("f{i}"), digit())).collect()), 0))];
        assert!(samples(&wide, 200, 1)[EDGES..].iter().any(|v| matches!(&v[0], Value::Array(xs) if xs.len() > 1)));
    }

    #[test]
    fn whole_numbers_that_a_double_can_not_hold_are_text() {
        for n in [i64::MIN, -EXACT - 1, EXACT + 1, i64::MAX] {
            assert_eq!(int_json(&n.into()), json!(n.to_string()));
        }
        assert_eq!(int_json(&(-EXACT).into()), json!(-EXACT));
    }

    #[test]
    fn every_value_is_counted_once() {
        let whole = |lo: i32, hi: i32| Domain::F64Whole(lo.into(), hi.into());
        let ds = [
            whole(-2, 3),
            Domain::BvRange { lo: (-3).into(), hi: 4.into(), bits: 8, signed: true },
            Domain::Array { elem: Box::new(whole(0, 2)), min: 0, max: 3, text: None },
            Domain::Record(vec![("a".into(), whole(1, 3)), ("b".into(), Domain::BoolAny)]),
            Domain::Option(Box::new(whole(5, 7)), None),
            Domain::Union(vec![("a".into(), whole(0, 1)), ("b".into(), Domain::Unit), ("c".into(), Domain::BoolAny)]),
        ];
        for d in ds {
            let n = count(&d).unwrap();
            let all: Vec<Value> = (0..n).map(|i| nth(&d, &mut { i })).collect();
            assert!(all.iter().all(|v| in_domain(&d, v)), "{d:?}");
            assert!(all.iter().enumerate().all(|(i, v)| !all[..i].contains(v)), "{d:?}");
        }
    }
}
