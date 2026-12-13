//! Generate a star from its key, or read it from memory: the cost per star.
//!
//! Reading sums 2²⁴ positions of three binary32 (12 bytes each, 192 MiB), more than the caches.
//! Generating, for each key: two calls of Philox4x32-10 (Salmon and others, 2011,
//! https://doi.org/10.1145/2063384.2063405) draw six elements of orbit; the equation of Kepler,
//! solved by five steps of Newton at the date t, gives the position, rotated in space.
//! It is a lower bound of the cost of a galactic torus. One core; the fastest of five passes.
//!
//! Each pass runs twice: with the arithmetic of IEEE 754 as written, then with the algebraic
//! operations of Rust, which let the compiler reassociate and fuse, as `-ffast-math` lets a
//! C compiler do: https://doc.rust-lang.org/std/primitive.f32.html#algebraic-operators
//! The first run built the program with `-march=native`; the how-to guide passes
//! `-C target-cpu=native`, its counterpart for rustc.

use std::hint::black_box;
use std::time::Instant;

const STARS: u32 = 1 << 24;
const PASSES: usize = 5;

/// Philox4x32-10, with its multipliers and its Weyl constants.
fn philox(counter: &mut [u32; 4], mut key0: u32, mut key1: u32) {
    for _ in 0..10 {
        let product0 = u64::from(0xD251_1F53_u32) * u64::from(counter[0]);
        let product1 = u64::from(0xCD9E_8D57_u32) * u64::from(counter[2]);
        let next = [
            (product1 >> 32) as u32 ^ counter[1] ^ key0,
            product1 as u32,
            (product0 >> 32) as u32 ^ counter[3] ^ key1,
            product0 as u32,
        ];
        *counter = next;
        key0 = key0.wrapping_add(0x9E37_79B9);
        key1 = key1.wrapping_add(0xBB67_AE85);
    }
}

/// A binary32 in [0, 1) from the 24 high bits of a draw.
fn unit(draw: u32) -> f32 {
    (draw >> 8) as f32 * (1.0 / 16_777_216.0)
}

/// The arithmetic of the generation: strict IEEE 754, or the algebraic operations.
trait Arithmetic {
    fn add(a: f32, b: f32) -> f32;
    fn sub(a: f32, b: f32) -> f32;
    fn mul(a: f32, b: f32) -> f32;
    fn div(a: f32, b: f32) -> f32;
}

struct Strict;
impl Arithmetic for Strict {
    fn add(a: f32, b: f32) -> f32 {
        a + b
    }
    fn sub(a: f32, b: f32) -> f32 {
        a - b
    }
    fn mul(a: f32, b: f32) -> f32 {
        a * b
    }
    fn div(a: f32, b: f32) -> f32 {
        a / b
    }
}

struct Algebraic;
impl Arithmetic for Algebraic {
    fn add(a: f32, b: f32) -> f32 {
        a.algebraic_add(b)
    }
    fn sub(a: f32, b: f32) -> f32 {
        a.algebraic_sub(b)
    }
    fn mul(a: f32, b: f32) -> f32 {
        a.algebraic_mul(b)
    }
    fn div(a: f32, b: f32) -> f32 {
        a.algebraic_div(b)
    }
}

#[inline]
fn generate<A: Arithmetic>(key: u32, t: f32) -> [f32; 3] {
    let (add, sub, mul, div) = (A::add, A::sub, A::mul, A::div);
    let mut a = [key, 0, 0, 0];
    let mut b = [key, 1, 0, 0];
    philox(&mut a, 137, 0);
    philox(&mut b, 137, 0);
    // 6.2831853f in the first run in C, the same binary32 as τ.
    let turn = std::f32::consts::TAU;
    let semi_major_axis = add(1.0, mul(9.0, unit(a[0])));
    let e = mul(0.6, unit(a[1]));
    let inclination = mul(0.2, unit(a[2]));
    let node = mul(turn, unit(a[3]));
    let periapsis = mul(turn, unit(b[0]));
    let mean_anomaly_at_start = mul(turn, unit(b[1]));
    let m = add(
        mean_anomaly_at_start,
        div(t, mul(semi_major_axis, semi_major_axis.sqrt())),
    );
    let mut eccentric = m;
    for _ in 0..5 {
        eccentric = sub(
            eccentric,
            div(
                sub(sub(eccentric, mul(e, eccentric.sin())), m),
                sub(1.0, mul(e, eccentric.cos())),
            ),
        );
    }
    let x = mul(semi_major_axis, sub(eccentric.cos(), e));
    let y = mul(
        mul(semi_major_axis, sub(1.0, mul(e, e)).sqrt()),
        eccentric.sin(),
    );
    let (cos_w, sin_w) = (periapsis.cos(), periapsis.sin());
    let (cos_n, sin_n) = (node.cos(), node.sin());
    let (cos_i, sin_i) = (inclination.cos(), inclination.sin());
    let x_plane = sub(mul(cos_w, x), mul(sin_w, y));
    let y_plane = add(mul(sin_w, x), mul(cos_w, y));
    [
        sub(mul(cos_n, x_plane), mul(mul(sin_n, cos_i), y_plane)),
        add(mul(sin_n, x_plane), mul(mul(cos_n, cos_i), y_plane)),
        mul(sin_i, y_plane),
    ]
}

/// The fastest of the passes, in seconds, for reading and for generating.
fn measure<A: Arithmetic>(positions: &[f32]) -> (f64, f64) {
    let (mut best_read, mut best_generate) = (f64::INFINITY, f64::INFINITY);
    for _ in 0..PASSES {
        let start = Instant::now();
        let mut sums = [0.0_f32; 3];
        for star in positions.as_chunks::<3>().0 {
            for k in 0..3 {
                sums[k] = A::add(sums[k], star[k]);
            }
        }
        black_box(sums);
        best_read = best_read.min(start.elapsed().as_secs_f64());

        let start = Instant::now();
        let mut sums = [0.0_f32; 3];
        for key in 0..STARS {
            let position = generate::<A>(black_box(key), 1000.0);
            for k in 0..3 {
                sums[k] = A::add(sums[k], position[k]);
            }
        }
        black_box(sums);
        best_generate = best_generate.min(start.elapsed().as_secs_f64());
    }
    (best_read, best_generate)
}

fn main() {
    let positions: Vec<f32> = (0..STARS as usize * 3).map(|i| (i & 1023) as f32).collect();
    println!("stars: {STARS}");
    let stars = f64::from(STARS);
    for (name, (read, generated)) in [
        ("IEEE 754 arithmetic", measure::<Strict>(&positions)),
        ("algebraic operations", measure::<Algebraic>(&positions)),
    ] {
        println!("## {name}");
        println!(
            "read 12 bytes per star: {:.3} ns per star ({:.2} GB/s)",
            read / stars * 1e9,
            12.0 * stars / read / 1e9
        );
        println!(
            "generate from the key: {:.3} ns per star",
            generated / stars * 1e9
        );
        println!("ratio generate / read: {:.1}", generated / read);
    }
}
