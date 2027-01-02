//! A pale moss carpet that climbs the faces beside it, sometimes with
//! a second layer above.

use crate::features::predicate::Dir;
use crate::features::region::Region;
use crate::features::registry::Property;
use crate::features::registry::{State, StateRegistry, flag};
use crate::random::RandomSource;

const CARPET: &str = "minecraft:pale_moss_carpet";

/// The horizontal directions, with the property of each.
const SIDES: [(Dir, Property); 4] = [
    (Dir::North, Property::North),
    (Dir::East, Property::East),
    (Dir::South, Property::South),
    (Dir::West, Property::West),
];

fn is_carpet(region: &Region, state: State) -> bool {
    region.shared.registry.name(state) == CARPET
}

fn base(region: &Region, state: State) -> bool {
    region.shared.registry.get(state, Property::Bottom) == Some("true")
}

fn side(region: &Region, state: State, property: Property) -> &str {
    region
        .shared
        .registry
        .get(state, property)
        .unwrap_or("none")
}

/// The sides of the carpet `state` at `pos`.
// complexity: 22, from before the limit (#1446)
pub fn updated(region: &Region, mut state: State, pos: [i32; 3], create_sides: bool) -> State {
    let create_sides = create_sides || base(region, state);
    let [x, y, z] = pos;
    for (dir, property) in SIDES {
        let mut value = "none";
        if region.can_attach(pos, dir) {
            value = if create_sides {
                "low"
            } else {
                side(region, state, property)
            };
        }
        if value == "low" {
            let above = region.get(x, y + 1, z);
            if is_carpet(region, above)
                && side(region, above, property) != "none"
                && !base(region, above)
            {
                value = "tall";
            }
            if !base(region, state) {
                let below = region.get(x, y - 1, z);
                if is_carpet(region, below) && side(region, below, property) == "none" {
                    value = "none";
                }
            }
        }
        state = region.shared.registry.with(state, property, value);
    }
    state
}

/// Whether the carpet stands on `support`: the lower layer on any block, the upper one only on a
/// lower one.
pub fn stands(registry: &StateRegistry, state: State, support: State) -> bool {
    let is_base = |state| registry.get(state, Property::Bottom) == Some("true");
    if is_base(state) {
        !registry.has(support, flag::AIR)
    } else {
        registry.block_index(support) == registry.block_index(state) && is_base(support)
    }
}

/// Whether the carpet has any face.
pub fn has_faces(region: &Region, state: State) -> bool {
    base(region, state) || SIDES.iter().any(|&(_, p)| side(region, state, p) != "none")
}

/// The second layer above the carpet at `pos`, if one comes.
fn topper(region: &mut Region, pos: [i32; 3]) -> Option<State> {
    let above = [pos[0], pos[1] + 1, pos[2]];
    let previous = region.get(above[0], above[1], above[2]);
    let carpet_above = is_carpet(region, previous);
    let registry = &region.shared.registry;
    if (carpet_above && base(region, previous))
        || (!carpet_above && !registry.has(previous, flag::REPLACEABLE))
    {
        return None;
    }
    let bare = registry.with(registry.default_state(CARPET)?, "bottom", "false");
    let mut state = updated(region, bare, above, true);
    for (_, property) in SIDES {
        if side(region, state, property) != "none"
            && !region
                .level_random()
                .is_some_and(RandomSource::next_boolean)
        {
            state = region.shared.registry.with(state, property, "none");
        }
    }
    (has_faces(region, state) && state != previous).then_some(state)
}

/// Places the carpet.
pub fn place_at(region: &mut Region, pos: [i32; 3]) {
    let Some(plain) = region.shared.registry.default_state(CARPET) else {
        return;
    };
    let lower = updated(region, plain, pos, true);
    let [x, y, z] = pos;
    region.set(x, y, z, lower);
    if let Some(upper) = topper(region, pos) {
        region.set(x, y + 1, z, upper);
        let lower = updated(region, lower, pos, true);
        region.set(x, y, z, lower);
    }
}
