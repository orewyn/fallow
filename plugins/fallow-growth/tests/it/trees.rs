//! The trees that a plugin asks for, which `fallow:growth` grows. `examples/grove` asks.

use orewyn::test::prelude::*;

const ASK: u64 = 5;
const LAST: u64 = 100;

/// A player asks for the tree of what `plant` sets on dirt at 4, 101, 4, after `around`.
fn asked(plant: &'static str, around: &'static str, then: impl Fn(&str, &str) + 'static) {
    Scenario::new()
        .plugin_under_test()
        .sibling("fallow-example-grove")
        .arena()
        .player("alice")
        .operator("alice", 4)
        .console(1, "gamerule random_tick_speed 0")
        .console(1, "setblock 4 100 4 dirt")
        .console(1, plant)
        .console(2, around)
        .at(ASK, "alice", Action::Command("sapling 4 101 4".into()))
        .observe_block(LAST, "alice", 4, 101, 4)
        .steps(LAST + 2)
        .assert(move |view| {
            then(
                &view.blocks("alice").join(";"),
                &view.messages("alice").join("\n"),
            );
        });
}

/// Vanilla's plant and the block at its place once it grew.
fn grows(plant: &'static str, into: &'static str) {
    asked(
        plant,
        "gamerule random_tick_speed 0",
        move |blocks, said| {
            assert!(blocks.contains(into), "{blocks}");
            assert!(said.contains("grew: Ok(true)"), "{said}");
        },
    );
}

#[test]
fn a_sapling_grows_its_tree() {
    grows("setblock 4 101 4 minecraft:oak_sapling", "oak_log");
}

#[test]
fn an_azalea_grows_its_tree() {
    grows("setblock 4 101 4 minecraft:azalea", "oak_log");
}

#[test]
fn a_mushroom_grows_huge() {
    grows("setblock 4 101 4 minecraft:brown_mushroom", "mushroom_stem");
}

#[test]
fn a_sapling_without_room_stays() {
    asked(
        "setblock 4 101 4 minecraft:oak_sapling",
        "setblock 4 102 4 stone",
        |blocks, said| {
            assert!(blocks.contains("oak_sapling"), "{blocks}");
            assert!(said.contains("grew: Ok(false)"), "{said}");
        },
    );
}
