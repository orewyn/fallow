//! The six heightmap types and their predicates.

use super::registry::{State, StateRegistry, flag};
use super::tags::Tags;
use crate::math::java;
use alloc::vec::Vec;

/// The kinds of heightmap.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Heightmap {
    /// `WORLD_SURFACE_WG`.
    WorldSurfaceWg,
    /// `WORLD_SURFACE`.
    WorldSurface,
    /// `OCEAN_FLOOR_WG`.
    OceanFloorWg,
    /// `OCEAN_FLOOR`.
    OceanFloor,
    /// `MOTION_BLOCKING`.
    MotionBlocking,
    /// `MOTION_BLOCKING_NO_LEAVES`.
    MotionBlockingNoLeaves,
}

impl Heightmap {
    /// The type of a data file's name.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "WORLD_SURFACE_WG" => Self::WorldSurfaceWg,
            "WORLD_SURFACE" => Self::WorldSurface,
            "OCEAN_FLOOR_WG" => Self::OceanFloorWg,
            "OCEAN_FLOOR" => Self::OceanFloor,
            "MOTION_BLOCKING" => Self::MotionBlocking,
            "MOTION_BLOCKING_NO_LEAVES" => Self::MotionBlockingNoLeaves,
            _ => return None,
        })
    }

    /// The index of the type, for arrays.
    #[must_use]
    pub fn index(self) -> usize {
        self as usize
    }

    /// The bit of the type, for masks.
    pub(crate) fn bit(self) -> u8 {
        1 << self.index()
    }
}

/// The test of what counts of each type, as a bit per type for every state.
pub struct HeightPredicates {
    masks: Vec<u8>,
}

impl HeightPredicates {
    /// Builds the table for every state.
    #[must_use]
    pub fn new(registry: &StateRegistry, tags: &Tags) -> Self {
        let mask = |s: State| {
            let tagged = |tag: &str| tags.contains(tag, registry.name(s));
            let surface = !registry.has(s, flag::AIR);
            let motion = tagged("blocks_motion_in_heightmap");
            let fluid = registry.has(s, flag::FLUID);
            let no_leaves = tagged("blocks_motion_in_heightmap_no_leaves");
            // In the order of `Heightmap`.
            let counts = [
                surface,
                surface,
                motion,
                motion,
                motion || fluid,
                no_leaves || fluid,
            ];
            (counts.iter().rev()).fold(0, |mask, &c| (mask << 1) | u8::from(c))
        };
        Self {
            masks: (0..java::count(registry.len()).cast_unsigned())
                .map(mask)
                .collect(),
        }
    }

    /// The heightmaps that a state counts for, as [`Heightmap::bit`]s.
    #[must_use]
    pub(crate) fn mask(&self, state: State) -> u8 {
        self.masks[state as usize]
    }

    /// Whether a state counts for the heightmap.
    #[must_use]
    pub fn opaque(&self, map: Heightmap, state: State) -> bool {
        self.mask(state) & map.bit() != 0
    }
}
