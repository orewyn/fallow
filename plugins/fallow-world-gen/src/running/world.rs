//! What the rules read of the running world.

use crate::features::{Level, State, StateRegistry, Tags, flag, fluid_name};
use orewyn::chunks::behaviour::{BlockView, Pos, Side};

use crate::running::Data;

/// The data and a view of the world.
#[derive(Clone, Copy)]
pub struct World<'a> {
    /// The vanilla data.
    pub data: &'a Data,
    /// The running world.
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
    #[must_use]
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

    /// Whether the biome at a position makes fire burn out faster.
    #[must_use]
    pub fn humid(&self, pos: Pos) -> bool {
        let id = self.view.biome(pos).map(|id| id as usize);
        id.is_some_and(|id| self.data.humid.get(id) == Some(&true))
    }

    /// Whether rain falls on a block, as vanilla does it.
    #[must_use]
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
    #[must_use]
    pub fn get(&self, pos: Pos) -> State {
        self.view.state(pos).unwrap_or(self.data.air)
    }

    /// The name of the block of a state.
    #[must_use]
    pub fn name(&self, state: State) -> &str {
        self.data.registry.name(state)
    }

    /// Whether the block of a state is of the Java class.
    #[must_use]
    pub fn is(&self, state: State, class: &str) -> bool {
        self.data.registry.is_class(state, class)
    }

    /// The value of a property, or an empty string.
    #[must_use]
    pub fn prop(&self, state: State, key: &str) -> &str {
        self.data.registry.get(state, key).unwrap_or("")
    }

    /// The state with one property changed.
    #[must_use]
    pub fn with(&self, state: State, key: &str, value: &str) -> State {
        self.data.registry.with(state, key, value)
    }

    /// Whether a state has a flag.
    #[must_use]
    pub fn flag(&self, state: State, flag: u64) -> bool {
        self.data.registry.has(state, flag)
    }

    /// Whether the block of a state is in a block tag.
    #[must_use]
    pub fn tagged(&self, state: State, tag: &str) -> bool {
        self.data.blocks.contains(tag, self.name(state))
    }

    /// Whether a state holds a fluid of a fluid tag.
    #[must_use]
    pub fn holds_fluid(&self, state: State, tag: &str) -> bool {
        fluid_name(self.data.registry.flags(state))
            .is_some_and(|fluid| self.data.fluids.contains(tag, fluid))
    }

    /// Whether two states are of the same block.
    #[must_use]
    pub fn same_block(&self, a: State, b: State) -> bool {
        self.data.registry.block_index(a) == self.data.registry.block_index(b)
    }

    /// Whether the face of a state on `side` is sturdy.
    #[must_use]
    pub fn sturdy(&self, state: State, side: Side) -> bool {
        self.flag(state, 1 << (flag::STURDY_SHIFT + dir_index(side)))
    }

    /// Whether the face of a state on `side` supports the middle of a block.
    #[must_use]
    pub fn center_sturdy(&self, state: State, side: Side) -> bool {
        self.flag(state, 1 << (flag::CENTER_SHIFT + dir_index(side)))
    }

    /// Whether the block next to `pos` on `side` gives a sturdy face toward `pos`.
    #[must_use]
    pub fn sturdy_at(&self, pos: Pos, side: Side) -> bool {
        self.sturdy(self.get(side.from(pos)), side.opposite())
    }

    /// Whether the block at `pos` is a water source.
    #[must_use]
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
