//! Prints one line for each group of functions of the standard library, with a hash of what they give for many inputs. `same_library` in
//! crates/backend-kani/tests/verdicts.rs runs it with your Rust and with the one that Kani comes with. Where these differ, a proof
//! says nothing about the real program, so holdsup has to refuse it.

use std::fmt::Write;
use std::hash::{DefaultHasher, Hash, Hasher};
struct H(&'static str, DefaultHasher);
impl H {
    fn n(s: &'static str) -> Self {
        H(s, DefaultHasher::new())
    }
    fn a<T: Hash>(&mut self, t: T) {
        t.hash(&mut self.1)
    }
}
impl Drop for H {
    fn drop(&mut self) {
        println!("{} {:x}", self.0, self.1.finish())
    }
}
macro_rules! chars { ($($n:ident: $e:expr),* $(,)?) => { $( { let mut h=H::n(concat!("char ",stringify!($n))); for c in '\0'..=char::MAX { let f:&dyn Fn(char)->String=&$e; h.a(f(c)); } } )* } }
macro_rules! f64s { ($v:expr; $($n:ident),*) => { $( { let mut h=H::n(concat!("f64 ",stringify!($n))); for x in $v { h.a(f64::$n(*x).to_bits()); } } )* } }
macro_rules! f32s { ($v:expr; $($n:ident),*) => { $( { let mut h=H::n(concat!("f32 ",stringify!($n))); for x in $v { h.a(f32::$n(*x).to_bits()); } } )* } }
fn main() {
    println!("unicode {:?}", char::UNICODE_VERSION);
    chars!(alphabetic: |c| c.is_alphabetic().to_string(), numeric: |c| c.is_numeric().to_string(), lower: |c| c.is_lowercase().to_string(), upper: |c| c.is_uppercase().to_string(),
   white: |c| c.is_whitespace().to_string(), control: |c| c.is_control().to_string(), tolower: |c| c.to_lowercase().collect(), toupper: |c| c.to_uppercase().collect(),
   esc_debug: |c| c.escape_debug().collect(), esc_default: |c| c.escape_default().collect(), esc_unicode: |c| c.escape_unicode().collect(), debug: |c| format!("{c:?}"), sdebug: |c| format!("{:?}", c.to_string()), utf16: |c| format!("{}{}", c.len_utf16(), c.len_utf8()),
   strlow: |c| format!("aΣ{c}Σ").to_lowercase(), strup: |c| format!("{c}ß").to_uppercase(), trim: |c| format!("{c}a{c}").trim().len().to_string(), words: |c| format!("a{c}b").split_whitespace().count().to_string(), parse: |c| format!("{:?}{:?}", c.to_string().parse::<u32>().ok(), format!("1{c}2").parse::<f64>().ok()), digit: |c| format!("{:?}{:?}",c.to_digit(36),c.is_ascii_punctuation()));
    let mut s = 88172645463325252u64;
    let mut r = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        s
    };
    let mut v: Vec<f64> = vec![
        0.0,
        -0.0,
        1.0,
        -1.0,
        0.5,
        1.5,
        2.5,
        -2.5,
        f64::MAX,
        f64::MIN,
        f64::MIN_POSITIVE,
        5e-324,
        f64::INFINITY,
        f64::NEG_INFINITY,
        1e-10,
        1e10,
        0.1,
        0.3,
    ];
    for _ in 0..40000 {
        v.push(f64::from_bits(r()));
        v.push((r() >> 11) as f64 / (1u64 << 53) as f64 * 100.0 - 50.0);
    }
    v.retain(|x| !x.is_nan());
    let w: Vec<f32> = v.iter().map(|x| *x as f32).collect();
    f64s!(&v; floor,ceil,round,round_ties_even,trunc,fract,abs,signum,sqrt,exp,exp2,exp_m1,ln,ln_1p,log2,log10,cbrt,sin,cos,tan,asin,acos,atan,sinh,cosh,tanh,asinh,acosh,atanh,to_degrees,to_radians,recip,next_up,next_down);
    f32s!(&w; floor,ceil,round,round_ties_even,trunc,fract,abs,signum,sqrt,exp,exp2,exp_m1,ln,ln_1p,log2,log10,cbrt,sin,cos,tan,asin,acos,atan,sinh,cosh,tanh,asinh,acosh,atanh,to_degrees,to_radians,recip,next_up,next_down);
    {
        let mut h = H::n("f64 two");
        for p in v.windows(2) {
            let (a, b) = (p[0], p[1]);
            h.a([
                a.powf(b),
                a.atan2(b),
                a.hypot(b),
                a.rem_euclid(b),
                a.div_euclid(b),
                a % b,
                a.mul_add(b, a),
                a.copysign(b),
                a.midpoint(b),
                a.powi(b as i32 % 50),
            ]
            .map(|x| if x.is_nan() { 0 } else { x.to_bits() }));
            h.a(a.total_cmp(&b));
            h.a([a as i64, a as u8 as i64, a as i128 as i64]);
        }
    }
    {
        let mut h = H::n("f64 minmax");
        for p in v.windows(2) {
            h.a((p[0].min(p[1]).to_bits(), p[0].max(p[1]).to_bits()));
        }
    }
    {
        let mut h = H::n("f64 text");
        for a in &v {
            h.a(format!("{a} {a:?} {a:e} {a:.3} {a:10.2} {a:+}"));
            h.a(format!("{:?}", a.to_string().parse::<f64>()));
        }
        for a in &w {
            h.a(format!("{a} {a:?} {a:e} {a:.3}"));
        }
    }
    {
        let mut h = H::n("ints");
        for _ in 0..200000 {
            let (a, b) = (r(), r() | 1);
            let (i, j) = (a as i64 >> (b % 60), b as i64 >> (a % 60) | 1);
            h.a((
                a.checked_mul(b),
                a.isqrt(),
                a.ilog2(),
                a.ilog10(),
                a.checked_ilog(b),
                a.midpoint(b),
                a.abs_diff(b),
                a.div_ceil(b),
                a.checked_next_multiple_of(b),
            ));
            h.a((
                i.midpoint(j),
                i.rem_euclid(j),
                i.wrapping_div(j),
                i.saturating_pow((b % 9) as u32),
                i.checked_isqrt(),
                i.unsigned_abs(),
                i.overflowing_shl(b as u32),
                a.checked_next_power_of_two(),
                i.saturating_mul(j),
            ));
            h.a((
                format!("{a:x}{i:#o}{j:08}{a:e}"),
                i.to_string().parse::<i32>().is_ok(),
                a.reverse_bits(),
                a.swap_bytes(),
            ));
        }
    }
    {
        let mut h = H::n("text");
        let al = ['a', 'b', ' ', 'ß', 'é', '\n', '\r', '1', '-', '.', '𝄞'];
        for _ in 0..60000 {
            let s: String = (0..r() % 9).map(|_| al[(r() % 11) as usize]).collect();
            let t: String = (0..1 + r() % 2).map(|_| al[(r() % 11) as usize]).collect();
            let t = t.as_str();
            let mut o = String::new();
            write!(
                o,
                "{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}",
                s.find(t),
                s.rfind(t),
                s.split(t).collect::<Vec<_>>(),
                s.rsplitn(2, t).collect::<Vec<_>>(),
                s.lines().collect::<Vec<_>>(),
                s.matches(t).count(),
                s.replace(t, "x"),
                s.split_once(t)
            )
            .unwrap();
            write!(
                o,
                "{:?}{:?}{:?}{:?}{:>7}{:^7.3}{:?}{:?}{:?}{:?}",
                s.trim_matches('a'),
                s.split_inclusive(t).collect::<Vec<_>>(),
                s.as_str().cmp(t),
                s.parse::<i8>(),
                s,
                s,
                s.parse::<f32>(),
                s.split_terminator(t).count(),
                s.char_indices().rev().next(),
                String::from_utf8_lossy(&s.as_bytes()[..s.len() / 2])
            )
            .unwrap();
            h.a(o);
        }
    }
    {
        let mut h = H::n("lists");
        for _ in 0..20000 {
            let mut a: Vec<(u8, u32)> = (0..r() % 70).enumerate().map(|(i, _)| ((r() % 16) as u8, i as u32)).collect();
            let b = a.clone();
            let k = (r() % 16) as u8;
            h.a(a.binary_search_by_key(&k, |x| x.0));
            h.a(a.partition_point(|x| x.0 < k));
            a.sort_by_key(|x| x.0);
            h.a(&a);
            h.a(a.binary_search_by_key(&k, |x| x.0));
            let mut c = b.clone();
            c.sort_unstable_by_key(|x| x.0);
            h.a(&c);
            let mut d = b.clone();
            d.dedup_by_key(|x| x.0);
            d.retain(|x| x.0 != k);
            h.a(&d);
            if !b.is_empty() {
                let mut e = b.clone();
                let m = (r() as usize) % b.len();
                e.select_nth_unstable_by_key(m, |x| x.0);
                h.a(&e);
                e.rotate_left(m);
                h.a(e.chunks(3).map(|x| x.len()).sum::<usize>());
                h.a(b.iter().min_by_key(|x| x.0));
                h.a(b.iter().max_by_key(|x| x.0));
                let mut q: std::collections::BinaryHeap<_> = b.iter().copied().collect();
                q.pop();
                h.a(q.into_vec());
            }
        }
    }
    {
        let mut h = H::n("sums");
        for p in w.chunks(7) {
            h.a(p.iter().sum::<f32>().to_bits());
            h.a(p.iter().product::<f32>().to_bits());
        }
        let e: [f64; 0] = [];
        h.a(e.iter().sum::<f64>().to_bits());
        let mut v: Vec<u32> = vec![];
        for i in 0..100 {
            v.push(i);
            h.a(v.capacity());
        }
        let mut s = String::new();
        for _ in 0..100 {
            s.push('a');
            h.a(s.capacity());
        }
        h.a(std::time::Duration::from_secs_f64(1.234567891).as_nanos());
        h.a(format!("{:?}", std::time::Duration::from_nanos(1234567)));
    }
}
