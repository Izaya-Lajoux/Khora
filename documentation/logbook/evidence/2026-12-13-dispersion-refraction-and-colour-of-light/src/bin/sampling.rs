//! Draw the wavelengths uniformly, or by the emitted light.
//!
//! A white surface lit by a red dwarf of 3 000 K. Its CIE XYZ values are estimated with
//! 4 wavelengths per path (one hero and three companions shifted by 1/4 in the random number),
//! in two ways:
//! - uniformly over [360, 830] nm;
//! - by B(λ, T) × (x̄ + ȳ + z̄)(λ), the emitted light as the observer sees it,
//!   by inversion of its cumulative distribution.
//!
//! Each estimate divides by the density: both are unbiased.
//! The program compares the error of the chromaticity x, y over 64 paths per pixel,
//! over 20 000 pixels, with the seed 137.
//!
//! The draws reproduce those of `numpy.random.default_rng(137).random`, which the first run used:
//! the seed goes through the `SeedSequence` of NumPy, then PCG64, and a double takes the 53 high
//! bits of each output.

use rand_core::Rng;
use rand_pcg::Pcg64;

/// The CIE 1931 2° standard observer at 1 nm, from 360 to 830 nm, as colour-science 0.4.7 holds
/// it, taken from the Colour & Vision Research Laboratory: http://cvrl.ioo.ucl.ac.uk/cie.htm
const OBSERVER: &str = include_str!("../../cie-1931-2-degree-standard-observer.csv");

const TEMPERATURE: f64 = 3000.0; // K
const PIXELS: usize = 20_000;
const PATHS: usize = 64;
const WAVELENGTHS_PER_PATH: usize = 4;

/// The `SeedSequence` of NumPy, for an entropy of one 32-bit word and no spawn key:
/// https://github.com/numpy/numpy/blob/main/numpy/random/bit_generator.pyx
fn seed_sequence_state(entropy: u32) -> [u64; 4] {
    const POOL_SIZE: usize = 4;
    const INIT_A: u32 = 0x43b0_d7e5;
    const MULT_A: u32 = 0x931e_8875;
    const INIT_B: u32 = 0x8b51_f9dd;
    const MULT_B: u32 = 0x58f3_8ded;
    const MIX_MULT_L: u32 = 0xca01_f9dd;
    const MIX_MULT_R: u32 = 0x4973_f715;
    const XSHIFT: u32 = 16;

    let mut hash_constant = INIT_A;
    let mut hashmix = |value: u32| {
        let mut value = value ^ hash_constant;
        hash_constant = hash_constant.wrapping_mul(MULT_A);
        value = value.wrapping_mul(hash_constant);
        value ^ (value >> XSHIFT)
    };
    let mix = |x: u32, y: u32| {
        let result = MIX_MULT_L
            .wrapping_mul(x)
            .wrapping_sub(MIX_MULT_R.wrapping_mul(y));
        result ^ (result >> XSHIFT)
    };
    let mut pool = [0u32; POOL_SIZE];
    for (i, word) in pool.iter_mut().enumerate() {
        *word = hashmix(if i == 0 { entropy } else { 0 });
    }
    for source in 0..POOL_SIZE {
        for destination in 0..POOL_SIZE {
            if source != destination {
                pool[destination] = mix(pool[destination], hashmix(pool[source]));
            }
        }
    }
    // generate_state(4, uint64): eight 32-bit words, read as four little-endian 64-bit words.
    let mut hash_constant = INIT_B;
    let mut words = [0u32; 8];
    for (i, word) in words.iter_mut().enumerate() {
        let mut value = pool[i % POOL_SIZE] ^ hash_constant;
        hash_constant = hash_constant.wrapping_mul(MULT_B);
        value = value.wrapping_mul(hash_constant);
        *word = value ^ (value >> XSHIFT);
    }
    std::array::from_fn(|i| u64::from(words[2 * i]) | (u64::from(words[2 * i + 1]) << 32))
}

/// `numpy.random.default_rng(seed)`: PCG64 seeded with the state of the `SeedSequence`.
fn numpy_default_generator(seed: u32) -> Pcg64 {
    let state = seed_sequence_state(seed);
    let initial_state = (u128::from(state[0]) << 64) | u128::from(state[1]);
    let stream = (u128::from(state[2]) << 64) | u128::from(state[3]);
    Pcg64::new(initial_state, stream)
}

/// A double in [0, 1), as `Generator.random` draws it: the 53 high bits of one output.
fn next_double(generator: &mut Pcg64) -> f64 {
    (generator.next_u64() >> 11) as f64 * (1.0 / 9_007_199_254_740_992.0)
}

