//! The part in an instance: a claimed stand brews only what the plugin answers.

mod data;
mod enchanting;
mod grid;
mod grind;
mod hunt;
mod loom;
mod manifest;
mod packs;
mod recorded;
mod rules;
mod stations;

use orewyn::test::{Action, Face, Scenario};

#[test]
fn a_stand_brews_water_and_wart_into_an_awkward_potion() {
    let water = r#"{Slot:0b,id:"minecraft:potion",count:1,components:{"minecraft:potion_contents":{potion:"minecraft:water"}}}"#;
    let wart = r#"{Slot:3b,id:"minecraft:nether_wart",count:1}"#;
    let fuel = r#"{Slot:4b,id:"minecraft:blaze_powder",count:1}"#;
    let stand = format!("setblock 2 64 2 minecraft:brewing_stand{{Items:[{water},{wart},{fuel}]}}");
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("Ann")
        .console(1, &stand)
        // 400 ticks of brewing, three ticks a step.
        .at(160, "Ann", Action::Use(2, 64, 2, Face::Up))
        .steps(170)
        .assert(|view| {
            let seen = format!("{:?}", view.log().of_kind("inventory"));
            // The stand's menu: the bottle is there and the wart of slot 3 is used up.
            assert!(seen.contains("[(0, Stack"), "{seen}");
            assert!(!seen.contains("(3, Stack"), "{seen}");
        });
}

#[test]
fn a_furnace_smelts_from_a_tag_and_takes_the_input() {
    // A log is named by the tag `#minecraft:logs_that_burn`.
    let log = r#"{Slot:0b,id:"minecraft:oak_log",count:1}"#;
    let coal = r#"{Slot:1b,id:"minecraft:coal",count:1}"#;
    let furnace = format!("setblock 2 64 2 minecraft:furnace{{Items:[{log},{coal}]}}");
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("Ann")
        .console(1, &furnace)
        // 200 ticks of cooking, three ticks a step.
        .at(90, "Ann", Action::Use(2, 64, 2, Face::Up))
        .steps(100)
        .assert(|view| {
            let seen = format!("{:?}", view.log().of_kind("inventory"));
            // The furnace's menu: only the output of slot 2 is left, the coal being burnt.
            assert!(seen.contains("[(2, Stack"), "{seen}");
        });
}
