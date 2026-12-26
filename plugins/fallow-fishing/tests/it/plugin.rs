//! The plugin in an instance: a fish bites the rod of a player who casts into water.

use orewyn::test::{Action, Scenario};

#[test]
fn a_fish_bites_a_cast_rod() {
    Scenario::new()
        .plugin_under_test()
        .without("vanilla:fishing")
        .arena()
        .player("Ann")
        // A pool in the floor, to the south of the player.
        .console(1, "fill -4 61 2 4 63 12 minecraft:water")
        .console(2, "give Ann minecraft:fishing_rod")
        .at(4, "Ann", Action::UseItem(0.0, 30.0))
        // At most 600 ticks of waiting and 80 of swimming up, three ticks a step.
        .steps(240)
        .assert(|view| {
            let sounds = view.log().of_kind("sound");
            let bite = sounds
                .iter()
                .any(|o| format!("{o:?}").contains("fishing_bobber.splash"));
            assert!(bite, "{sounds:?}");
        });
}
