//! The part in an instance: a claimed stand brews only what the plugin answers.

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
