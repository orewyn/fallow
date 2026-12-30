//! What a projectile does to the block that it hits.

use orewyn::test::prelude::*;

/// `block`, which a dispenser then throws `item` at. Chorus flowers and dripstone stand on the
/// block that the console sets first.
fn shot(block: &str, item: &str) -> Scenario {
    let dispenser = format!(
        "setblock 2 64 0 minecraft:dispenser[facing=east]{{Items:[{{Slot:0b,id:\"minecraft:{item}\",count:1}}]}}"
    );
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .console(1, "gamerule random_tick_speed 0")
        .console(2, &format!("setblock 3 64 0 minecraft:{block}"))
        .console(3, &dispenser)
        .console(5, "setblock 1 64 0 minecraft:redstone_block")
        .observe_block(40, "alice", 3, 64, 0)
        .steps(42)
}

fn leaves(scenario: Scenario, then: &'static str) {
    scenario.assert(move |view| {
        let seen = view.blocks("alice").join(" ");
        assert!(seen.contains(then), "{seen}");
    });
}

/// A chorus flower on end stone, with the rule `projectiles_can_break_blocks` at `breaks`.
fn flower(breaks: bool) -> Scenario {
    shot("chorus_flower", "snowball")
        .console(
            1,
            &format!("gamerule projectiles_can_break_blocks {breaks}"),
        )
        .console(1, "setblock 3 63 0 minecraft:end_stone")
}

#[test]
fn a_snowball_breaks_a_chorus_flower() {
    leaves(flower(true), "3,64,0 minecraft:air");
}

#[test]
fn a_chorus_flower_stays_while_projectiles_break_nothing() {
    leaves(flower(false), "3,64,0 minecraft:chorus_flower");
}

#[test]
fn a_snowball_leaves_dripstone() {
    leaves(
        shot("pointed_dripstone", "snowball"),
        "3,64,0 minecraft:pointed_dripstone",
    );
}

#[test]
fn amethyst_chimes() {
    shot("amethyst_block", "snowball").assert(|view| {
        let sounds = view.log().of_kind("sound");
        let chime = sounds
            .iter()
            .any(|o| format!("{o:?}").contains("block.amethyst_block.chime"));
        assert!(chime, "{sounds:?}");
    });
}
