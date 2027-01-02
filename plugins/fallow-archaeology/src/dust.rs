//! The strokes of one block, as vanilla's `BrushableBlockEntity` counts them.

/// The strokes that bring the item out.
const STROKES: u8 = 10;
/// Ticks before the same block takes another stroke.
const COOLDOWN: u64 = 10;
/// Ticks without a stroke before the block starts to settle.
const PATIENCE: u64 = 40;
/// Ticks between the steps of a settling block, and the strokes that each takes.
const SETTLE_EVERY: u64 = 4;
const SETTLE_BY: u8 = 2;

/// The progress of one block. It is not saved, as in vanilla.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Dust {
    strokes: u8,
    ready_at: u64,
    settles_at: u64,
}

impl Dust {
    /// A brush on the block at the tick `now`. Returns whether it is a stroke; a touch within
    /// the cooldown only keeps the block from settling.
    pub(crate) const fn touch(&mut self, now: u64) -> bool {
        self.settles_at = now + PATIENCE;
        now >= self.ready_at
    }

    /// Counts the stroke of the tick `now`. Returns whether the block is brushed clean.
    pub(crate) const fn stroke(&mut self, now: u64) -> bool {
        self.ready_at = now + COOLDOWN;
        self.strokes += 1;
        self.strokes >= STROKES
    }

    /// Takes strokes away from a block that was left alone. Returns whether it did.
    pub(crate) const fn settle(&mut self, now: u64) -> bool {
        if now < self.settles_at {
            return false;
        }
        self.strokes = self.strokes.saturating_sub(SETTLE_BY);
        self.settles_at = now + SETTLE_EVERY;
        true
    }

    /// Whether the block has no stroke left.
    pub(crate) const fn is_clean(&self) -> bool {
        self.strokes == 0
    }

    /// The `dusted` value of a block with these strokes.
    pub(crate) const fn dusted(&self) -> u8 {
        match self.strokes {
            0 => 0,
            1..3 => 1,
            3..6 => 2,
            _ => 3,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Dust;

    #[test]
    fn ten_strokes_ten_ticks_apart_clean_a_block() {
        let mut dust = Dust::default();
        let mut seen = [0; 10];
        for (n, at) in seen.iter_mut().zip((0_u64..).step_by(10)) {
            assert!(dust.touch(at));
            assert!(!dust.touch(at.saturating_sub(1)) || at == 0);
            let done = dust.stroke(at);
            assert_eq!(done, at == 90);
            *n = dust.dusted();
            assert!(!dust.touch(at + 9));
        }
        assert_eq!(seen, [1, 1, 2, 2, 2, 3, 3, 3, 3, 3]);
    }

    #[test]
    fn a_block_left_alone_settles_two_strokes_at_a_time() {
        let mut dust = Dust::default();
        for at in [0, 10, 20] {
            assert!(dust.touch(at));
            dust.stroke(at);
        }
        assert!(!dust.settle(59));
        assert!(dust.settle(60));
        assert_eq!((dust.dusted(), dust.is_clean()), (1, false));
        assert!(!dust.settle(63));
        assert!(dust.settle(64));
        assert!(dust.is_clean());
    }
}
