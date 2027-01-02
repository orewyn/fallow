use alloc::collections::BTreeMap;

use super::copper::{Chest, Side, copper_stage, join, property};
use super::pattern::{Golem, Part, Pos, find};

fn world(blocks: &[(Pos, Part)]) -> impl FnMut(Pos) -> Part {
    let blocks: BTreeMap<Pos, Part> = blocks.iter().copied().collect();
    move |pos| blocks.get(&pos).copied().unwrap_or(Part::Air)
}

/// The T of an iron golem lying flat, its foot to the west of the head's place.
const FLAT: [(Pos, Part); 5] = [
    ([0, 0, 0], Part::Head),
    ([-1, 0, 0], Part::Iron),
    ([-1, 0, -1], Part::Iron),
    ([-1, 0, 1], Part::Iron),
    ([-2, 0, 0], Part::Iron),
];

#[test]
fn a_golem_is_found_lying_down() {
    let built = find([0, 0, 0], world(&FLAT));
    assert_eq!(
        built.map(|b| (b.golem, b.feet, b.blocks.len())),
        Some((Golem::Iron, [-2, 0, 0], 5))
    );
}

#[test]
fn an_iron_golem_needs_air_beside_its_foot() {
    let mut blocks = FLAT.to_vec();
    blocks.push(([-2, 0, 1], Part::Other));
    assert_eq!(find([0, 0, 0], world(&blocks)), None);
}

#[test]
fn a_copper_golem_stands_where_its_head_was() {
    let upside_down = [([0, 0, 0], Part::Head), ([0, 1, 0], Part::Copper)];
    let built = find([0, 0, 0], world(&upside_down));
    assert_eq!(
        built.map(|b| (b.golem, b.feet, b.chest)),
        Some((Golem::Copper, [0, 0, 0], Some([0, 1, 0])))
    );
}

#[test]
fn a_joined_chest_takes_the_less_weathered_block() {
    assert_eq!(copper_stage("minecraft:waxed_exposed_copper"), "exposed");
    let chest = |block| Chest::of(block);
    let both = join(&chest("oxidized_copper"), &chest("exposed_copper"));
    assert_eq!(both.0, "exposed_copper_chest");
    // One has wax and one has not: both lose it.
    let both = join(&chest("waxed_copper_block"), &chest("weathered_copper"));
    assert_eq!(both.0, "copper_chest");
    let both = join(
        &chest("waxed_oxidized_copper"),
        &chest("waxed_exposed_copper"),
    );
    assert_eq!(both.0, "waxed_exposed_copper_chest");
}

#[test]
fn the_side_of_a_chest_turns_with_it() {
    assert_eq!(Side::Clockwise.step("north"), [1, 0, 0]);
    assert_eq!(Side::CounterClockwise.step("west"), [0, 0, 1]);
    let state = "minecraft:copper_chest[facing=east,type=single,waterlogged=false]";
    assert_eq!(property(state, "facing"), "east");
    assert_eq!(property("minecraft:air", "facing"), "");
}
