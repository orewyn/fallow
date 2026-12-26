//! `Climate.RTree`: the search tree over the parameter points, built and searched as vanilla does.

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use super::build::build;
use super::column::Depths;
use super::parameters::{Parameter, ParameterPoint};
use crate::data::DataError;

pub(super) enum Node {
    Leaf {
        space: [Parameter; 7],
        value: usize,
    },
    Sub {
        space: [Parameter; 7],
        children: Vec<usize>,
    },
}

impl Node {
    pub(super) fn space(&self) -> &[Parameter; 7] {
        match self {
            Self::Leaf { space, .. } | Self::Sub { space, .. } => space,
        }
    }

    /// The squared distance to `target`, or `None` as soon as it cannot be below `bound`.
    pub(super) fn distance_below(&self, target: &[i64; 7], bound: i64) -> Option<i64> {
        let mut total = 0;
        for (p, t) in self.space().iter().zip(target) {
            let d = p.distance(*t);
            total += d * d;
            if total >= bound {
                return None;
            }
        }
        Some(total)
    }
}

/// A multi-noise biome source: the entries and their search tree.
pub struct BiomeSource {
    pub(super) nodes: Vec<Node>,
    pub(super) root: usize,
    pub(super) biomes: Vec<Arc<str>>,
    pub(super) depths: Depths,
}

impl BiomeSource {
    /// Builds the tree for `entries`, in order.
    ///
    /// # Errors
    /// When there are no entries.
    pub fn new(entries: &[(String, ParameterPoint)]) -> Result<Self, DataError> {
        if entries.is_empty() {
            return Err(DataError::invalid(
                "a biome source needs at least one entry",
            ));
        }
        let mut nodes = Vec::new();
        let mut leaves = Vec::new();
        for (i, (_, point)) in entries.iter().enumerate() {
            nodes.push(Node::Leaf {
                space: point.space,
                value: i,
            });
            leaves.push(i);
        }
        build(&mut nodes, leaves);
        nodes.shrink_to_fit();
        Ok(Self {
            root: nodes.len().saturating_sub(1),
            depths: Depths::of(&nodes),
            nodes,
            biomes: entries.iter().map(|(b, _)| Arc::from(b.as_str())).collect(),
        })
    }
}
