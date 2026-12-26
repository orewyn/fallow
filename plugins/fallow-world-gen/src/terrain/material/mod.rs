//! The material rule framework: vanilla's `MaterialRule`, `RuleEvaluator`,
//! `MaterialCondition` and `ConditionEvaluator`. A rule compiles against the context into
//! an evaluator that answers, for a solid block, which block goes there (or none).
//!
//! The conditions of the surface step are in `conditions`, the bandlands rule in
//! `bandlands`, and `Loader` reads rules and conditions from the JSON of the vanilla data.

use alloc::boxed::Box;
use alloc::vec::Vec;
mod bandlands;
mod cells;
pub mod conditions;
mod context;
mod env;
mod load;
mod ore_vein;
mod ore_vein_json;
mod rules;

pub use context::{LazyXz, LazyY, MaterialContext};
pub use env::{BiomeLookup, SurfaceEnv, SurfaceLookup};
#[cfg(test)]
mod tests;

pub use bandlands::BandlandsRule;
pub(crate) use load::block;
pub use load::{Loader, RuleHook};
pub use ore_vein::OreVeinRule;
pub use rules::{BlockRule, ConditionRule, SequenceRule};

#[cfg(test)]
mod surface_tests;

use crate::terrain::Block;

/// Answers for one position, with the context saying where it is.
pub trait RuleEvaluator {
    /// The block for the solid cell at `(x, y, z)`, or `None` to leave it to the next rule.
    fn try_apply(&mut self, ctx: &MaterialContext, x: i32, y: i32, z: i32) -> Option<Block>;

    /// Whether the rule gives no block for any cell of the chunk that has a Y from `ys.0`
    /// to `ys.1`.
    fn never_gives(&self, _ys: (i32, i32)) -> bool {
        false
    }

    /// Adds the Ys at which [`Self::never_gives`] can start to answer otherwise.
    fn edges(&self, _edges: &mut Vec<i32>) {}

    /// The steps of a rule that is a program of them, taken out so that the rule around it
    /// can join them to its own.
    fn take_ops(&mut self) -> Option<Vec<rules::Op>> {
        None
    }
}

/// A condition on the context position.
pub trait ConditionEvaluator {
    /// Whether the condition holds at the context position.
    fn test(&mut self, ctx: &MaterialContext) -> bool;

    /// The answer, when it is the same everywhere in the chunk. A rule then compiles
    /// without the condition.
    fn constant(&self) -> Option<bool> {
        None
    }

    /// The answer, when it is the same for every block of the chunk that has a Y from
    /// `ys.0` to `ys.1` and is under the preliminary surface of its column.
    fn deep(&self, _ys: (i32, i32)) -> Option<bool> {
        self.constant()
    }

    /// Adds the Ys at which [`Self::deep`] can start to answer otherwise.
    fn deep_edges(&self, _edges: &mut Vec<i32>) {}
}

/// A rule that compiles into an evaluator.
pub trait MaterialRule: Send + Sync {
    /// Compiles against the chunk's context.
    fn compile(&self, ctx: &mut MaterialContext) -> Box<dyn RuleEvaluator>;
}

/// A condition that compiles into an evaluator.
pub trait MaterialCondition: Send + Sync {
    /// Compiles against the chunk's context.
    fn compile(&self, ctx: &mut MaterialContext) -> Box<dyn ConditionEvaluator>;
}
