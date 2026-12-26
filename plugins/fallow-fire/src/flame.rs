//! Fire and soul fire: which state fire takes at a place. Spreading is in [`crate::spread`] and
//! lava setting things alight in [`crate::lava`].

use alloc::string::ToString as _;

use fallow_world_gen::features::State;
use fallow_world_gen::running::World;
use orewyn::chunks::behaviour::{Pos, Side};

pub(crate) const SIDES: [Side; 6] = [
    Side::Down,
    Side::Up,
    Side::North,
    Side::South,
    Side::West,
    Side::East,
];

/// Vanilla's `getFireTickDelay`: a tick of fire is due after 30 to 39 ticks.
pub(crate) fn delay(random: u32) -> u32 {
    30 + random % 10
}

/// The odds of a state: `(catch, burn)`. A waterlogged block has none.
pub(crate) fn odds(w: &World<'_>, state: State) -> (u32, u32) {
    if w.prop(state, "waterlogged") == "true" {
        return (0, 0);
    }
    let found = w.data.flammable.get(w.name(state));
    found.copied().unwrap_or_default()
}

fn can_burn(w: &World<'_>, state: State) -> bool {
    odds(w, state).0 > 0
}

pub(crate) fn beside_fuel(w: &World<'_>, pos: Pos) -> bool {
    SIDES.iter().any(|s| can_burn(w, w.get(s.from(pos))))
}

/// The fire that a new flame at `pos` is: vanilla's `BaseFireBlock.getState`.
pub(crate) fn state_at(w: &World<'_>, pos: Pos) -> Option<State> {
    let below_pos = Side::Down.from(pos);
    let below = w.get(below_pos);
    if w.tagged(below, "soul_fire_base_blocks") {
        return w.data.registry.default_state("minecraft:soul_fire");
    }
    let mut state = w.data.registry.default_state("minecraft:fire")?;
    if can_burn(w, below) || w.sturdy(below, Side::Up) {
        return Some(state);
    }
    // Fire with nothing to stand on clings to the faces that can burn.
    for (side, face) in [
        (Side::Up, "up"),
        (Side::North, "north"),
        (Side::South, "south"),
        (Side::West, "west"),
        (Side::East, "east"),
    ] {
        let value = if can_burn(w, w.get(side.from(pos))) {
            "true"
        } else {
            "false"
        };
        state = w.with(state, face, value);
    }
    Some(state)
}

/// [`state_at`] with an age, for fire that keeps burning.
pub(crate) fn aged(w: &World<'_>, pos: Pos, age: u32) -> Option<State> {
    let state = state_at(w, pos)?;
    Some(w.with(state, "age", &age.to_string()))
}

pub(crate) fn age(w: &World<'_>, state: State) -> u32 {
    w.prop(state, "age").parse().unwrap_or(0)
}
