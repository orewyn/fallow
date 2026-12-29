//! The shape rules that placing a template applies to its own blocks.

use crate::features::region::Region;
use crate::features::registry::{State, flag};
use crate::features::survive::water_source;

/// Whether potent sulfur that was just placed may stay, and as what state.
pub(super) fn geyser(region: &Region, [x, y, z]: [i32; 3], state: State) -> State {
    let shared = &region.shared;
    let registry = &shared.registry;
    let above = region.get(x, y + 1, z);
    let below = region.get(x, y - 1, z);
    let settled = !registry.has(below, flag::FLUID) || registry.has(below, flag::FLUID_SOURCE);
    let causes = |tag| settled && shared.blocks.contains(tag, registry.name(below));
    let kind = if !water_source(region, above) {
        "dry"
    } else if causes("minecraft:causes_continuous_geyser_eruptions") {
        "continuous"
    } else if causes("minecraft:causes_periodic_geyser_eruptions") {
        "dormant"
    } else {
        "wet"
    };
    registry.with(state, "potent_sulfur_state", kind)
}
