//! The blocks beside the circuits, each on an instance where only the plugin runs redstone.

use orewyn::test::prelude::*;

const BUILD: u64 = 5;
const ACT: u64 = 40;
const ENTER: u64 = 1;

/// An arena with alice at the south of the blocks, which are set in order from step `BUILD`.
fn arena(blocks: &[&str]) -> Scenario {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .without("vanilla:redstone")
        .player("alice")
        .at(ENTER, "alice", Action::MoveTo(1.5, 64.0, 3.5));
    for (step, block) in (BUILD..).zip(blocks) {
        scenario = scenario.console(step, &format!("setblock {block}"));
    }
    scenario
}

/// Looks at `at` in every step of `steps`.
fn watch(mut scenario: Scenario, steps: std::ops::Range<u64>, at: [i32; 3]) -> Scenario {
    for step in steps {
        scenario = scenario.observe_block(step, "alice", at[0], at[1], at[2]);
    }
    scenario
}

#[test]
fn a_tripwire_signals_what_is_in_it() {
    let scenario = arena(&[
        "0 64 0 minecraft:stone",
        "5 64 0 minecraft:stone",
        "1 64 0 minecraft:tripwire_hook[facing=east]",
        "4 64 0 minecraft:tripwire_hook[facing=west]",
        "2 64 0 minecraft:tripwire",
        "3 64 0 minecraft:tripwire",
        "-1 64 0 minecraft:redstone_lamp",
    ])
    .console(ACT, "summon minecraft:armor_stand 2.5 64 0.5");
    watch(scenario, ACT + 20..ACT + 21, [-1, 64, 0])
        .steps(ACT + 22)
        .assert(|view| {
            let seen = view.blocks("alice");
            assert!(seen[0].contains("lit=true"), "{seen:?}");
        });
}

#[test]
fn shears_cut_a_tripwire_without_a_signal() {
    let scenario = arena(&[
        "0 64 0 minecraft:stone",
        "5 64 0 minecraft:stone",
        "1 64 0 minecraft:tripwire_hook[facing=east]",
        "4 64 0 minecraft:tripwire_hook[facing=west]",
        "2 64 0 minecraft:tripwire",
        "3 64 0 minecraft:tripwire",
        "-1 64 0 minecraft:redstone_lamp",
    ])
    .console(BUILD, "give alice minecraft:shears")
    .at(ACT, "alice", Action::StartDig(2, 64, 0))
    .at(ACT + 5, "alice", Action::FinishDig(2, 64, 0));
    let scenario = watch(scenario, ACT + 1..ACT + 30, [-1, 64, 0]);
    watch(scenario, ACT + 30..ACT + 31, [1, 64, 0])
        .steps(ACT + 32)
        .assert(|view| {
            let seen = view.blocks("alice");
            assert!(!seen.iter().any(|s| s.contains("lit=true")), "{seen:?}");
            let hook = seen.last().unwrap();
            assert!(hook.contains("attached=false"), "{seen:?}");
        });
}

#[test]
fn a_snowball_on_a_target_gives_a_signal_for_a_while() {
    let scenario = arena(&["1 65 0 minecraft:target", "2 65 0 minecraft:redstone_lamp"])
        .console(BUILD, "give alice minecraft:snowball")
        .at(ACT, "alice", Action::UseItem(180.0, 0.0));
    watch(scenario, ACT + 1..ACT + 40, [2, 65, 0])
        .steps(ACT + 42)
        .assert(|view| {
            let seen = view.blocks("alice");
            assert!(seen.iter().any(|s| s.contains("lit=true")), "{seen:?}");
            assert!(seen.last().unwrap().contains("lit=false"), "{seen:?}");
        });
}

#[test]
fn a_powered_lightning_rod_lets_go() {
    let scenario = arena(&[
        "2 64 0 minecraft:redstone_lamp",
        "1 64 0 minecraft:lightning_rod[powered=true]",
    ]);
    watch(scenario, BUILD + 2..BUILD + 30, [2, 64, 0])
        .steps(BUILD + 32)
        .assert(|view| {
            let seen = view.blocks("alice");
            assert!(seen[0].contains("lit=true"), "{seen:?}");
            assert!(seen.last().unwrap().contains("lit=false"), "{seen:?}");
        });
}

