//! The draws of Python's `random.Random`, which the first runs of these measurements used,
//! so that the programs in Rust draw the same records from the same seed.
//! The algorithms are those of CPython 3.13: https://github.com/python/cpython/blob/v3.13.0/Lib/random.py

use rand_mt::Mt;

/// `random.Random(seed)` for a seed below 2³², which Python passes to `init_by_array` as one word.
pub struct PythonRandom {
    generator: Mt,
    next_gaussian: Option<f64>,
}

impl PythonRandom {
    pub fn new(seed: u32) -> Self {
        Self {
            generator: Mt::new_with_key([seed]),
            next_gaussian: None,
        }
    }

    /// `random()`: 53 bits from two words, as `genrand_res53` of the reference Mersenne Twister.
    pub fn random(&mut self) -> f64 {
        let a = self.generator.next_u32() >> 5;
        let b = self.generator.next_u32() >> 6;
        (f64::from(a) * 67_108_864.0 + f64::from(b)) * (1.0 / 9_007_199_254_740_992.0)
    }

    /// `getrandbits(k)`: words of 32 bits from the least significant, the last one shifted.
    pub fn bits(&mut self, count: u32) -> u64 {
        assert!((1..=64).contains(&count));
        let mut result = 0u64;
        let mut remaining = count;
        let mut shift = 0;
        while remaining > 0 {
            let mut word = self.generator.next_u32();
            if remaining < 32 {
                word >>= 32 - remaining;
            }
            result |= u64::from(word) << shift;
            shift += 32;
            remaining = remaining.saturating_sub(32);
        }
        result
    }

    /// `randrange(n)`: `getrandbits` of the length of n, drawn again until below n.
    pub fn below(&mut self, n: u64) -> u64 {
        let length = u64::BITS - n.leading_zeros();
        loop {
            let draw = self.bits(length);
            if draw < n {
                return draw;
            }
        }
    }

    /// `gauss(mu, sigma)`: Box–Muller, which keeps the second value for the next call.
    pub fn gauss(&mut self, mu: f64, sigma: f64) -> f64 {
        let z = if let Some(z) = self.next_gaussian.take() {
            z
        } else {
            let angle = self.random() * std::f64::consts::TAU;
            let radius = (-2.0 * (1.0 - self.random()).ln()).sqrt();
            self.next_gaussian = Some(angle.sin() * radius);
            angle.cos() * radius
        };
        mu + z * sigma
    }

    /// `uniform(a, b)`.
    pub fn uniform(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.random()
    }
}

#[cfg(test)]
mod tests {
    use super::PythonRandom;

    /// The first draws of `random.Random(137)` in CPython 3.13:
    /// random(), getrandbits(41), randrange(4), gauss(0, 1) twice, randrange(1 << 40).
    #[test]
    fn draws_as_python_does() {
        let mut random = PythonRandom::new(137);
        assert_eq!(
            random.random().to_bits(),
            0.072_366_574_269_470_8_f64.to_bits()
        );
        assert_eq!(random.bits(41), 714_725_916_281);
        assert_eq!(random.below(4), 1);
        assert_eq!(
            random.gauss(0.0, 1.0).to_bits(),
            0.110_754_495_313_023_92_f64.to_bits()
        );
        assert_eq!(
            random.gauss(0.0, 1.0).to_bits(),
            0.919_533_171_901_599_1_f64.to_bits()
        );
        assert_eq!(random.below(1 << 40), 892_582_872_116);
    }
}
