//! The plugin on a real instance. The harness cannot turn off Orewyn's own
//! counting, so each scenario runs twice, without and with the plugin: with it,
//! every counter that the plugin counts has to be twice what Orewyn alone
//! counts. That the two count the same is what the test holds.
//!
//! `/stat` of `examples/statistics` reads the counters. Each scenario builds its
//! blocks at step 11 or later: chunks load beside the ticks, and a `setblock`
//! into one that is not there yet does nothing.

use std::collections::BTreeMap;

use fallow_statistics::Surface;
use orewyn::test::prelude::*;

const READER: &str = "fallow-example-statistics";

/// What `/stat` of each of `asked` answers at the end, with or without the plugin.
fn counted(
    scenario: Scenario,
    plugin: bool,
    last: u64,
    asked: &[(&str, &str)],
) -> BTreeMap<String, u32> {
    let mut scenario = scenario.sibling(READER);
    if plugin {
        scenario = scenario.plugin_under_test();
    }
    for (step, (kind, name)) in (last..).zip(asked) {
        let command = format!("stat {kind} {name}");
        scenario = scenario.at(step, "alice", Action::Command(command));
    }
    let mut answers = BTreeMap::new();
    let steps = last + asked.len() as u64 + 4;
    scenario.steps(steps).assert(|view| {
        answers = view
            .messages("alice")
            .into_iter()
            .filter_map(|message| {
                let (key, value) = message.rsplit_once(' ')?;
                Some((key.to_owned(), value.parse().ok()?))
            })
            .collect();
    });
    answers
}

/// Both runs, and the check that the plugin counts what Orewyn counts.
#[track_caller]
fn counts_as_orewyn(scenario: fn() -> Scenario, last: u64, expected: &[(&str, &str, u32)]) {
    let asked: Vec<_> = expected.iter().map(|&(k, n, _)| (k, n)).collect();
    let alone = counted(scenario(), false, last, &asked);
    let both = counted(scenario(), true, last, &asked);
    for &(kind, name, value) in expected {
        let key = format!("{kind} {name}");
        assert_eq!(
            alone.get(&key),
            Some(&value),
            "Orewyn alone, {key}: {alone:?}"
        );
        assert_eq!(
            both.get(&key),
            Some(&(2 * value)),
            "with the plugin, {key}: {both:?}"
        );
    }
}

fn walk_mine_place_and_open() -> Scenario {
    Scenario::new()
        .arena()
        .player("alice")
        .console(11, "give alice minecraft:iron_pickaxe")
        .console(11, "setblock 2 64 0 minecraft:stone")
        .console(11, "setblock -2 64 0 minecraft:chest")
        .at(13, "alice", Action::MoveTo(0.5, 64.0, 3.5))
        .at(14, "alice", Action::MoveTo(4.5, 64.0, 3.5))
        .at(15, "alice", Action::MoveTo(0.5, 64.0, 0.5))
        .at(16, "alice", Action::StartDig(2, 64, 0))
        .at(22, "alice", Action::FinishDig(2, 64, 0))
        .console(24, "clear alice")
        .console(25, "give alice minecraft:dirt")
        .at(27, "alice", Action::Use(1, 63, 2, Face::Up))
        .console(29, "clear alice")
        .at(31, "alice", Action::Use(-2, 64, 0, Face::Up))
}

#[test]
fn moves_and_blocks_count_as_orewyn_counts_them() {
    counts_as_orewyn(
        walk_mine_place_and_open,
        34,
        &[
            ("custom", "walk_one_cm", 1200),
            ("mined", "stone", 1),
            ("used", "iron_pickaxe", 1),
            ("used", "dirt", 1),
            ("custom", "open_chest", 1),
        ],
    );
}

