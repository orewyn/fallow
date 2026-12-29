//! What vanilla does to the plants that decoration leaves without their support.

use crate::features::predicate::Dir;
use crate::features::promote::{promote, update_shape};
use crate::features::region::Region;
use crate::features::region::tests::{air_region, shared};
use crate::features::registry::State;
use crate::features::survive::can_survive;

fn state(region: &Region, name: &str) -> State {
    region.shared.registry.default_state(name).unwrap()
}

/// A ruined portal turns the ground under a grass that is there into magma, which marks the
/// block above it, so the grass breaks when the chunk becomes full.
#[test]
fn magma_and_soul_sand_mark_the_block_above_them() {
    for ground in ["minecraft:magma_block", "minecraft:soul_sand"] {
        let mut region = air_region(shared());
        let [air, grass, ground] =
            ["minecraft:air", "minecraft:short_grass", ground].map(|name| state(&region, name));
        region.set(2, 71, 0, grass);
        region.set(2, 70, 0, ground);
        region.set(4, 71, 0, grass);
        region.set_unmarked(4, 70, 0, ground);
        promote(&mut region, (0, 0));
        assert_eq!(region.get(2, 71, 0), air);
        // A jigsaw piece marks nothing.
        assert_eq!(region.get(4, 71, 0), grass);
    }
}

#[test]
fn a_spore_blossom_hangs_from_a_block_and_not_from_leaves() {
    let mut region = air_region(shared());
    let [blossom, stone, leaves] = [
        "minecraft:spore_blossom",
        "minecraft:stone",
        "minecraft:azalea_leaves",
    ]
    .map(|name| state(&region, name));
    region.set(0, 71, 0, stone);
    region.set(2, 71, 0, leaves);
    assert!(can_survive(&region, blossom, [0, 70, 0]));
    assert!(!can_survive(&region, blossom, [2, 70, 0]));
}

/// Vanilla asks the top face of the block above a vine, also for the vine's top face.
#[test]
fn a_vine_drops_its_top_face_under_a_bottom_stair() {
    let mut region = air_region(shared());
    let [air, vine, stone, stairs] = [
        "minecraft:air",
        "minecraft:vine",
        "minecraft:stone",
        "minecraft:white_wool_stairs",
    ]
    .map(|name| state(&region, name));
    let top = region.shared.registry.with(vine, "up", "true");
    region.set(0, 70, 0, top);
    region.set(0, 71, 0, stairs);
    assert_eq!(update_shape(&region, top, [0, 70, 0], Dir::West), air);
    region.set(0, 71, 0, stone);
    assert_eq!(update_shape(&region, top, [0, 70, 0], Dir::West), top);
}

/// The lower layer of a pale moss carpet stands on any block, and the upper layer only on a
/// lower one. A tree that puts leaves where the lower layer was leaves no upper layer.
#[test]
fn a_moss_carpet_stands_only_where_vanilla_lets_it() {
    let mut region = air_region(shared());
    let [air, carpet, stone] = [
        "minecraft:air",
        "minecraft:pale_moss_carpet",
        "minecraft:stone",
    ]
    .map(|name| state(&region, name));
    let low = region.shared.registry.with(carpet, "south", "low");
    let upper = region.shared.registry.with(low, "bottom", "false");
    assert!(!can_survive(&region, carpet, [0, 70, 0]));
    region.set(0, 69, 0, stone);
    assert!(can_survive(&region, carpet, [0, 70, 0]));
    region.set(0, 70, 1, stone);
    region.set(0, 69, 0, low);
    assert!(can_survive(&region, upper, [0, 70, 0]));
    region.set(0, 69, 0, stone);
    assert_eq!(update_shape(&region, upper, [0, 70, 0], Dir::Down), air);
}
