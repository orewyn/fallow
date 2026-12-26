//! The buffers that evaluators hand on to each other.

use alloc::collections::BTreeMap;

use super::node::Id;
use super::volume_eval::Values;
use crate::volume::Volume;

/// A noise without shifts over a volume: which noise, and its scales.
type NoiseKey = (usize, [u64; 2], Volume);

/// The buffers that were computed, which a next evaluator starts from. A blender of a
/// chunk changes them, so they must not outlive the chunk.
#[derive(Debug, Default)]
pub(crate) struct Sampled {
    /// Of the nodes of one graph.
    pub(super) nodes: BTreeMap<(Id, Volume), Values>,
    /// Of noises, which mean the same in every graph of a world.
    pub(super) noises: BTreeMap<NoiseKey, Values>,
}

impl Sampled {
    /// Gives the noises of `from` to these, for an evaluator of another graph.
    pub(crate) fn take_noises(&mut self, from: &mut Self) {
        self.noises.append(&mut from.noises);
    }
}
