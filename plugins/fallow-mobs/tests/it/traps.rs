//! What a player sees of a skeleton trap: the springing that `tests/vanilla/lightning` of
//! Orewyn records from vanilla, and the trap that nobody came to in time.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// A waiting trap horse at `x = 0.5, z = 0.5`, gone at the game time `due`, with `alice`
/// more than 10 blocks off until step 40.
fn trap(due: u64) -> Scenario {
    let data = format!("{{Tags:[\"fallow.trap.{due}\"]}}");
    watched()
        .operator("alice", 2)
        .console(1, "tp alice 0.5 64 13.5")
        .console(
            2,
            &format!("summon minecraft:skeleton_horse 0.5 64 0.5 {data}"),
        )
}

/// A line to `alice` for each entity that `who` selects.
fn each(who: &str, word: &str) -> String {
    format!("execute {who} run tellraw alice \"{word}\"")
}

/// How many lines say `word`.
fn count(view: &View, word: &str) -> usize {
    let said = view.messages("alice");
    said.iter().filter(|line| line.contains(word)).count()
}

#[test]
fn a_trap_springs_into_four_riders() {
    let horses = each("as @e[type=skeleton_horse]", "neigh");
    let skeletons = each("as @e[type=skeleton]", "bones");
    // The harness does not move a rider with its mount, so each is asked to get off: only one
    // that rides says that it did.
    let off = "execute as @e[type=skeleton] run ride @s dismount";
    // The tags that a skeleton and its horse keep until they are paired.
    let riders = each("as @e[tag=fallow.trap_rider]", "unpaired");
    let mounts = each("as @e[tag=fallow.trap_mount]", "unpaired");
    trap(1_000_000)
        // `/ride` is a command of the part `fallow-commands`.
        .sibling("fallow-commands")
        .console(40, "tp alice 0.5 64 8.5")
        .console(100, &horses)
        .console(100, &skeletons)
        .console(100, &riders)
        .console(100, &mounts)
        .console(105, off)
        .steps(130)
        .assert(|view| {
            let said = view.messages("alice");
            assert_eq!(count(view, "neigh"), 4, "{said:?}");
            assert_eq!(count(view, "bones"), 4, "{said:?}");
            assert_eq!(count(view, "stopped riding"), 4, "{said:?}");
            assert_eq!(count(view, "unpaired"), 0, "{said:?}");
        });
}

#[test]
fn a_trap_that_is_over_is_gone_and_springs_nothing() {
    let horses = each("as @e[type=skeleton_horse]", "neigh");
    let skeletons = each("as @e[type=skeleton]", "bones");
    trap(0)
        .console(40, "tp alice 0.5 64 8.5")
        .console(100, &horses)
        .console(100, &skeletons)
        .steps(120)
        .assert(|view| {
            let said = view.messages("alice");
            assert_eq!(count(view, "neigh") + count(view, "bones"), 0, "{said:?}");
        });
}

#[test]
fn a_strike_of_a_storm_comes_down_once_with_the_cause_of_the_weather() {
    watched()
        .operator("alice", 2)
        // `/weather` is a command of the part `fallow-commands`.
        .sibling("fallow-commands")
        // Another plugin that hears the strikes.
        .sibling("fallow-example-storm-log")
        // No monster comes to end the watch, and the mob has the instance ask for the types
        // of the part, which is when the part takes the world as its own.
        .console(1, "difficulty peaceful")
        .console(1, "summon minecraft:cow 3.5 64 3.5")
        .console(2, "weather thunder 1000000")
        .steps(600)
        .assert(|view| {
            let said = view.messages("alice");
            assert!(count(view, "a bolt of weather") > 0, "{said:?}");
            assert_eq!(count(view, "a bolt of command"), 0, "{said:?}");
        });
}
