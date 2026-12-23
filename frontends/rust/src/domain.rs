//! Ranges for inputs.

use crate::Json;
use std::marker::PhantomData;
use std::ops::RangeInclusive;

/// The values that one input can have.
///
/// | Write | For |
/// |---|---|
/// | `0..=100` | integers of any width, both ends included |
/// | `0.0..=1.0` | every finite `f64` between the two |
/// | `any()` | every value of an integer type, `f64` (with NaN and the infinities) or `bool` |
/// | `option(0..=9)` | `None`, or `Some` with a value from the range |
/// | `array(0..=9)` | `[T; N]`, where the function says how long. `array::<4, _>(0..=9)` if it doesn't |
/// | `vec(0..=9, 0..=5)` | a `Vec` with 0 to 5 items. A proof says nothing about longer ones |
/// | `(0..=9, any())` | tuples |
pub trait Domain {
    type Value: Clone;
    /// The range as described in `docs/VIR.md`.
    fn json(&self) -> String;
    fn parse(&self, j: &Json) -> Option<Self::Value>;
    /// Takes its values from Kani in the same order as `decode` in crates/backend-kani.
    #[cfg(kani)]
    fn any(&self) -> Self::Value;
}

#[cfg(kani)]
pub use kani::Arbitrary;
#[cfg(not(kani))]
pub trait Arbitrary {}
#[cfg(not(kani))]
impl<T> Arbitrary for T {}

/// A type with a fixed set of values.
pub trait Basic: Copy + Arbitrary {
    fn everything() -> String;
    fn read(j: &Json) -> Option<Self>;
}

/// A type that can be used in a range.
pub trait Ordered: Basic + PartialOrd {
    fn between(lo: Self, hi: Self) -> String;
}

