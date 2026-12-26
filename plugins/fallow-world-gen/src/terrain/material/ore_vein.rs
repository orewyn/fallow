//! `ore_vein`: veins of ore with a filler, from three density functions.

use super::cells::Cells;
use super::rules;
use super::{MaterialContext, MaterialRule, RuleEvaluator};
use crate::density::Sampler;
use crate::random::{PositionalFactory, RandomSource, WorldFactory};
use crate::terrain::Block;
use alloc::boxed::Box;
use alloc::vec::Vec;

/// The ore vein rule.
pub struct OreVeinRule {
    /// The ore block.
    pub ore_block: Block,
    /// The raw ore block, with `raw_ore_chance`.
    pub raw_ore_block: Block,
    /// The filler between the ore.
    pub filler_block: Block,
    /// The chance of a raw ore block instead of ore.
    pub raw_ore_chance: f32,
    /// Where a vein is and how strong.
    pub density: Sampler,
    /// How much of a vein is ore.
    pub richness: Sampler,
    /// Where the filler leaves gaps.
    pub filler_gap: Sampler,
    /// The factory of `minecraft:ore`.
    pub random: WorldFactory,
}

struct Evaluator {
    rule: Block,
    raw: Block,
    filler: Block,
    raw_chance: f32,
    density: Cells,
    richness: Cells,
    gap: Sampler,
    random: WorldFactory,
    /// The lowest and highest Y where the chunk can have a vein.
    band: (i32, i32),
}

impl MaterialRule for OreVeinRule {
    fn compile(&self, ctx: &mut MaterialContext) -> Box<dyn RuleEvaluator> {
        // `density` and `richness` are sampled over the cells of the chunk, when a block asks.
        let chunk = ctx.chunk();
        let mut density = Cells::new(self.density.clone(), chunk).skipping_non_positive();
        // The rules of a chunk are asked for its blocks only, so where its bounds rule out a
        // vein there is none to find.
        let Some(band) = density.positive_band_with(&mut ctx.sampled) else {
            return rules::nothing();
        };
        Box::new(Evaluator {
            rule: self.ore_block,
            raw: self.raw_ore_block,
            filler: self.filler_block,
            raw_chance: self.raw_ore_chance,
            density,
            richness: Cells::new(self.richness.clone(), chunk),
            gap: self.filler_gap.clone(),
            random: self.random,
            band,
        })
    }
}

impl RuleEvaluator for Evaluator {
    fn never_gives(&self, (lo, hi): (i32, i32)) -> bool {
        hi < self.band.0 || lo > self.band.1
    }

    fn edges(&self, edges: &mut Vec<i32>) {
        edges.extend([self.band.0, self.band.1.saturating_add(1)]);
    }

    fn try_apply(&mut self, _: &MaterialContext, x: i32, y: i32, z: i32) -> Option<Block> {
        if y < self.band.0 || y > self.band.1 {
            return None;
        }
        let density = self.density.get(x, y, z);
        if density <= 0.0 {
            return None;
        }
        let mut random = self.random.at(x, y, z);
        if random.next_float() > density {
            return None;
        }
        let richness = self.richness.get(x, y, z);
        if random.next_float() < richness && self.gap.sample_value(x, y, z) < 0.0 {
            Some(if random.next_float() < self.raw_chance {
                self.raw
            } else {
                self.rule
            })
        } else {
            Some(self.filler)
        }
    }
}

#[cfg(test)]
mod tests;
