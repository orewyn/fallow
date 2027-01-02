//! Phantoms over a player who has not slept.

use orewyn::test::prelude::*;

/// A hard night over `alice`, who is creative so that nothing ends the run.
fn night() -> Scenario {
    Scenario::new()
        .plugin_under_test()
        // It counts the time since a player last slept.
        .sibling("fallow-statistics")
        .arena()
        .mobs("fallow:mobs")
        .player("alice")
        .watch_entities("alice")
        .console(1, "gamemode creative alice")
        .console(1, "difficulty hard")
        .console(1, "gamerule advance_time false")
        .console(1, "time set midnight")
        // A floor that glows, so that no monster spawns: a run with a crowd takes minutes.
        .console(1, "fill -32 63 -32 31 63 31 minecraft:glowstone")
}

/// The same night, where phantoms come after one tick without sleep, so that a run
/// is short. `orewyn`'s own spawner still waits three days.
fn tired() -> Scenario {
    // Each player is a draw of their own, and there is one visit: four make one sure enough.
    let crowd = ["bob", "carol", "dave"]
        .into_iter()
        .fold(night(), Scenario::player);
    crowd.setting("fallow:mobs", "phantoms_after", "1")
}

/// Whether a phantom came with the first visit, which comes as the world starts.
fn came(scenario: Scenario, then: impl FnOnce(bool)) {
    scenario.steps(200).assert(|view| {
        let seen = view.entities("alice");
        then(seen.iter().any(|s| s.kind == "phantom"));
    });
}

#[test]
fn phantoms_come_to_a_player_who_has_not_slept() {
    came(tired(), |came| assert!(came, "no phantom came"));
}

#[test]
fn no_phantom_comes_to_a_player_who_slept_lately() {
    // The player has been up for a few minutes of the three days.
    came(night(), |came| assert!(!came, "a phantom came"));
}

#[test]
fn the_game_rule_holds_the_phantoms_back() {
    let scenario = tired().console(1, "gamerule spawn_phantoms false");
    came(scenario, |came| assert!(!came, "a phantom came"));
}
