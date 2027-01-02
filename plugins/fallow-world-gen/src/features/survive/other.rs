//! The blocks that ask little of what is around them.

use super::{Level, center_sturdy};
use crate::features::feature::mossy_stands;
use crate::features::predicate::Dir;
use crate::features::registry::Class;
use crate::features::registry::{State, flag};

/// Carpets, and what hangs from the block above. Any other block stays.
pub(super) fn carpet_or_hanging_holds(
    region: &dyn Level,
    state: State,
    support: State,
    [x, y, z]: [i32; 3],
) -> bool {
    let reg = region.states();
    if reg.is_class(state, Class::Carpet) {
        return !reg.has(support, flag::AIR);
    }
    if reg.is_class(state, Class::MossyCarpet) {
        return mossy_stands(reg, state, support);
    }
    if !reg.is_class(state, Class::SporeBlossom) {
        return true;
    }
    let here = region.at([x, y, z]);
    let wet = reg.has(here, flag::FLUID) && !reg.has(here, flag::LAVA);
    center_sturdy(region, region.at([x, y + 1, z]), Dir::Down) && !wet
}
