//! The campfire, the recipes of other plugins, the beacon and the conduit in an instance.
//!
//! The harness's `ClickMenu` reaches plugin menus only, so no test here takes from a
//! smithing table or an anvil: `rules` covers what their handlers answer.

#![allow(clippy::unwrap_used, reason = "a test fails loudly")]

use orewyn::test::{Action, Face, Scenario, View};

use crate::data::read;

/// The number of an item, which the inventory observations show.
fn id(item: &str) -> i64 {
    let registries: serde_json::Value =
        serde_json::from_slice(&read("reports/registries.json")).unwrap();
    let entry = &registries["minecraft:item"]["entries"][format!("minecraft:{item}")];
    entry["protocol_id"].as_i64().unwrap()
}

/// Whether Ann saw a screen with one of `item`.
fn saw(view: &View, item: &str) -> bool {
    let stack = format!("Stack {{ item: {}, count: 1, damage: 0 }}", id(item));
    view.log()
        .of_kind("inventory")
        .iter()
        .any(|seen| seen.value.contains(&stack))
}

/// With `vanilla:crafting` off, orewyn's own campfire cooks nothing.
#[test]
fn a_campfire_cooks_what_the_plugin_says() {
    Scenario::new()
        .plugin_under_test()
        .without("vanilla:crafting")
        .arena()
        .player("Ann")
        .console(1, "setblock 2 64 2 minecraft:campfire")
        .console(2, "give Ann minecraft:beef")
        .at(4, "Ann", Action::MoveTo(2.5, 64.0, 1.4))
        .at(8, "Ann", Action::Use(2, 64, 2, Face::Up))
        // 600 ticks of cooking, three ticks a step; the food drops off the fire.
        .steps(240)
        .assert(|view| {
            let dropped = view.log().of_kind("item-entity");
            let cooked = format!("1 of item {}", id("cooked_beef"));
            assert!(dropped.iter().any(|o| o.value == cooked), "{dropped:?}");
        });
}

#[test]
fn a_furnace_cooks_the_recipe_of_another_plugin_before_vanilla_s() {
    let stone = r#"{Slot:0b,id:"minecraft:cobblestone",count:1}"#;
    let coal = r#"{Slot:1b,id:"minecraft:coal",count:1}"#;
    let furnace = format!("setblock 2 64 2 minecraft:furnace{{Items:[{stone},{coal}]}}");
    Scenario::new()
        .plugin_under_test()
        .sibling("fallow-example-crafting")
        .arena()
        .player("Ann")
        .console(3, &furnace)
        // 40 ticks of cooking, three ticks a step.
        .at(30, "Ann", Action::Use(2, 64, 2, Face::Up))
        .steps(40)
        .assert(|view| {
            let seen = view.log().of_kind("inventory");
            assert!(saw(view, "diamond"), "{seen:?}");
        });
}

/// Ann, an operator, takes `effect` from herself at `step` and is told whether she had it.
fn has_effect(scenario: Scenario, step: u64, effect: &str) {
    let clear = format!("effect clear Ann {effect}");
    scenario
        .operator("Ann", 2)
        .at(step, "Ann", Action::Command(clear))
        .steps(step + 5)
        .assert(|view| {
            let messages = view.messages("Ann");
            assert!(
                messages.iter().any(|m| m.starts_with("Removed effect")),
                "{messages:?}"
            );
        });
}

// Up to orewyn b8045d70 a claim of a beacon or a conduit is dropped, so orewyn's own blocks
// answer these two. When orewyn keeps the claims, the plugin's handlers do, and the beacon
// test can turn `vanilla:crafting` off.

#[test]
fn a_beacon_gives_its_power() {
    let beacon = r#"setblock 2 64 2 minecraft:beacon{primary_effect:"minecraft:speed"}"#;
    let scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("Ann")
        .console(1, "fill 1 63 1 3 63 3 minecraft:iron_block")
        .console(2, beacon);
    // It looks every 80 ticks.
    has_effect(scenario, 70, "speed");
}

#[test]
fn a_conduit_gives_conduit_power_in_its_water() {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("Ann")
        .console(1, "fill 1 64 1 3 66 3 minecraft:water");
    // The ring of 16 blocks around the middle.
    for side in [
        "0 65 0 4 65 0",
        "0 65 4 4 65 4",
        "0 65 1 0 65 3",
        "4 65 1 4 65 3",
    ] {
        scenario = scenario.console(2, &format!("fill {side} minecraft:prismarine"));
    }
    let scenario = scenario.console(3, "setblock 2 65 2 minecraft:conduit").at(
        5,
        "Ann",
        Action::MoveTo(1.5, 64.0, 1.5),
    );
    // It looks every 40 ticks.
    has_effect(scenario, 30, "conduit_power");
}
