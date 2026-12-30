//! Eating in an instance gives what vanilla gives: the plugin claims the food, so only it can.

use orewyn::test::{Action, Scenario};

#[test]
fn a_golden_apple_gives_its_effects_and_milk_takes_them() {
    Scenario::new()
        .plugin_under_test()
        .without("vanilla:hunger")
        .arena()
        .player("Ann")
        .operator("Ann", 2)
        .console(1, "give Ann golden_apple")
        .at(10, "Ann", Action::UseItem(0.0, 0.0))
        // The meal takes 32 ticks, three ticks a step.
        .at(
            40,
            "Ann",
            Action::Command("effect clear Ann absorption".into()),
        )
        // An effect that lasts, so that only the milk can take it.
        .console(44, "effect give Ann speed 600")
        .console(45, "give Ann milk_bucket")
        .at(55, "Ann", Action::UseItem(0.0, 0.0))
        .at(85, "Ann", Action::Command("effect clear Ann speed".into()))
        .steps(100)
        .assert(|view| {
            let said = view.messages("Ann");
            assert!(
                said.iter()
                    .any(|m| m.starts_with("Removed effect absorption")),
                "{said:?}"
            );
            assert!(
                said.iter()
                    .any(|m| m.contains("doesn't have the requested effect")),
                "{said:?}"
            );
        });
}
