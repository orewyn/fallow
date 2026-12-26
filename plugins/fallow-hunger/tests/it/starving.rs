//! The rules run in an instance: a player with no food left starves.

use orewyn::test::Scenario;

#[test]
fn a_starving_player_dies_in_an_instance() {
    Scenario::new()
        .plugin_under_test()
        .without("vanilla:hunger")
        .arena()
        .player("Ann")
        .console(1, "difficulty hard")
        // Drains the food in about 100 ticks.
        .console(2, "effect give Ann minecraft:hunger 60 255")
        // One point each 80 ticks, three ticks a step.
        .steps(600)
        .assert(|view| {
            let said = view.messages("Ann");
            assert!(said.iter().any(|m| m.contains("starve")), "{said:?}");
        });
}
