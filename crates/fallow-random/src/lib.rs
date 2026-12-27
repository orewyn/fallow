//! The generators that vanilla draws its numbers from: Java's 48-bit linear congruential
//! generator, with how a bounded integer and a float come from its bits, and
//! Xoroshiro128++.
//!
//! ```
//! use fallow_random::Lcg48;
//!
//! let mut random = Lcg48::new(42);
//! assert_eq!(random.int_below(10), 0);
//! ```
#![no_std]
#![forbid(unsafe_code)]

mod xoroshiro;

pub use xoroshiro::{Xoroshiro128, hash_of};

const MULTIPLIER: i64 = 0x5_DEEC_E66D;
const MASK: i64 = (1 << 48) - 1;

/// The generator of `new java.util.Random(seed)`.
#[derive(Clone, Debug)]
pub struct Lcg48 {
    state: i64,
}

impl Lcg48 {
    /// The generator for `seed`.
    #[inline]
    #[must_use]
    pub const fn new(seed: i64) -> Self {
        Self {
            state: (seed ^ MULTIPLIER) & MASK,
        }
    }

    /// The top `bits`, at most 32, of the next state.
    #[inline]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Java keeps the low 32 bits"
    )]
    pub const fn next(&mut self, bits: u32) -> i32 {
        self.state = self.state.wrapping_mul(MULTIPLIER).wrapping_add(0xB) & MASK;
        (self.state >> (48 - bits)) as i32
    }

    /// A value in `0..bound`, as [`int_below`].
    #[inline]
    pub fn int_below(&mut self, bound: i32) -> i32 {
        int_below(|bits| self.next(bits), bound)
    }

    /// A value in `[0, 1)`, as [`float`].
    #[inline]
    pub fn float(&mut self) -> f32 {
        float(|bits| self.next(bits))
    }
}

/// Java's `nextInt(bound)` over a source that gives `bits` random bits. A `bound` of zero
/// or less gives 0 and draws nothing.
#[inline]
pub fn int_below(mut next: impl FnMut(u32) -> i32, bound: i32) -> i32 {
    if bound <= 0 {
        return 0;
    }
    if bound & (bound - 1) == 0 {
        #[expect(clippy::cast_possible_truncation, reason = "below the bound")]
        let value = ((i64::from(bound) * i64::from(next(31))) >> 31) as i32;
        return value;
    }
    loop {
        let bits = next(31);
        let value = bits % bound;
        if bits.wrapping_sub(value).wrapping_add(bound - 1) >= 0 {
            return value;
        }
    }
}

/// Java's `nextFloat()` over a source that gives `bits` random bits.
#[inline]
pub fn float(mut next: impl FnMut(u32) -> i32) -> f32 {
    #[expect(clippy::cast_precision_loss, reason = "24 bits are exact")]
    let bits = next(24) as f32;
    bits * 5.960_464_5e-8
}
