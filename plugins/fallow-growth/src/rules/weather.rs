//! What rain, snow and cold leave on the blocks of one column: ice on water, snow layers and
//! filled cauldrons.

use alloc::vec::Vec;
use orewyn::chunks::behaviour::{Pos, Side};
use orewyn::chunks::ticks::{Cause, Change, Reaction};

use super::Dice;
use fallow_world_gen::biome::BiomeTemperature;
use fallow_world_gen::features::{State, flag};
use fallow_world_gen::running::World;

/// The sea level of the dimensions that have weather.
// ponytail: the overworld's, also for a custom generator. Upgrade path: ask the generator.
const SEA_LEVEL: i32 = 63;

/// A column that a weather tick picked.
#[derive(Clone, Copy)]
pub(crate) struct Column<'a> {
    pub w: World<'a>,
    /// The first free block above the ground or the water.
    pub top: Pos,
    /// Whether the biome at `top` has rain and snow at all.
    pub precipitation: bool,
    /// The temperature of the biome at `top`.
    pub temperature: BiomeTemperature,
    /// Whether rain or snow comes down on the column now.
    pub falling: bool,
    /// The game rule `max_snow_accumulation_height`.
    pub max_snow: i32,
}

/// What one weather tick does to the column, as vanilla's `tickPrecipitation`.
pub(crate) fn weathered(column: Column<'_>, dice: &mut Dice<'_>) -> Reaction {
    let mut reaction = Reaction::default();
    let below = Side::Down.from(column.top);
    let forms = |pos, state| Change {
        cause: Cause::Form,
        from: pos,
        blocks: Vec::from([(pos, state)]),
    };
    let frozen = column.freezes(below);
    if frozen && let Some(ice) = column.w.data.registry.default_state("minecraft:ice") {
        reaction.changes.push(forms(below, ice));
    }
    // Ice holds no snow, and the water that just froze is ice.
    if column.falling && !frozen {
        if let Some(snow) = column.snowed() {
            reaction.changes.push(forms(column.top, snow));
        }
        if let Some(filled) = column.filled(below, dice) {
            reaction.blocks.push((below, filled));
        }
    }
    reaction
}

impl Column<'_> {
    fn snows_at(&self, [x, y, z]: Pos) -> bool {
        self.temperature.cold_enough_to_snow(x, y, z, SEA_LEVEL)
    }

    /// Inside the build height, and too dark for the light of a block to melt what forms.
    fn dark(&self, pos: Pos) -> bool {
        let view = self.w.view;
        view.state(pos).is_some() && view.light(pos).is_none_or(|(_, block)| block < 10)
    }

    /// Whether the water source at `pos` turns to ice: only from the edges of open water.
    fn freezes(&self, pos: Pos) -> bool {
        let w = self.w;
        let sides = [Side::North, Side::South, Side::West, Side::East];
        w.name(w.get(pos)) == "minecraft:water"
            && w.water_source(pos)
            && self.snows_at(pos)
            && self.dark(pos)
            && !sides
                .iter()
                .all(|s| w.flag(w.get(s.from(pos)), flag::FLUID))
    }

    /// Whether a layer of snow stays on the block at `below`.
    fn holds_snow(&self, below: Pos) -> bool {
        let w = self.w;
        let support = w.get(below);
        !w.tagged(support, "cannot_support_snow_layer")
            && (w.tagged(support, "support_override_snow_layer")
                || w.flag(support, flag::FULL_COLLISION)
                || (w.name(support) == "minecraft:snow" && w.prop(support, "layers") == "8"))
    }

    /// The snow that the block at the top takes, or `None` to leave it.
    fn snowed(&self) -> Option<State> {
        let (w, top) = (self.w, self.top);
        let snows = self.precipitation && self.snows_at(top) && self.max_snow > 0;
        if !snows || !self.dark(top) || !self.holds_snow(Side::Down.from(top)) {
            return None;
        }
        let there = w.view.state(top)?;
        if w.name(there) == "minecraft:snow" {
            let layers: i32 = w.prop(there, "layers").parse().ok()?;
            let more = (layers < self.max_snow.min(8)).then(|| layers + 1)?;
            Some(w.with(there, "layers", &alloc::format!("{more}")))
        } else if w.flag(there, flag::AIR) {
            w.data.registry.default_state("minecraft:snow")
        } else {
            None
        }
    }

    /// The cauldron at `pos` after rain or snow: rain fills water one time in 20, snow powder
    /// snow one time in 10.
    fn filled(&self, pos: Pos, dice: &mut Dice<'_>) -> Option<State> {
        let w = self.w;
        let state = w.get(pos);
        let name = w.name(state);
        if !name.ends_with("cauldron") || !self.precipitation {
            return None;
        }
        let (full, chance) = if self.snows_at(pos) {
            ("minecraft:powder_snow_cauldron", 10)
        } else {
            ("minecraft:water_cauldron", 20)
        };
        let level: u32 = if name == "minecraft:cauldron" {
            0
        } else if name == full {
            w.prop(state, "level").parse().ok()?
        } else {
            return None;
        };
        if level >= 3 || !dice.one_in(chance) {
            return None;
        }
        let next = w.data.registry.default_state(full)?;
        Some(w.with(next, "level", &alloc::format!("{}", level + 1)))
    }
}
