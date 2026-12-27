//! The Xoroshiro source of world generation, over the generator of `fallow-random`.

use crate::math::java;
use fallow_random::{Xoroshiro128, hash_of};

use super::gaussian::next_gaussian;
use super::support::get_seed;
use super::{PositionalFactory, RandomSource};

/// The Xoroshiro random source.
#[derive(Clone, Debug)]
pub struct XoroshiroRandom {
    source: Xoroshiro128,
    gaussian: Option<f64>,
}

impl XoroshiroRandom {
    /// `new XoroshiroRandomSource(seed)`.
    #[must_use]
    pub fn new(seed: i64) -> Self {
        Self::from_source(Xoroshiro128::new(seed))
    }

    /// `new XoroshiroRandomSource(lo, hi)`: a zero state becomes vanilla's fixed state.
    #[must_use]
    pub fn from_halves(lo: i64, hi: i64) -> Self {
        Self::from_source(Xoroshiro128::from_halves(lo, hi))
    }

    fn from_source(source: Xoroshiro128) -> Self {
        Self {
            source,
            gaussian: None,
        }
    }

    /// The next `bits` bits.
    fn next_bits(&mut self, bits: u32) -> i64 {
        (self.source.next_long().cast_unsigned() >> (64 - bits)).cast_signed()
    }
}

impl RandomSource for XoroshiroRandom {
    type Factory = XoroshiroFactory;

    fn next_int(&mut self) -> i32 {
        java::l2i(self.source.next_long())
    }

    fn next_int_bounded(&mut self, bound: i32) -> i32 {
        self.source.int_below(bound)
    }

    fn next_long(&mut self) -> i64 {
        self.source.next_long()
    }

    fn next_boolean(&mut self) -> bool {
        self.source.next_long() & 1 != 0
    }

    fn next_float(&mut self) -> f32 {
        java::l2f(self.next_bits(24)) * 5.960_464_5e-8
    }

    fn next_double(&mut self) -> f64 {
        java::l2d(self.next_bits(53)) * 1.110_223_024_625_156_5e-16
    }

    fn next_gaussian(&mut self) -> f64 {
        let mut cache = self.gaussian.take();
        let value = next_gaussian(&mut cache, || self.next_double());
        self.gaussian = cache;
        value
    }

    fn set_seed(&mut self, seed: i64) {
        *self = Self::new(seed);
    }

    fn fork(&mut self) -> Self {
        let lo = self.source.next_long();
        let hi = self.source.next_long();
        Self::from_halves(lo, hi)
    }

    fn fork_positional(&mut self) -> XoroshiroFactory {
        let lo = self.source.next_long();
        let hi = self.source.next_long();
        XoroshiroFactory { lo, hi }
    }

    fn consume_count(&mut self, count: usize) {
        for _ in 0..count {
            self.source.next_long();
        }
    }
}

/// The positional factory of the Xoroshiro source.
#[derive(Clone, Copy, Debug)]
pub struct XoroshiroFactory {
    lo: i64,
    hi: i64,
}

impl XoroshiroFactory {
    /// A factory from the two halves of its seed.
    #[must_use]
    pub fn new(lo: i64, hi: i64) -> Self {
        Self { lo, hi }
    }
}

impl PositionalFactory for XoroshiroFactory {
    type Source = XoroshiroRandom;

    fn at(&self, x: i32, y: i32, z: i32) -> XoroshiroRandom {
        XoroshiroRandom::from_halves(get_seed(x, y, z) ^ self.lo, self.hi)
    }

    fn with_hash_of(&self, name: &str) -> XoroshiroRandom {
        let (lo, hi) = hash_of(name);
        XoroshiroRandom::from_halves(lo ^ self.lo, hi ^ self.hi)
    }

    fn with_seed(&self, seed: i64) -> XoroshiroRandom {
        XoroshiroRandom::from_halves(seed ^ self.lo, seed ^ self.hi)
    }
}
