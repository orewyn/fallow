//! What burns melts the powder snow that puts it out.

use orewyn::test::prelude::*;

const SNOW: &str = "3,64,0 minecraft:powder_snow";
const MELTED: &str = "3,64,0 minecraft:air";
/// When the snow takes the place of the fire: a player catches fire in well under this.
const PLAYER: u64 = 40;
/// A mob catches fire at once, and dies of it before a player would catch fire.
const MOB: u64 = 20;
const SEEN: u64 = PLAYER + 40;

/// Fire at `3 64 0`, which powder snow replaces at `placed`, after `commands` put something in it
/// to burn.
fn doused(scenario: Scenario, placed: u64, commands: &[&str]) -> Scenario {
    let mut scenario = scenario
        .console(1, "setblock 3 63 0 minecraft:netherrack")
        .console(2, "setblock 3 64 0 minecraft:fire");
    for command in commands {
        scenario = scenario.console(3, command);
    }
    scenario.console(placed, "setblock 3 64 0 minecraft:powder_snow")
}

fn arena() -> Scenario {
    Scenario::new().plugin_under_test().arena().player("alice")
}

fn then(scenario: Scenario, expected: &'static str) {
    scenario
        .observe_block(SEEN, "alice", 3, 64, 0)
        .steps(SEEN + 2)
        .assert(move |view| {
            let seen = view.blocks("alice");
            let last = seen.last().map(ToString::to_string).unwrap_or_default();
            assert!(last.contains(expected), "{seen:?}");
        });
}

const ALICE_BURNS: [&str; 2] = ["gamemode survival alice", "tp alice 3.5 64 0.5"];
const PIG_BURNS: &str = "summon minecraft:pig 3.5 64 0.5 {NoAI:1b}";

#[test]
fn a_burning_player_melts_it() {
    then(doused(arena(), PLAYER, &ALICE_BURNS), MELTED);
}

#[test]
fn it_stays_under_a_player_whom_spawn_protection_stops() {
    // Spawn protection holds only while someone is an operator.
    let scenario = arena().operator("bob", 4);
    then(doused(scenario, PLAYER, &ALICE_BURNS), SNOW);
}

/// An arena whose mobs can be hurt, and so can burn: the core has no health for them.
fn with_mobs() -> Scenario {
    arena().sibling("fallow-mobs").mobs("fallow:mobs")
}

#[test]
fn a_burning_mob_melts_it() {
    then(doused(with_mobs(), MOB, &[PIG_BURNS]), MELTED);
}

#[test]
fn it_stays_under_a_mob_while_mobs_may_not_grief() {
    let off = "gamerule mob_griefing false";
    then(doused(with_mobs(), MOB, &[off, PIG_BURNS]), SNOW);
}
