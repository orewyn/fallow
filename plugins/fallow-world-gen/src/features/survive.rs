//! The survival rules of plants and other blocks that features place.
//!
//! The rules follow the Java class of each block (`block_classes.json`). A class without a rule
//! survives anywhere, as vanilla's default does.

mod other;

use self::other::carpet_or_hanging_holds;
use super::pos::below;
use super::predicate::Dir;
use super::region::Region;
use super::registry::{State, StateRegistry, flag};
use super::tags::Tags;
use crate::features::registry::{Class, Property};

/// What the survival rules read: a world during generation, or a running world.
pub trait Level {
    /// The state at a position.
    fn at(&self, pos: [i32; 3]) -> State;
    /// The block states.
    fn states(&self) -> &StateRegistry;
    /// The block tags.
    fn block_tags(&self) -> &Tags;
    /// The fluid tags.
    fn fluid_tags(&self) -> &Tags;
}

impl Level for Region {
    fn at(&self, [x, y, z]: [i32; 3]) -> State {
        self.get(x, y, z)
    }

    fn states(&self) -> &StateRegistry {
        &self.shared.registry
    }

    fn block_tags(&self) -> &Tags {
        &self.shared.blocks
    }

    fn fluid_tags(&self) -> &Tags {
        &self.shared.fluids
    }
}

fn sturdy(region: &dyn Level, state: State, dir: Dir) -> bool {
    let at = flag::STURDY_SHIFT + dir as u32;
    region.states().has(state, 1 << at)
}

fn center_sturdy(region: &dyn Level, state: State, dir: Dir) -> bool {
    let at = flag::CENTER_SHIFT + dir as u32;
    region.states().has(state, 1 << at)
}

fn is_tag(region: &dyn Level, tag: &str, state: State) -> bool {
    region
        .block_tags()
        .contains(tag, region.states().name(state))
}

pub(super) fn water_source(region: &dyn Level, state: State) -> bool {
    let reg = region.states();
    reg.has(state, flag::FLUID) && !reg.has(state, flag::LAVA) && reg.has(state, flag::FLUID_SOURCE)
}

/// Whether the state holds a fluid of the fluid tag `tag`.
fn fluid_in_tag(region: &dyn Level, tag: &str, state: State) -> bool {
    let reg = region.states();
    let fluid = if reg.has(state, flag::LAVA) {
        "minecraft:lava"
    } else {
        "minecraft:water"
    };
    reg.has(state, flag::FLUID) && region.fluid_tags().contains(tag, fluid)
}

/// Whether the block may stand on the block below.
fn may_place_on(region: &dyn Level, block: State, support: State, support_pos: [i32; 3]) -> bool {
    let reg = region.states();
    let tag = |t: &str| is_tag(region, t, support);
    if reg.is_class(block, Class::Seagrass) || reg.is_class(block, Class::TallSeagrass) {
        return sturdy(region, support, Dir::Up) && !tag("cannot_support_seagrass");
    }
    for (class, supports) in [
        (Class::Azalea, "supports_azalea"),
        (Class::NetherWart, "supports_nether_wart"),
        (Class::WitherRose, "supports_wither_rose"),
        (Class::Crop, "supports_crops"),
        (Class::MangrovePropagule, "supports_mangrove_propagule"),
    ] {
        if reg.is_class(block, class) {
            return tag(supports);
        }
    }
    if reg.is_class(block, Class::DryVegetation) {
        return tag("supports_dry_vegetation");
    }
    if reg.is_class(block, Class::LilyPad) {
        let here = region.at(support_pos);
        let above = region.at([support_pos[0], support_pos[1] + 1, support_pos[2]]);
        let fluid_ok =
            reg.has(here, flag::FLUID_SOURCE) && fluid_in_tag(region, "supports_lily_pad", here);
        return (fluid_ok || tag("supports_lily_pad")) && !reg.has(above, flag::FLUID);
    }
    if reg.is_class(block, Class::SmallDripleaf) {
        let above = region.at([support_pos[0], support_pos[1] + 1, support_pos[2]]);
        return tag("supports_small_dripleaf")
            || (water_source(region, above) && tag("supports_vegetation"));
    }
    if [
        Class::NetherRoots,
        Class::NetherFungus,
        Class::NetherSprouts,
    ]
    .iter()
    .any(|&class| reg.is_class(block, class))
    {
        // Each has its own tag, named after the block.
        let name = reg.name(block).trim_start_matches("minecraft:");
        return tag(&format!("supports_{name}"));
    }
    if reg.is_class(block, Class::Vegetation) {
        return tag("supports_vegetation");
    }
    true
}

