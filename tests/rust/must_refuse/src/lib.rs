#![allow(dead_code)]

use std::collections::HashMap;

fn assembly(x: u64) -> u64 {
    let y: u64;
    unsafe { std::arch::asm!("mov {}, {}", out(reg) y, in(reg) x) };
    y
}

unsafe extern "C" {
    fn getppid() -> i32;
}

fn other_language(x: i32) -> i32 {
    unsafe { getppid() * 0 + x }
}

fn threads(x: u32) -> u32 {
    std::thread::spawn(move || x).join().unwrap()
}

fn clock(x: u32) -> u32 {
    std::time::Instant::now().elapsed().as_secs() as u32 * 0 + x
}

fn environment(x: u32) -> u32 {
    std::env::var("NO_SUCH_VARIABLE").map_or(x, |_| 0)
}

fn file(x: u32) -> u32 {
    std::fs::read("/nowhere").map_or(x, |_| 0)
}

fn random_order(x: u32) -> u32 {
    HashMap::from([(x, x)])[&x]
}

fn caught(x: u32) -> u32 {
    std::panic::catch_unwind(|| if x > 3 { panic!() } else { x }).unwrap_or(0)
}

#[cfg(target_arch = "x86_64")]
fn simd(x: i32) -> i32 {
    use std::arch::x86_64::*;
    unsafe { _mm_cvtsi128_si32(_mm_sad_epu8(_mm_set_epi32(0, 0, 0, x), _mm_setzero_si128())) }
}

#[cfg(target_arch = "aarch64")]
fn simd(x: i32) -> i32 {
    use std::arch::aarch64::*;
    unsafe { vget_lane_u8::<0>(vrhadd_u8(vdup_n_u8(x as u8), vdup_n_u8(x as u8))) as i32 }
}

// Kani 0.68 calculates `%` for floats wrong.
fn minutes(x: f64) -> f64 {
    x % 60.0
}

fn angle(x: f64) -> f64 {
    x.rem_euclid(360.0)
}

// The rules hold when nothing goes wrong. But something can, and then nothing is certain.
fn late(x: u32) -> u32 {
    100 / x
}

#[cfg(feature = "holdsup")]
mod refused_proof;
