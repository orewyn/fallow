//! The draws of the legacy random source, which the worldgen source shares: each reads the bits that
//! the generator's own `next(bits)` gives.

/// Writes the draws of [`RandomSource`](super::RandomSource) for a generator with a method
/// `next(bits)` and a field `gaussian`.
macro_rules! legacy_draws {
    () => {
        fn next_int(&mut self) -> i32 {
            self.next(32)
        }

        fn next_int_bounded(&mut self, bound: i32) -> i32 {
            fallow_random::int_below(|bits| self.next(bits), bound)
        }

        fn next_long(&mut self) -> i64 {
            let high = i64::from(self.next(32)) << 32;
            high.wrapping_add(i64::from(self.next(32)))
        }

        fn next_boolean(&mut self) -> bool {
            self.next(1) != 0
        }

        fn next_float(&mut self) -> f32 {
            fallow_random::float(|bits| self.next(bits))
        }

        fn next_double(&mut self) -> f64 {
            let high = i64::from(self.next(26)) << 27;
            java::l2d(high + i64::from(self.next(27))) * 1.110_223_024_625_156_5e-16
        }

        fn next_gaussian(&mut self) -> f64 {
            let mut cache = self.gaussian.take();
            let value = next_gaussian(&mut cache, || self.next_double());
            self.gaussian = cache;
            value
        }
    };
}

pub(super) use legacy_draws;