/// `state.canSurvive(level, pos)`.
#[must_use]
// complexity: 22, from before the limit (#1446)
pub fn can_survive(region: &dyn Level, state: State, pos: [i32; 3]) -> bool {
    let reg = region.states();
    let get = |p: [i32; 3]| region.at(p);
    let b = below(pos);
    let support = get(b);
    if reg.is_class(state, Class::DoublePlant) && reg.get(state, Property::Half) == Some("upper") {
        return reg.block_index(support) == reg.block_index(state)
            && reg.get(support, Property::Half) == Some("lower");
    }
    if reg.is_class(state, Class::TallSeagrass) {
        let here = get(pos);
        let water_full = reg.has(here, flag::FLUID)
            && !reg.has(here, flag::LAVA)
            && (reg.flags(here) >> flag::AMOUNT_SHIFT) & 15 == 8;
        return may_place_on(region, state, support, b) && water_full;
    }
    if reg.is_class(state, Class::SmallDripleaf) || reg.is_class(state, Class::BigDripleaf) {
        return may_place_on(region, state, support, b);
    }
    if reg.is_class(state, Class::SugarCane) {
        return sugar_cane(region, state, support, b);
    }
    if reg.is_class(state, Class::Cactus) {
        return cactus(region, state, pos, support);
    }
    if reg.is_class(state, Class::Fire) {
        // ponytail: vanilla also lets fire stand beside a flammable block, and no feature places
        // fire there. Upgrade path: the burn odds of fire in the data of `extract-data`.
        return sturdy(region, support, Dir::Up);
    }
    if reg.is_class(state, Class::SoulFire) {
        return is_tag(region, "soul_fire_base_blocks", support);
    }
    if reg.is_class(state, Class::Mushroom) {
        return center_sturdy(region, support, Dir::Up);
    }
    if reg.is_class(state, Class::LeafLitter) {
        return sturdy(region, support, Dir::Up);
    }
    if reg.is_class(state, Class::CactusFlower) {
        return is_tag(region, "support_override_cactus_flower", support)
            || center_sturdy(region, support, Dir::Up);
    }
    if reg.is_class(state, Class::SnowLayer) {
        return snow_layer(region, state, support);
    }
    if reg.is_class(state, Class::MangrovePropagule)
        && reg.get(state, Property::Hanging) == Some("true")
    {
        let above = get([pos[0], pos[1] + 1, pos[2]]);
        return is_tag(region, "supports_hanging_mangrove_propagule", above);
    }
    if reg.is_class(state, Class::SeaPickle) {
        // ponytail: a partial collision shape that reaches the top of its block counts only
        // when its face is sturdy. Upgrade path: a top face flag in the data of `extract-data`.
        return sturdy(region, support, Dir::Up) || reg.has(support, flag::FULL_COLLISION);
    }
    if reg.is_class(state, Class::Vegetation) {
        return may_place_on(region, state, support, b);
    }
    carpet_or_hanging_holds(region, state, support, pos)
}

fn sugar_cane(region: &dyn Level, state: State, support: State, b: [i32; 3]) -> bool {
    let reg = region.states();
    if reg.block_index(support) == reg.block_index(state) {
        return true;
    }
    if !is_tag(region, "supports_sugar_cane", support) {
        return false;
    }
    Dir::HORIZONTAL.iter().any(|d| {
        let p = d.from(b);
        let neighbour = region.at(p);
        fluid_in_tag(region, "supports_sugar_cane_adjacently", neighbour)
            || is_tag(region, "supports_sugar_cane_adjacently", neighbour)
    })
}

fn cactus(region: &dyn Level, state: State, pos: [i32; 3], support: State) -> bool {
    let reg = region.states();
    for d in Dir::HORIZONTAL {
        let p = d.from(pos);
        let n = region.at(p);
        if reg.has(n, flag::SOLID) || (reg.has(n, flag::FLUID) && reg.has(n, flag::LAVA)) {
            return false;
        }
    }
    let above = region.at([pos[0], pos[1] + 1, pos[2]]);
    (reg.block_index(support) == reg.block_index(state)
        || is_tag(region, "supports_cactus", support))
        && !reg.has(above, flag::LIQUID)
}

fn snow_layer(region: &dyn Level, state: State, support: State) -> bool {
    let reg = region.states();
    if is_tag(region, "cannot_support_snow_layer", support) {
        return false;
    }
    if is_tag(region, "support_override_snow_layer", support) {
        return true;
    }
    // A full collision block is the shapes' closest match.
    reg.has(support, flag::FULL_COLLISION)
        || (reg.block_index(support) == reg.block_index(state)
            && reg.get(support, Property::Layers) == Some("8"))
}