fn swim_climb_pour_and_sleep() -> Scenario {
    Scenario::new()
        .arena()
        .player("alice")
        .console(11, "fill 3 64 -1 6 66 1 minecraft:water")
        .console(11, "fill 0 64 5 0 65 5 minecraft:stone")
        .console(11, "setblock 0 64 4 minecraft:ladder[facing=north]")
        .console(11, "setblock 0 65 4 minecraft:ladder[facing=north]")
        .console(11, "setblock -2 64 0 minecraft:cauldron")
        .console(11, "give alice minecraft:water_bucket")
        // Into the water, and on inside it.
        .at(13, "alice", Action::MoveTo(3.5, 64.0, 0.5))
        .at(14, "alice", Action::MoveTo(5.5, 64.0, 0.5))
        // Out again, and up the ladder.
        .at(15, "alice", Action::MoveTo(0.5, 64.0, 4.5))
        .at(16, "alice", Action::MoveTo(0.5, 65.0, 4.5))
        .at(17, "alice", Action::MoveTo(0.5, 64.0, 0.5))
        .at(19, "alice", Action::Use(-2, 64, 0, Face::Up))
}

#[test]
fn water_ladders_and_buckets_count_as_orewyn_counts_them() {
    counts_as_orewyn(
        swim_climb_pour_and_sleep,
        22,
        &[
            ("custom", "walk_under_water_one_cm", 500),
            ("custom", "climb_one_cm", 100),
            ("custom", "fill_cauldron", 1),
            ("used", "water_bucket", 1),
        ],
    );
}

fn die() -> Scenario {
    Scenario::new()
        .arena()
        .player("alice")
        .console(11, "setblock 3 64 3 minecraft:lava")
        .at(13, "alice", Action::MoveTo(3.5, 64.0, 3.5))
}

#[test]
fn a_death_counts_as_orewyn_counts_it() {
    counts_as_orewyn(die, 50, &[("custom", "deaths", 1)]);
}

#[test]
fn time_counts_as_orewyn_counts_it() {
    let still = || Scenario::new().arena().player("alice");
    let asked = [("custom", "play_time"), ("custom", "total_world_time")];
    let alone = counted(still(), false, 20, &asked);
    let both = counted(still(), true, 20, &asked);
    for (kind, name) in asked {
        let key = format!("{kind} {name}");
        let (Some(&one), Some(&two)) = (alone.get(&key), both.get(&key)) else {
            panic!("{key}: {alone:?} {both:?}");
        };
        // Two runs differ by a few ticks, and the plugin counts from the first tick
        // after the join.
        assert!(one > 40, "{key}: {one}");
        assert!(
            (2 * one - 4..=2 * one + 4).contains(&two),
            "{key}: {one}, {two}"
        );
    }
}

fn pick_up_and_sleep() -> Scenario {
    Scenario::new()
        .arena()
        .player("alice")
        .console(11, "give alice minecraft:iron_pickaxe")
        .console(11, "setblock 2 64 0 minecraft:stone")
        .console(
            11,
            "setblock 0 64 4 minecraft:red_bed[part=foot,facing=south]",
        )
        .console(
            11,
            "setblock 0 64 5 minecraft:red_bed[part=head,facing=south]",
        )
        // No monster to keep a player awake.
        .console(11, "difficulty peaceful")
        .console(11, "time set midnight")
        .at(13, "alice", Action::StartDig(2, 64, 0))
        .at(19, "alice", Action::FinishDig(2, 64, 0))
        // Onto what the stone dropped.
        .at(24, "alice", Action::MoveTo(2.5, 64.0, 0.5))
        .at(30, "alice", Action::MoveTo(0.5, 64.0, 2.5))
        .at(32, "alice", Action::Use(0, 64, 4, Face::Up))
}

#[test]
fn a_pickup_and_a_night_count_as_orewyn_counts_them() {
    counts_as_orewyn(
        pick_up_and_sleep,
        36,
        &[
            ("picked_up", "cobblestone", 1),
            ("custom", "sleep_in_bed", 1),
        ],
    );
}

#[test]
fn a_block_that_a_pack_adds_to_climbable_is_climbed() {
    assert_eq!(
        Surface::of("minecraft:iron_chain", true),
        Surface::Climbable
    );
    assert_eq!(Surface::of("minecraft:ladder", false), Surface::Other);
}
