//! What a player sees of the turtles of a world that names `fallow:mobs`.

use orewyn::test::prelude::*;

use crate::instance::watched;

#[test]
fn fed_turtles_walk_to_their_home_beach_and_lay_eggs_there() {
    // A beach to the west, 16 blocks away: the home that both have saved. The floor between
    // takes no egg.
    let home = "{home_pos:[I;-14,63,0]}";
    let mut scenario = watched()
        // The arena ends at x -8: the way there and the beach stand on stone of their own.
        .console(1, "fill -18 62 -6 -8 62 6 minecraft:stone")
        .console(1, "fill -11 63 -6 -8 63 6 minecraft:stone")
        .console(1, "fill -18 63 -4 -10 63 4 minecraft:sand")
        .console(1, "gamemode survival alice")
        .console(1, "give alice minecraft:seagrass 2")
        .console(2, &format!("summon minecraft:turtle 2.5 64 0.5 {home}"))
        .at(20, "alice", Action::UseEntity("turtle".into()))
        // The second appears nearer to alice than the first.
        .console(22, &format!("summon minecraft:turtle 0.5 64 1.5 {home}"))
        .at(40, "alice", Action::UseEntity("turtle".into()));
    for x in -18..=-10 {
        for z in -4..=4 {
            scenario = scenario.observe_block(1_000, "alice", x, 64, z);
        }
    }
    scenario.steps(1_005).assert(|view| {
        let blocks = view.blocks("alice");
        let laid = blocks.iter().filter(|b| b.contains("turtle_egg")).count();
        assert_eq!(laid, 1, "{:?}", view.entities("alice").last());
    });
}

#[test]
fn a_baby_turtle_drops_a_scute_when_it_grows_up() {
    watched()
        .console(2, "summon minecraft:turtle 4.5 64 0.5 {Age:-40}")
        .steps(200)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(seen.iter().any(|s| s.kind == "item"), "{seen:?}");
        });
}
