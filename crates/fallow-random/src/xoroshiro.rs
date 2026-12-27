//! Xoroshiro128++ with vanilla's seed upgrade.

use md5::{Digest, Md5};

const GOLDEN_RATIO_64: i64 = -7_046_029_254_386_353_131;
const SILVER_RATIO_64: i64 = 7_640_891_576_956_012_809;

/// The Stafford 13 mix of a 64-bit seed.
#[inline]
const fn mix_stafford13(z: i64) -> i64 {
    let z = (z ^ (z.cast_unsigned() >> 30).cast_signed()).wrapping_mul(-4_658_895_280_553_007_687);
    let z = (z ^ (z.cast_unsigned() >> 27).cast_signed()).wrapping_mul(-7_723_592_293_110_705_685);
    z ^ (z.cast_unsigned() >> 31).cast_signed()
}

/// The MD5 of the name as two big-endian longs, which vanilla seeds a named source with.
#[must_use]
pub fn hash_of(name: &str) -> (i64, i64) {
    let digest = Md5::digest(name.as_bytes());
    let half = |at: usize| {
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(digest.get(at..at + 8).unwrap_or(&[0; 8]));
        i64::from_be_bytes(bytes)
    };
    (half(0), half(8))
}

/// The generator of `XoroshiroRandomSource`.
///
/// ```
/// use fallow_random::Xoroshiro128;
///
/// let mut random = Xoroshiro128::new(3);
/// let again = Xoroshiro128::keyed(3, None);
/// assert_eq!(random.halves(), again.halves());
/// assert!(random.int_below(10) < 10);
/// ```
#[derive(Clone, Debug)]
pub struct Xoroshiro128 {
    lo: i64,
    hi: i64,
}

impl Xoroshiro128 {
    /// `new XoroshiroRandomSource(seed)`.
    #[must_use]
    pub fn new(seed: i64) -> Self {
        Self::keyed(seed, None)
    }

    /// The source of a random sequence: the seed, and the name of the sequence if it
    /// takes part.
    #[must_use]
    pub fn keyed(seed: i64, name: Option<&str>) -> Self {
        let lo = seed ^ SILVER_RATIO_64;
        let hi = lo.wrapping_add(GOLDEN_RATIO_64);
        let (a, b) = name.map_or((0, 0), hash_of);
        Self::from_halves(mix_stafford13(lo ^ a), mix_stafford13(hi ^ b))
    }

    /// `new XoroshiroRandomSource(lo, hi)`: a zero state becomes vanilla's fixed state.
    #[inline]
    #[must_use]
    pub const fn from_halves(lo: i64, hi: i64) -> Self {
        if lo | hi == 0 {
            Self {
                lo: GOLDEN_RATIO_64,
                hi: SILVER_RATIO_64,
            }
        } else {
            Self { lo, hi }
        }
    }

    /// The state, which [`from_halves`](Self::from_halves) takes back.
    #[inline]
    #[must_use]
    pub const fn halves(&self) -> (i64, i64) {
        (self.lo, self.hi)
    }

    /// The next 64 bits.
    #[inline]
    pub const fn next_long(&mut self) -> i64 {
        let (l, m) = (self.lo, self.hi);
        let n = l.wrapping_add(m).rotate_left(17).wrapping_add(l);
        let m = m ^ l;
        self.lo = l.rotate_left(49) ^ m ^ (m << 21);
        self.hi = m.rotate_left(28);
        n
    }

    /// The low 32 of the next 64 bits.
    #[inline]
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Java keeps the low 32 bits"
    )]
    const fn next_unsigned(&mut self) -> u32 {
        self.next_long() as u32
    }

    /// `nextInt(bound)`: a value in `0..bound`. A `bound` of zero or less gives 0 and
    /// draws nothing.
    #[inline]
    pub fn int_below(&mut self, bound: i32) -> i32 {
        if bound <= 0 {
            return 0;
        }
        let bound = u64::from(bound.cast_unsigned());
        let mut m = u64::from(self.next_unsigned()) * bound;
        if m & 0xFFFF_FFFF < bound {
            let threshold = (1 << 32) % bound;
            while m & 0xFFFF_FFFF < threshold {
                m = u64::from(self.next_unsigned()) * bound;
            }
        }
        (m >> 32) as i32
    }
}
