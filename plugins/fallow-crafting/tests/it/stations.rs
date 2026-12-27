//! The campfire and the recipes of other plugins in an instance.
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