macro_rules! integers {
    ($($t:ident $signed:literal)*) => {$(
        impl Basic for $t {
            fn everything() -> String {
                Self::between(Self::MIN, Self::MAX)
            }
            fn read(j: &Json) -> Option<Self> {
                match j {
                    Json::Number(s) | Json::String(s) => s.parse().ok(),
                    _ => None,
                }
            }
        }
        impl Ordered for $t {
            fn between(lo: Self, hi: Self) -> String {
                if Self::BITS > 64 {
                    return format!(r#"{{"int_range":["{lo}","{hi}"]}}"#);
                }
                format!(r#"{{"bv_range":["{lo}","{hi}"],"bits":{},"signed":{}}}"#, Self::BITS, $signed)
            }
        }
    )*};
}
integers!(i8 true i16 true i32 true i64 true i128 true isize true u8 false u16 false u32 false u64 false u128 false usize false);

impl Basic for f64 {
    fn everything() -> String {
        r#"{"f64_any":true}"#.into()
    }
    fn read(j: &Json) -> Option<Self> {
        match j {
            Json::Number(s) => s.parse().ok(),
            Json::String(s) => Some(match s.as_str() {
                "NaN" => f64::NAN,
                "Infinity" => f64::INFINITY,
                "-Infinity" => f64::NEG_INFINITY,
                "-0" => -0.0,
                _ => return None,
            }),
            _ => None,
        }
    }
}
impl Ordered for f64 {
    fn between(lo: Self, hi: Self) -> String {
        format!(r#"{{"f64_range":["{:#018x}","{:#018x}"]}}"#, lo.to_bits(), hi.to_bits())
    }
}

impl Basic for bool {
    fn everything() -> String {
        r#"{"bool_any":true}"#.into()
    }
    fn read(j: &Json) -> Option<Self> {
        match j {
            Json::Bool(b) => Some(*b),
            _ => None,
        }
    }
}

impl<T: Ordered> Domain for RangeInclusive<T> {
    type Value = T;
    fn json(&self) -> String {
        T::between(*self.start(), *self.end())
    }
    fn parse(&self, j: &Json) -> Option<T> {
        T::read(j).filter(|v| self.contains(v))
    }
    #[cfg(kani)]
    fn any(&self) -> T {
        let v = kani::any();
        kani::assume(*self.start() <= v && v <= *self.end());
        v
    }
}

pub struct Any<T>(PhantomData<T>);

/// Every value of the type: any integer type, `f64` or `bool`.
pub fn any<T: Basic>() -> Any<T> {
    Any(PhantomData)
}
impl<T: Basic> Domain for Any<T> {
    type Value = T;
    fn json(&self) -> String {
        T::everything()
    }
    fn parse(&self, j: &Json) -> Option<T> {
        T::read(j)
    }
    #[cfg(kani)]
    fn any(&self) -> T {
        kani::any()
    }
}

pub struct Opt<D>(D);

/// `None`, or `Some` with a value from `item`.
pub fn option<D: Domain>(item: D) -> Opt<D> {
    Opt(item)
}
impl<D: Domain> Domain for Opt<D> {
    type Value = Option<D::Value>;
    fn json(&self) -> String {
        format!(r#"{{"option_of":{}}}"#, self.0.json())
    }
    fn parse(&self, j: &Json) -> Option<Self::Value> {
        match j {
            Json::Null => Some(None),
            j => self.0.parse(j).map(Some),
        }
    }
    #[cfg(kani)]
    fn any(&self) -> Self::Value {
        if kani::any() {
            Some(self.0.any())
        } else {
            None
        }
    }
}

pub struct Array<const N: usize, D>(D);

/// Arrays `[T; N]`, each item from `item`.
pub fn array<const N: usize, D: Domain>(item: D) -> Array<N, D> {
    Array(item)
}
impl<const N: usize, D: Domain> Domain for Array<N, D> {
    type Value = [D::Value; N];
    fn json(&self) -> String {
        format!(r#"{{"array_of":{},"min":{N},"max":{N}}}"#, self.0.json())
    }
    fn parse(&self, j: &Json) -> Option<Self::Value> {
        parse_items(&self.0, j)?.try_into().ok()
    }
    #[cfg(kani)]
    fn any(&self) -> Self::Value {
        std::array::from_fn(|_| self.0.any())
    }
}

pub struct VecOf<D>(D, RangeInclusive<usize>);

/// A `Vec` with a length from `size`, each item from `item`. A proof says nothing about longer ones.
pub fn vec<D: Domain>(item: D, size: RangeInclusive<usize>) -> VecOf<D> {
    VecOf(item, size)
}
impl<D: Domain> Domain for VecOf<D> {
    type Value = Vec<D::Value>;
    fn json(&self) -> String {
        format!(r#"{{"array_of":{},"min":{},"max":{}}}"#, self.0.json(), self.1.start(), self.1.end())
    }
    fn parse(&self, j: &Json) -> Option<Self::Value> {
        parse_items(&self.0, j).filter(|v| self.1.contains(&v.len()))
    }
    #[cfg(kani)]
    fn any(&self) -> Self::Value {
        // With one size there is no choice, and the JSON looks like the one of an array, which doesn't ask Kani either.
        let size = if self.1.start() == self.1.end() { *self.1.end() } else { self.1.any() };
        let mut v = Vec::with_capacity(*self.1.end());
        // Always full first. With only `size` rounds, even 8 items take more memory than there is.
        for _ in 0..*self.1.end() {
            v.push(self.0.any());
        }
        v.truncate(size);
        v
    }
}

fn parse_items<D: Domain>(d: &D, j: &Json) -> Option<Vec<D::Value>> {
    match j {
        Json::List(l) => l.iter().map(|j| d.parse(j)).collect(),
        _ => None,
    }
}

macro_rules! tuples {
    ($(($($d:ident $i:tt)+))*) => {$(
        impl<$($d: Domain),+> Domain for ($($d,)+) {
            type Value = ($($d::Value,)+);
            fn json(&self) -> String {
                format!(r#"{{"record_of":[{}]}}"#, [$(format!(r#"["{}",{}]"#, $i, self.$i.json())),+].join(","))
            }
            fn parse(&self, j: &Json) -> Option<Self::Value> {
                match j {
                    Json::List(l) if l.len() == [$($i),+].len() => Some(($(self.$i.parse(&l[$i])?,)+)),
                    _ => None,
                }
            }
            #[cfg(kani)]
            fn any(&self) -> Self::Value {
                ($(self.$i.any(),)+)
            }
        }
    )*};
}
tuples!((A 0) (A 0 B 1) (A 0 B 1 C 2) (A 0 B 1 C 2 D 3) (A 0 B 1 C 2 D 3 E 4) (A 0 B 1 C 2 D 3 E 4 F 5));