#[test]
fn a_daylight_detector_reads_the_sky_and_a_click_inverts_it() {
    let scenario = arena(&[
        "2 64 0 minecraft:redstone_lamp",
        "1 64 0 minecraft:daylight_detector",
    ])
    .console(BUILD, "time set noon")
    .at(ACT + 10, "alice", Action::Use(1, 64, 0, Face::Up));
    let scenario = watch(scenario, ACT..ACT + 1, [2, 64, 0]);
    watch(scenario, ACT + 40..ACT + 41, [2, 64, 0])
        .steps(ACT + 42)
        .assert(|view| {
            let seen = view.blocks("alice");
            assert!(seen[0].contains("lit=true"), "{seen:?}");
            assert!(seen[1].contains("lit=false"), "{seen:?}");
        });
}

#[test]
fn breaking_a_powered_lectern_tells_the_block_below() {
    // The lamp beside the stone is two blocks from the lectern: only the stone tells it.
    let scenario = arena(&[
        "1 64 0 minecraft:stone",
        "2 64 0 minecraft:redstone_lamp",
        "1 65 0 minecraft:lectern[powered=true]",
        "3 64 0 minecraft:stone",
    ])
    .console(ACT, "setblock 1 65 0 minecraft:air");
    let scenario = watch(scenario, ACT - 1..ACT, [2, 64, 0]);
    watch(scenario, ACT + 20..ACT + 21, [2, 64, 0])
        .steps(ACT + 22)
        .assert(|view| {
            let seen = view.blocks("alice");
            assert!(seen[0].contains("lit=true"), "{seen:?}");
            assert!(seen[1].contains("lit=false"), "{seen:?}");
        });
}

#[test]
fn powered_shelves_join_into_a_chain() {
    let scenario = arena(&[
        "1 64 0 minecraft:oak_shelf[facing=south]",
        "2 64 0 minecraft:oak_shelf[facing=south]",
        "1 63 0 minecraft:redstone_block",
        "2 63 0 minecraft:redstone_block",
    ]);
    let scenario = watch(scenario, ACT..ACT + 1, [1, 64, 0]);
    watch(scenario, ACT..ACT + 1, [2, 64, 0])
        .steps(ACT + 2)
        .assert(|view| {
            let seen = view.blocks("alice");
            assert!(seen[0].contains("side_chain=left"), "{seen:?}");
            assert!(seen[1].contains("side_chain=right"), "{seen:?}");
        });
}

#[test]
fn a_jukebox_gives_a_signal_while_it_plays() {
    let scenario = arena(&["1 64 0 minecraft:jukebox", "2 64 0 minecraft:redstone_wire"])
        .console(BUILD, "give alice minecraft:music_disc_cat")
        .at(ACT, "alice", Action::Use(1, 64, 0, Face::Up));
    watch(scenario, ACT + 5..ACT + 6, [2, 64, 0])
        .steps(ACT + 7)
        .assert(|view| {
            let seen = view.blocks("alice");
            assert!(seen[0].contains("power=15"), "{seen:?}");
        });
}

#[test]
fn a_big_dripleaf_tilts_under_what_stands_on_it() {
    let scenario = arena(&["1 64 0 minecraft:big_dripleaf"]).at(
        ACT,
        "alice",
        Action::MoveTo(1.5, 64.9375, 0.5),
    );
    watch(scenario, ACT..ACT + 60, [1, 64, 0])
        .steps(ACT + 62)
        .assert(|view| {
            let seen = view.blocks("alice");
            assert!(seen.iter().any(|s| s.contains("tilt=partial")), "{seen:?}");
        });
}

#[test]
fn redstone_ore_lights_when_hit_and_goes_out() {
    let scenario = arena(&["1 64 0 minecraft:redstone_ore"])
        .console(ENTER, "gamerule random_tick_speed 0")
        .at(ACT, "alice", Action::StartDig(1, 64, 0))
        .console(ACT + 20, "gamerule random_tick_speed 4000");
    let scenario = watch(scenario, ACT + 10..ACT + 11, [1, 64, 0]);
    watch(scenario, ACT + 60..ACT + 61, [1, 64, 0])
        .steps(ACT + 62)
        .assert(|view| {
            let seen = view.blocks("alice");
            assert!(seen[0].contains("lit=true"), "{seen:?}");
            assert!(seen[1].contains("lit=false"), "{seen:?}");
        });
}

#[test]
fn deepslate_redstone_ore_lights_when_stepped_on() {
    let scenario = arena(&["1 63 0 minecraft:deepslate_redstone_ore"])
        .console(ENTER, "gamerule random_tick_speed 0")
        .at(ACT, "alice", Action::MoveTo(1.5, 64.0, 0.5));
    watch(scenario, ACT + 10..ACT + 11, [1, 63, 0])
        .steps(ACT + 12)
        .assert(|view| {
            let seen = view.blocks("alice");
            assert!(seen[0].contains("lit=true"), "{seen:?}");
        });
}
