//! Chorus flowers and speleothems grow by random ticks, drip and melt. Each case ends in a state
//! that no later tick changes, so it does not matter in which tick the rule acts.

use orewyn::test::prelude::*;

const LAST: u64 = 400;
/// How many sulfur spikes hang side by side, so that one of them surely grows.
const SPIKES: i32 = 8;

fn ticking() -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .console(1, "gamerule random_tick_speed 4096")
}

#[test]
fn a_chorus_flower_grows_and_leaves_a_stem() {
    ticking()
        .console(1, "setblock 2 63 0 minecraft:end_stone")
        .console(1, "setblock 2 64 0 minecraft:chorus_flower")
        .observe_block(LAST, "alice", 2, 64, 0)
        .steps(LAST + 2)
        .assert(|view| {
            let seen = view.blocks("alice").join(" ");
            assert!(seen.contains("chorus_plant"), "{seen}");
        });
}

#[test]
fn a_sulfur_spike_under_sulfur_grows_longer() {
    let mut scenario = ticking();
    for x in 0..SPIKES {
        let spike = "minecraft:sulfur_spike[vertical_direction=down]";
        scenario = scenario
            .console(1, &format!("setblock {x} 91 0 minecraft:sulfur"))
            .console(1, &format!("setblock {x} 90 0 {spike}"))
            .observe_block(LAST, "alice", x, 89, 0);
    }
    scenario.steps(LAST + 2).assert(|view| {
        let seen = view.blocks("alice").join(" ");
        assert!(seen.contains("sulfur_spike"), "{seen}");
    });
}

#[test]
fn lava_drips_through_a_stalactite_into_a_cauldron() {
    let tip = "minecraft:pointed_dripstone[vertical_direction=down]";
    ticking()
        .console(1, "setblock 2 68 0 minecraft:lava")
        .console(1, "setblock 2 67 0 minecraft:stone")
        .console(1, &format!("setblock 2 66 0 {tip}"))
        .console(1, "setblock 2 64 0 minecraft:cauldron")
        .observe_block(LAST, "alice", 2, 64, 0)
        .steps(LAST + 2)
        .assert(|view| {
            let seen = view.blocks("alice").join(" ");
            assert!(seen.contains("lava_cauldron"), "{seen}");
        });
}

#[test]
fn an_icicle_over_magma_melts() {
    let icicle = "minecraft:icicle[vertical_direction=down]";
    ticking()
        .console(1, "setblock 2 68 0 minecraft:stone")
        .console(1, "setblock 2 65 0 minecraft:magma_block")
        .console(1, &format!("setblock 2 67 0 {icicle}"))
        .console(1, &format!("setblock 2 66 0 {icicle}"))
        // The top of a column never melts; what hangs under it does.
        .observe_block(LAST, "alice", 2, 66, 0)
        .steps(LAST + 2)
        .assert(|view| {
            let seen = view.blocks("alice").join(" ");
            assert!(seen.contains("air"), "{seen}");
        });
}

#[test]
fn coral_dies_out_of_water() {
    ticking()
        .console(1, "setblock 2 64 0 minecraft:brain_coral_block")
        .console(2, "setblock 2 65 0 minecraft:stone")
        .observe_block(LAST, "alice", 2, 64, 0)
        .steps(LAST + 2)
        .assert(|view| {
            let seen = view.blocks("alice").join(" ");
            assert!(seen.contains("dead_brain_coral_block"), "{seen}");
        });
}
