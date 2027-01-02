//! A suspicious stew gives the effects that it holds, as vanilla gives them.

use orewyn::test::{Action, Scenario};

/// `give` of one stew with these `suspicious_stew_effects`.
fn give(effects: &str) -> String {
    format!("give Ann suspicious_stew[suspicious_stew_effects=[{effects}]]")
}

fn clear(effect: &str) -> Action {
    Action::Command(format!("effect clear Ann {effect}"))
}

#[test]
fn a_stew_gives_each_effect_for_its_duration() {
    let stew = give(
        r#"{id:"minecraft:speed"},{id:"minecraft:jump_boost"},{id:"minecraft:night_vision",duration:2000}"#,
    );
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("Ann")
        .operator("Ann", 2)
        .console(1, &stew)
        // The meal takes 32 ticks, three ticks a step, so it ends near step 21.
        .at(10, "Ann", Action::UseItem(0.0, 0.0))
        .at(60, "Ann", clear("speed"))
        // 160 ticks are 53 steps, so one without a duration has ended.
        .at(90, "Ann", clear("jump_boost"))
        .at(91, "Ann", clear("night_vision"))
        .steps(100)
        .assert(|view| {
            let said = view.messages("Ann");
            let removed = |name: &str| said.contains(&name);
            assert!(removed("Removed effect speed from Ann"), "{said:?}");
            assert!(removed("Removed effect night_vision from Ann"), "{said:?}");
            assert!(!removed("Removed effect jump_boost from Ann"), "{said:?}");
        });
}

#[test]
fn a_stew_of_harming_acts_at_once() {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("Ann")
        .operator("Ann", 2)
        // Healing by food would hide the damage.
        .console(1, "gamerule natural_health_regeneration false")
        .console(1, &give(r#"{id:"minecraft:instant_damage"}"#))
        .at(10, "Ann", Action::UseItem(0.0, 0.0))
        .steps(60)
        .assert(|view| {
            let said = view.messages("Ann");
            assert!(
                said.iter().any(|m| m.contains("death.attack.magic")),
                "{said:?}"
            );
        });
}

#[test]
fn a_stew_of_saturation_feeds() {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("Ann")
        .operator("Ann", 2)
        // Costs about 19 points of saturation and food, which leaves food near 6.
        .console(1, "effect give Ann hunger 3 255")
        .console(25, &give(r#"{id:"minecraft:saturation",duration:200}"#))
        .at(28, "Ann", Action::UseItem(0.0, 0.0))
        // Only a hungry player eats bread: the stew alone feeds 6, which is not enough.
        // The bread goes where the bowl was.
        .console(44, "clear Ann bowl")
        .console(45, "give Ann bread")
        .at(48, "Ann", Action::UseItem(0.0, 0.0))
        .console(65, "clear Ann bread 0")
        .steps(70)
        .assert(|view| {
            let said = view.messages("Ann");
            assert!(
                said.iter().any(|m| m.contains("Found 1 matching")),
                "{said:?}"
            );
        });
}
