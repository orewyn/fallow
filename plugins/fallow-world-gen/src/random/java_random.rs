//! `java.util.Random`, which a few worldgen steps use directly.

use super::{LegacyRandom, RandomSource};

/// Java's random generator: the draws of [`LegacyRandom`] as methods of its own.
#[derive(Clone, Debug)]
pub struct JavaRandom(LegacyRandom);

impl JavaRandom {
    /// `new Random(seed)`.
    #[must_use]
    pub fn new(seed: i64) -> Self {
        Self(LegacyRandom::new(seed))
    }

    /// `next(bits)`.
    pub fn next(&mut self, bits: u32) -> i32 {
        self.0.next(bits)
    }

    /// A random integer.
    pub fn next_int(&mut self) -> i32 {
        self.0.next_int()
    }

    /// A random float.
    pub fn next_float(&mut self) -> f32 {
        self.0.next_float()
    }

    /// A random long.
    pub fn next_long(&mut self) -> i64 {
        self.0.next_long()
    }

    /// A random double.
    pub fn next_double(&mut self) -> f64 {
        self.0.next_double()
    }

    /// A random Gaussian.
    pub fn next_gaussian(&mut self) -> f64 {
        self.0.next_gaussian()
    }
}
