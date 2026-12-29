//! Chorus flowers, which grow into trees on end stone. Orewyn breaks what loses its support.

use alloc::vec::Vec;

use orewyn::chunks::behaviour::{Effect, Pos, Side};
use orewyn::chunks::ticks::Reaction;

use super::{Cx, Dice, Growth, HORIZONTAL, SIDES, side_name};
use fallow_world_gen::features::State;
use fallow_world_gen::running::World;

const PLANT: &str = "minecraft:chorus_plant";
const FLOWER: &str = "minecraft:chorus_flower";
const END_STONE: &str = "minecraft:end_stone";
/// The level events of a flower that grows and one that dies.
const GREW: i32 = 1033;
const DIED: i32 = 1034;

pub(crate) struct ChorusFlower;

/// Whether every horizontal neighbour of `pos` but the one on `from` is air.
fn alone(cx: Cx<'_>, pos: Pos, from: Option<Side>) -> bool {
    HORIZONTAL
        .into_iter()
        .filter(|&s| Some(s) != from)
        .all(|s| cx.empty(s.from(pos)))
}

/// The plant in place of the flower, connected to what it joins and to each of `more`.
fn connected(cx: Cx<'_>, more: &[Side]) -> State {
    SIDES.into_iter().fold(cx.default_of(PLANT), |state, side| {
        let next = cx.at(side.from(cx.pos));
        let joins = matches!(cx.w.name(next), PLANT | FLOWER)
            || side == Side::Down && cx.w.tagged(next, "supports_chorus_plant");
        cx.set_flag(state, side_name(side), joins || more.contains(&side))
    })
}

/// Whether the flower may still climb, and whether it stands on a stem on end stone.
fn climbs(cx: Cx<'_>, dice: &mut Dice<'_>) -> (bool, bool) {
    let mut at = Side::Down.from(cx.pos);
    let below = cx.w.name(cx.at(at));
    if below != PLANT {
        return (below == END_STONE || cx.empty(at), false);
    }
    let (mut height, mut stone) = (1, false);
    for _ in 0..4 {
        at = Side::Down.from(at);
        match cx.w.name(cx.at(at)) {
            PLANT => height += 1,
            name => {
                stone = name == END_STONE;
                break;
            }
        }
    }
    let grows = height < 2 || height <= dice.below(if stone { 5 } else { 4 });
    (grows, stone)
}

/// The flower grows upward or sideways, or dies.
fn grow(cx: Cx<'_>, age: u32, dice: &mut Dice<'_>) -> Reaction {
    let above = Side::Up.from(cx.pos);
    let (up, stone) = climbs(cx, dice);
    let mut blocks = Vec::new();
    let mut grown = Vec::new();
    if up && alone(cx, above, None) && cx.empty(Side::Up.from(above)) {
        grown.push(Side::Up);
        blocks.push((above, cx.state));
    } else if age < 4 {
        for _ in 0..dice.below(4) + u32::from(stone) {
            let Some(side) = dice.pick(&HORIZONTAL) else {
                break;
            };
            let target = side.from(cx.pos);
            let free = cx.empty(target)
                && cx.empty(Side::Down.from(target))
                && alone(cx, target, Some(side.opposite()));
            if free && !grown.contains(&side) {
                grown.push(side);
                blocks.push((target, cx.set_number(cx.state, "age", age + 1)));
            }
        }
    }
    let (next, event) = if grown.is_empty() {
        (cx.set_number(cx.state, "age", 5), DIED)
    } else {
        (connected(cx, &grown), GREW)
    };
    blocks.push((cx.pos, next));
    Reaction {
        blocks,
        effects: vec![(cx.pos, Effect::Level { event, data: 0 })],
        ..Reaction::default()
    }
}

impl Growth for ChorusFlower {
    fn ticks(&self, w: &World<'_>, state: State) -> bool {
        w.prop(state, "age") != "5"
    }

    fn random(&self, cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
        let age = cx.number(cx.state, "age");
        if age >= 5 || !cx.empty(Side::Up.from(cx.pos)) {
            return Reaction::default();
        }
        grow(cx, age, dice)
    }
}
