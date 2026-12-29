//! How much of the blocks and biomes of two saved worlds are the same.

use std::fmt;
use std::path::Path;

use anyhow::Result;

use super::square::Square;
use crate::record::region::{Defaults, Section, World};

/// Counts of the cells that two worlds share.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Parity {
    pub(super) blocks: u64,
    /// Cells with the same block.
    pub(super) same_block: u64,
    /// Cells with the same block and the same properties.
    pub(super) same_state: u64,
    pub(super) biomes: u64,
    pub(super) same_biome: u64,
}

impl Parity {
    pub(super) fn merge(&mut self, other: &Self) {
        self.blocks += other.blocks;
        self.same_block += other.same_block;
        self.same_state += other.same_state;
        self.biomes += other.biomes;
        self.same_biome += other.same_biome;
    }

    fn add(&mut self, ours: &Section, theirs: &Section) {
        for (a, b) in ours.blocks.iter().zip(&theirs.blocks) {
            let block = |state: &str| state.split('[').next().map(str::to_owned);
            self.blocks += 1;
            self.same_state += u64::from(a == b);
            self.same_block += u64::from(a == b || block(a) == block(b));
        }
        for (a, b) in ours.biomes.iter().zip(&theirs.biomes) {
            self.biomes += 1;
            self.same_biome += u64::from(a == b);
        }
    }
}

/// The part of `whole` as a percentage.
#[allow(
    clippy::cast_precision_loss,
    reason = "far fewer than 2^52 cells are compared"
)]
fn percent(part: u64, whole: u64) -> f64 {
    100.0 * part as f64 / whole.max(1) as f64
}

impl fmt::Display for Parity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:.3}% same block, {:.3}% same state, {:.3}% same biome",
            percent(self.same_block, self.blocks),
            percent(self.same_state, self.blocks),
            percent(self.same_biome, self.biomes),
        )
    }
}

/// Compares the chunks of `square` in two world folders.
pub(super) fn compare(
    ours: &Path,
    theirs: &Path,
    defaults: &Defaults,
    square: Square,
) -> Result<Parity> {
    let world = |folder| World::of(folder, square.dimension.id(), defaults);
    let (left, right) = (world(ours), world(theirs));
    let mut total = Parity::default();
    let start = i32::try_from(square.from)?;
    let across = start..start + i32::try_from(square.size)?;
    let chunks = across
        .clone()
        .flat_map(|x| across.clone().map(move |z| (x, z)));
    for at in chunks {
        let other = right.sections(at)?;
        for (y, section) in left.sections(at)? {
            if let Some(theirs) = other.get(&y) {
                total.add(&section, theirs);
            }
        }
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::{Parity, Section};

    fn section(blocks: &[&str], biomes: &[&str]) -> Section {
        let own = |list: &[&str]| list.iter().map(|s| (*s).to_owned()).collect();
        Section {
            blocks: own(blocks),
            biomes: own(biomes),
        }
    }

    #[test]
    fn a_property_changes_the_state_and_not_the_block() {
        let ours = section(&["a[x=1]", "b", "c"], &["plains"]);
        let theirs = section(&["a[x=2]", "b", "d"], &["desert"]);
        let mut parity = Parity::default();
        parity.add(&ours, &theirs);
        let expected = Parity {
            blocks: 3,
            same_block: 2,
            same_state: 1,
            biomes: 1,
            same_biome: 0,
        };
        assert_eq!(parity, expected);
    }
}
