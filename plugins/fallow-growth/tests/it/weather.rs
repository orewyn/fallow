//! What the weather leaves on blocks, which the plugin does in place of Orewyn: ice, snow
//! layers and filled cauldrons.

use orewyn::test::prelude::*;

const LAST: u64 = 300;

fn arena() -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .console(1, "gamerule random_tick_speed 1000")
}

/// The arena, with the ground near the spawn turned into snowy plains.
fn cold() -> Scenario {
    // `/fillbiome` is a command of the part `fallow-commands`.
    arena()
        .sibling("fallow-commands")
        .console(1, "fillbiome -8 60 -8 7 71 7 minecraft:snowy_plains")
}

#[test]
fn cold_water_freezes_with_no_snowfall() {
    cold()
        .console(2, "setblock 2 63 2 minecraft:water")
        .observe_block(LAST, "alice", 2, 63, 2)
        .observe_block(LAST, "alice", 4, 64, 4)
        .steps(LAST + 2)
        .assert(|view| {
            let seen = view.blocks("alice").join(" ");
            assert!(seen.contains("minecraft:ice"), "{seen}");
            assert!(!seen.contains("minecraft:snow"), "{seen}");
        });
}

#[test]
fn snow_piles_up_as_high_as_the_rule_lets_it() {
    cold()
        .console(1, "gamerule max_snow_accumulation_height 3")
        .console(2, "weather rain")
        .observe_block(LAST * 2, "alice", 4, 64, 4)
        .steps(LAST * 2 + 2)
        .assert(|view| {
            let seen = view.blocks("alice").join(" ");
            assert!(seen.contains("snow[layers=3]"), "{seen}");
        });
}

#[test]
fn rain_fills_cauldrons_and_leaves_warm_ground_bare() {
    let mut scenario = arena()
        // Many cauldrons, so that one of them is soon picked.
        .console(2, "fill 0 64 2 7 64 5 minecraft:cauldron")
        .console(3, "weather rain")
        .observe_block(LAST, "alice", 4, 64, 8);
    for x in 0..8 {
        scenario = scenario.observe_block(LAST, "alice", x, 64, 3);
    }
    scenario.steps(LAST + 2).assert(|view| {
        let seen = view.blocks("alice").join(" ");
        assert!(seen.contains("water_cauldron"), "{seen}");
        assert!(!seen.contains("minecraft:snow"), "{seen}");
    });
}
