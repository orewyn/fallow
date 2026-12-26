//! The target of an ore, with its block tag resolved once.

use alloc::vec::Vec;

use crate::features::predicate::RuleTest;
use crate::features::region::{Region, Shared};
use crate::features::registry::State;
use crate::random::RandomSource;

/// What an ore may replace.
pub(super) enum Target {
    /// `tag_match`: one bit for each block index, set for the members of the tag. Comparing names
    /// against the tag for every block of every blob is most of the cost of an ore.
    Blocks(Vec<u64>),
    /// Any other rule test.
    Test(RuleTest),
}

/// The word and the bit of a block index.
fn place_of(block: u32) -> (usize, u64) {
    let word = usize::try_from(block / 64).unwrap_or(usize::MAX);
    (word, 1 << (block % 64))
}

impl Target {
    pub(super) fn new(shared: &Shared, test: RuleTest) -> Self {
        let RuleTest::Tag(tag) = test else {
            return Self::Test(test);
        };
        let registry = &shared.registry;
        let mut bits = Vec::new();
        for name in shared.blocks.members(&tag) {
            if let Some(state) = registry.default_state(name) {
                let (word, bit) = place_of(registry.block_index(state));
                if word >= bits.len() {
                    bits.resize(word + 1, 0);
                }
                bits[word] |= bit;
            }
        }
        Self::Blocks(bits)
    }

    /// `test(state, pos, random)`. A tag draws nothing from the random source.
    pub(super) fn test<R: RandomSource>(
        &self,
        region: &Region,
        state: State,
        y: i32,
        random: &mut R,
    ) -> bool {
        match self {
            Self::Blocks(bits) => {
                let (word, bit) = place_of(region.shared.registry.block_index(state));
                bits.get(word).is_some_and(|w| w & bit != 0)
            }
            Self::Test(test) => test.test(region, state, y, random),
        }
    }
}
