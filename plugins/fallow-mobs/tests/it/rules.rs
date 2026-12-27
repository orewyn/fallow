//! The rules of the bodies of the mobs of a world that names `fallow:mobs`, seen with the
//! shears of a dispenser.

use orewyn::test::prelude::*;

/// A dispenser with shears that faces the block in which a `mob` stands, and is powered. A
/// fence keeps the mob there.
fn sheared(mob: &str) -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .mobs("fallow:mobs")
        .player("alice")
        .watch_entities("alice")
        .console(1, "fill 3 64 -1 5 64 1 minecraft:oak_fence")
        .console(
            2,
            "setblock 3 64 0 minecraft:dispenser[facing=east]{Items:[{Slot:0b,id:\"minecraft:shears\",count:1}]}",
        )
        .console(2, "setblock 4 64 0 minecraft:air")
        .console(3, &format!("summon minecraft:{mob} 4.5 64 0.5"))
        .console(20, "setblock 2 64 0 minecraft:redstone_block")
        .steps(60)
}

fn seen(view: &View, kind: &str) -> bool {
    view.entities("alice").iter().any(|s| s.kind == kind)
}

#[test]
fn a_shorn_sheep_drops_its_wool() {
    sheared("sheep").assert(|view| {
        assert!(seen(view, "item"), "{:?}", view.entities("alice"));
    });
}

#[test]
fn a_mooshroom_turns_into_a_cow_under_the_shears() {
    sheared("mooshroom").assert(|view| {
        assert!(seen(view, "cow"), "{:?}", view.entities("alice"));
    });
}

#[test]
fn a_snow_golem_that_the_part_does_not_run_still_loses_its_pumpkin() {
    sheared("snow_golem").assert(|view| {
        assert!(seen(view, "item"), "{:?}", view.entities("alice"));
    });
}
