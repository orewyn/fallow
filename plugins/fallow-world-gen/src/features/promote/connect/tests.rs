//! The shapes that stairs, walls and doors take from their neighbours.

use crate::features::predicate::Dir;
use crate::features::promote::update_shape;
use crate::features::region::Region;
use crate::features::region::tests::{air_region, shared};

fn put(region: &mut Region, pos: [i32; 3], state: &str) {
    let state = region.shared.registry.parse(state).unwrap();
    assert!(region.set(pos[0], pos[1], pos[2], state));
}

/// The value of `property` at `pos` after an update from `towards`.
fn updated<'a>(region: &'a Region, pos: [i32; 3], towards: Dir, property: &str) -> &'a str {
    let state = update_shape(region, region.get(pos[0], pos[1], pos[2]), pos, towards);
    region.shared.registry.get(state, property).unwrap()
}

#[test]
fn a_stair_turns_only_beside_a_stair_that_crosses_it() {
    let mut region = air_region(shared());
    let stair = "minecraft:oak_stairs[facing=north,half=bottom,shape=outer_right]";
    put(&mut region, [5, 0, 5], stair);
    assert_eq!(updated(&region, [5, 0, 5], Dir::North, "shape"), "straight");
    put(
        &mut region,
        [5, 0, 4],
        "minecraft:oak_stairs[facing=west,half=bottom]",
    );
    assert_eq!(
        updated(&region, [5, 0, 5], Dir::North, "shape"),
        "outer_left"
    );
}

#[test]
fn a_wall_joins_walls_low_or_tall_and_raises_a_post_at_a_corner() {
    let mut region = air_region(shared());
    put(&mut region, [5, 0, 5], "minecraft:cobblestone_wall");
    put(&mut region, [6, 0, 5], "minecraft:cobblestone_wall");
    assert_eq!(updated(&region, [5, 0, 5], Dir::East, "east"), "low");
    assert_eq!(updated(&region, [5, 0, 5], Dir::East, "up"), "true");
    put(&mut region, [5, 1, 5], "minecraft:stone");
    assert_eq!(updated(&region, [5, 0, 5], Dir::East, "east"), "tall");
}

#[test]
fn leaves_above_make_a_wall_side_tall() {
    let mut region = air_region(shared());
    put(&mut region, [5, 0, 5], "minecraft:cobblestone_wall");
    put(&mut region, [6, 0, 5], "minecraft:cobblestone_wall");
    put(&mut region, [5, 1, 5], "minecraft:spruce_leaves");
    assert_eq!(updated(&region, [5, 0, 5], Dir::East, "east"), "tall");
}

#[test]
fn a_lower_door_half_follows_the_upper_one() {
    let mut region = air_region(shared());
    let lower = "minecraft:jungle_door[half=lower,facing=west,hinge=right]";
    let upper = "minecraft:jungle_door[half=upper,facing=south,hinge=left]";
    put(&mut region, [5, 0, 5], lower);
    put(&mut region, [5, 1, 5], upper);
    assert_eq!(updated(&region, [5, 0, 5], Dir::Up, "facing"), "south");
    assert_eq!(updated(&region, [5, 0, 5], Dir::Up, "hinge"), "left");
    assert_eq!(updated(&region, [5, 0, 5], Dir::Up, "half"), "lower");
}

/// A mirrored template keeps the types of a double chest, so that neither half points at the
/// other any more, and vanilla's shape update makes each one single (#511).
#[test]
fn chest_halves_that_point_away_from_each_other_become_single() {
    let mut region = air_region(shared());
    put(
        &mut region,
        [5, 0, 5],
        "minecraft:chest[facing=north,type=left]",
    );
    put(
        &mut region,
        [6, 0, 5],
        "minecraft:chest[facing=north,type=right]",
    );
    assert_eq!(updated(&region, [5, 0, 5], Dir::East, "type"), "left");
    assert_eq!(updated(&region, [6, 0, 5], Dir::West, "type"), "right");
    put(
        &mut region,
        [5, 0, 5],
        "minecraft:chest[facing=north,type=right]",
    );
    put(
        &mut region,
        [6, 0, 5],
        "minecraft:chest[facing=north,type=left]",
    );
    assert_eq!(updated(&region, [5, 0, 5], Dir::West, "type"), "single");
    assert_eq!(updated(&region, [6, 0, 5], Dir::East, "type"), "single");
}

#[test]
fn a_single_chest_takes_the_other_half_of_a_chest_that_points_at_it() {
    let mut region = air_region(shared());
    put(&mut region, [5, 0, 5], "minecraft:chest[facing=north]");
    put(
        &mut region,
        [6, 0, 5],
        "minecraft:chest[facing=north,type=right]",
    );
    assert_eq!(updated(&region, [5, 0, 5], Dir::East, "type"), "left");
    put(
        &mut region,
        [6, 0, 5],
        "minecraft:trapped_chest[facing=north,type=right]",
    );
    assert_eq!(updated(&region, [5, 0, 5], Dir::East, "type"), "single");
}