/// Planck's law, spectral radiance by wavelength, with the constants of the SI.
fn planck(wavelength_nanometres: f64, temperature: f64) -> f64 {
    let (h, c, k) = (6.626_070_15e-34, 2.997_924_58e8, 1.380_649e-23);
    let wavelength = wavelength_nanometres * 1e-9;
    2.0 * h * c * c / wavelength.powi(5) / (h * c / (wavelength * k * temperature)).exp_m1()
}

struct Table {
    emitted: Vec<f64>,
    observer: Vec<[f64; 3]>,
    reference: [f64; 3],
    density: Vec<f64>,
    cumulative: Vec<f64>,
}

fn table() -> Table {
    let rows: Vec<(f64, [f64; 3])> = OBSERVER
        .lines()
        .skip(1)
        .map(|line| {
            let values: Vec<f64> = line
                .split(',')
                .map(|field| field.parse().unwrap())
                .collect();
            (values[0], [values[1], values[2], values[3]])
        })
        .collect();
    let emitted: Vec<f64> = rows
        .iter()
        .map(|(wavelength, _)| planck(*wavelength, TEMPERATURE))
        .collect();
    let observer: Vec<[f64; 3]> = rows.iter().map(|(_, functions)| *functions).collect();
    let reference = std::array::from_fn(|k| {
        emitted
            .iter()
            .zip(&observer)
            .map(|(e, functions)| e * functions[k])
            .sum()
    });
    let target: Vec<f64> = emitted
        .iter()
        .zip(&observer)
        .map(|(e, functions)| e * functions.iter().sum::<f64>())
        .collect();
    let total: f64 = target.iter().sum();
    let density: Vec<f64> = target.iter().map(|t| t / total).collect();
    let cumulative = density
        .iter()
        .scan(0.0, |sum, d| {
            *sum += d;
            Some(*sum)
        })
        .collect();
    Table {
        emitted,
        observer,
        reference,
        density,
        cumulative,
    }
}

fn chromaticity(xyz: [f64; 3]) -> [f64; 2] {
    let sum: f64 = xyz.iter().sum();
    [xyz[0] / sum, xyz[1] / sum]
}

/// Root mean square error of the chromaticity, and norm of the relative bias of XYZ.
fn estimate(generator: &mut Pcg64, table: &Table, by_emitted_light: bool) -> (f64, f64) {
    let count = table.emitted.len();
    let reference_xy = chromaticity(table.reference);
    let mut squared_errors = 0.0;
    let mut mean = [0.0; 3];
    for _ in 0..PIXELS {
        let mut sum = [0.0; 3];
        for _ in 0..PATHS {
            let hero = next_double(generator);
            for companion in 0..WAVELENGTHS_PER_PATH {
                let mut u = hero + companion as f64 / WAVELENGTHS_PER_PATH as f64;
                if u >= 1.0 {
                    u -= 1.0;
                }
                let (index, density) = if by_emitted_light {
                    // numpy.searchsorted, side "left": the first index whose value is at least u.
                    let index = table.cumulative.partition_point(|c| *c < u).min(count - 1);
                    (index, table.density[index])
                } else {
                    (
                        ((u * count as f64) as usize).min(count - 1),
                        1.0 / count as f64,
                    )
                };
                for k in 0..3 {
                    sum[k] += table.emitted[index] * table.observer[index][k] / density;
                }
            }
        }
        let samples = (PATHS * WAVELENGTHS_PER_PATH) as f64;
        let estimate: [f64; 3] = std::array::from_fn(|k| sum[k] / samples);
        let xy = chromaticity(estimate);
        squared_errors += (xy[0] - reference_xy[0]).powi(2) + (xy[1] - reference_xy[1]).powi(2);
        for k in 0..3 {
            mean[k] += estimate[k] / PIXELS as f64;
        }
    }
    let bias = (0..3)
        .map(|k| (mean[k] / table.reference[k] - 1.0).powi(2))
        .sum::<f64>()
        .sqrt();
    ((squared_errors / PIXELS as f64).sqrt(), bias)
}

fn main() {
    let table = table();
    let reference_xy = chromaticity(table.reference);
    println!(
        "reference 3 000 K: x = {:.4}, y = {:.4}",
        reference_xy[0], reference_xy[1]
    );
    let mut generator = numpy_default_generator(137);
    let mut errors = [0.0; 2];
    for (i, (name, by_emitted_light)) in [("uniform", false), ("by the emitted light", true)]
        .into_iter()
        .enumerate()
    {
        let (error, bias) = estimate(&mut generator, &table, by_emitted_light);
        errors[i] = error;
        println!(
            "{name}: root mean square error of chromaticity {error:.5}; relative bias of XYZ {bias:.1e}"
        );
    }
    println!(
        "ratio of the errors, uniform / emitted: {:.1}",
        errors[0] / errors[1]
    );
}
