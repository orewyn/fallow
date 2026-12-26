//! What the rules read of the running world.

use fallow_world_gen::features::{Level, State, StateRegistry, Tags, flag};
use orewyn::chunks::behaviour::{BlockView, Pos, Side};

use crate::data::Data;

/// The data and a view of the world.
#[derive(Clone, Copy)]
pub(crate) struct World<'a> {
    pub data: &'a Data,
    pub view: &'a dyn BlockView,
}

impl Level for World<'_> {
    fn at(&self, pos: [i32; 3]) -> State {
        self.get(pos)
    }

    fn states(&self) -> &StateRegistry {
        &self.data.registry
    }

    fn block_tags(&self) -> &Tags {
        &self.data.blocks
    }

    fn fluid_tags(&self) -> &Tags {
        &self.data.fluids
    }
}

impl World<'_> {
    /// What stays where a block breaks: the water or lava in it, or air.
    pub fn left(&self, state: State) -> State {
        let flags = self.data.registry.flags(state);
        if flags & flag::FLUID == 0 {
            return self.data.air;
        }
        // ponytail: a flowing fluid stays as its source. Upgrade path: copy `Fluid::state`.
        let lava = flags & flag::LAVA != 0;
        self.default_of(if lava {
            "minecraft:lava"
        } else {
            "minecraft:water"
        })
    }

    /// Whether rain falls on a block: vanilla's `isRainingAt`.
    pub fn rains_at(&self, pos: Pos) -> bool {
        let [x, y, z] = pos;
        let climate = || {
            let id = self.view.biome(pos)? as usize;
            self.data.climates.get(id).copied().flatten()
        };
        // ponytail: the sea level of the overworld. Upgrade path: ask the generator.
        self.view.raining()
            && self.view.motion_surface(x, z).is_some_and(|top| top <= y)
            && climate().is_some_and(|c| !c.cold_enough_to_snow(x, y, z, 63))
    }

    fn default_of(&self, block: &str) -> State {
        self.data
            .registry
            .default_state(block)
            .unwrap_or(self.data.air)
    }

    /// The state at a position; air where nothing is loaded.
    pub fn get(&self, pos: Pos) -> State {
        self.view.state(pos).unwrap_or(self.data.air)
    }

    pub fn name(&self, state: State) -> &str {
        self.data.registry.name(state)
    }

    /// Whether the block of a state is of the Java class.
    pub fn is(&self, state: State, class: &str) -> bool {
        self.data.registry.is_class(state, class)
    }

    /// The value of a property, or an empty string.
    pub fn prop(&self, state: State, key: &str) -> &str {
        self.data.registry.get(state, key).unwrap_or("")
    }

    /// The state with one property changed.
    pub fn with(&self, state: State, key: &str, value: &str) -> State {
        self.data.registry.with(state, key, value)
    }

    pub fn flag(&self, state: State, flag: u64) -> bool {
        self.data.registry.has(state, flag)
    }

    pub fn tagged(&self, state: State, tag: &str) -> bool {
        self.data.blocks.contains(tag, self.name(state))
    }

    /// Whether two states are of the same block.
    pub fn same_block(&self, a: State, b: State) -> bool {
        self.data.registry.block_index(a) == self.data.registry.block_index(b)
    }

    /// Whether the face of a state on `side` is sturdy.
    pub fn sturdy(&self, state: State, side: Side) -> bool {
        self.flag(state, 1 << (flag::STURDY_SHIFT + dir_index(side)))
    }

    /// Whether the face of a state on `side` supports the middle of a block.
    pub fn center_sturdy(&self, state: State, side: Side) -> bool {
        self.flag(state, 1 << (flag::CENTER_SHIFT + dir_index(side)))
    }

    /// Whether the block next to `pos` on `side` gives a sturdy face toward `pos`.
    pub fn sturdy_at(&self, pos: Pos, side: Side) -> bool {
        self.sturdy(self.get(side.from(pos)), side.opposite())
    }

    /// Whether the block at `pos` is a water source.
    pub fn water_source(&self, pos: Pos) -> bool {
        let s = self.get(pos);
        self.flag(s, flag::FLUID_SOURCE) && !self.flag(s, flag::LAVA)
    }
}

/// The order of the flags in the report.
const fn dir_index(side: Side) -> u32 {
    match side {
        Side::Down => 0,
        Side::Up => 1,
        Side::North => 2,
        Side::South => 3,
        Side::West => 4,
        Side::East => 5,
    }
}
