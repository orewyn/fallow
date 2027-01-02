//! How thick a pointed block is between its neighbours.

use crate::features::predicate::Dir;
use crate::features::region::Region;
use crate::features::registry::Property;
use crate::features::registry::State;

/// `state` with the thickness that its neighbours give it, as vanilla's
/// `SpeleothemBlock` does. A block that does not point up or down stays as it is.
pub(crate) fn thickness(region: &Region, pos: [i32; 3], state: State) -> State {
    let registry = &region.shared.registry;
    let Some(tip) = registry
        .get(state, Property::VerticalDirection)
        .and_then(Dir::parse)
    else {
        return state;
    };
    let at = |pos: [i32; 3]| region.get(pos[0], pos[1], pos[2]);
    let points = |state: State, dir: Dir| {
        registry.has_property(state, Property::Thickness)
            && registry.get(state, Property::VerticalDirection) == Some(dir.name())
    };
    let front = at(tip.from(pos));
    let thickness = if points(front, tip.opposite())
        && registry.block_index(front) == registry.block_index(state)
    {
        let merge = registry.get(state, Property::Thickness) == Some("tip_merge")
            || registry.get(front, Property::Thickness) == Some("tip_merge");
        if merge { "tip_merge" } else { "tip" }
    } else if !points(front, tip) {
        "tip"
    } else if !matches!(
        registry.get(front, Property::Thickness),
        Some("tip" | "tip_merge")
    ) {
        if points(at(tip.opposite().from(pos)), tip) {
            "middle"
        } else {
            "base"
        }
    } else {
        "frustum"
    };
    registry.with(state, Property::Thickness, thickness)
}

/// What a pointed block becomes when its neighbour `towards` changes; `None` for other
/// blocks. Only a change above
/// or below does anything, and none does to a block that has lost what holds it: vanilla
/// leaves that one to fall or break in a later tick.
pub(super) fn update(region: &Region, state: State, pos: [i32; 3], towards: Dir) -> Option<State> {
    let registry = &region.shared.registry;
    if !registry.has_property(state, Property::Thickness) {
        return None;
    }
    let tip = Dir::parse(registry.get(state, Property::VerticalDirection)?)?;
    let at = towards.from(pos);
    let behind = region.get(at[0], at[1], at[2]);
    let held = || {
        let same = registry.block_index(behind) == registry.block_index(state)
            && registry.get(behind, Property::VerticalDirection) == Some(tip.name());
        same || region.is_sturdy(at, tip)
    };
    let reshapes = towards == tip || (towards == tip.opposite() && held());
    Some(if reshapes {
        thickness(region, pos, state)
    } else {
        state
    })
}

#[cfg(test)]
mod tests {
    use crate::features::promote::promote;
    use crate::features::region::tests::{air_region, shared};
    use crate::features::registry::Property;

    /// Decoration can plan two tips that meet and grow only one. Where vanilla marked the
    /// position, its pass after generation makes that one a plain tip again.
    #[test]
    fn a_marked_tip_without_a_partner_is_merged_no_more() {
        for (block, direction) in [
            ("minecraft:pointed_dripstone", "up"),
            ("minecraft:sulfur_spike", "down"),
        ] {
            let mut region = air_region(shared());
            let state = format!("{block}[thickness=tip_merge,vertical_direction={direction}]");
            let state = region.shared.registry.parse(&state).unwrap();
            assert!(region.set(5, 1, 5, state));
            region.mark(5, 1, 5);
            promote(&mut region, (0, 0));
            let got = region.get(5, 1, 5);
            assert_eq!(
                region.shared.registry.get(got, Property::Thickness),
                Some("tip")
            );
        }
    }
}
