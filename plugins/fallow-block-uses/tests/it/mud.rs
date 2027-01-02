//! What players see of a water bottle on dirt, by hand and from a dispenser.

use orewyn::test::prelude::*;

const DONE: u64 = 60;
const WATER: &str = r#"potion[potion_contents={potion:"minecraft:water"}]"#;

/// A survival player who holds a water bottle, beside `block` on the floor.
fn holding(block: &str) -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("ann")
        .operator("ann", 4)
        .console(1, "gamemode survival ann")
        .console(1, "tp ann 0.5 64 0.5")
        .console(2, &format!("setblock 1 64 0 {block}"))
        .console(3, &format!("give ann {WATER}"))
        .observe_block(DONE - 1, "ann", 1, 64, 0)
        .steps(DONE)
}

/// Sees mud, and asks with a count of 0 for the glass bottle.
fn leaves_mud_and_a_glass_bottle(scenario: Scenario) {
    scenario
        .at(40, "ann", Action::Command("clear @s glass_bottle 0".into()))
        .assert(|view| {
            let seen = view.blocks("ann").join(" ");
            assert!(seen.contains(" minecraft:mud"), "{seen}");
            let said = view.messages("ann").join(" ");
            assert!(said.contains("Found 1 matching item"), "{said}");
        });
}

#[test]
fn a_water_bottle_makes_mud_of_each_dirt() {
    for block in ["dirt", "coarse_dirt", "rooted_dirt"] {
        let scenario = holding(block).at(20, "ann", Action::Use(1, 64, 0, Face::Up));
        leaves_mud_and_a_glass_bottle(scenario);
    }
}

#[test]
fn a_dispenser_makes_mud_with_a_water_bottle() {
    let item = r#"{Slot:0b,id:"minecraft:potion",count:1,components:{"minecraft:potion_contents":{potion:"minecraft:water"}}}"#;
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("ann")
        .operator("ann", 4)
        .console(1, "gamemode survival ann")
        .console(1, "setblock 3 64 0 minecraft:dirt")
        .console(
            2,
            &format!("setblock 2 64 0 minecraft:dispenser[facing=east]{{Items:[{item}]}}"),
        )
        .console(4, "setblock 1 64 0 minecraft:redstone_block")
        .observe_block(20, "ann", 3, 64, 0)
        // What the dispenser holds drops as it breaks, and `ann` picks it up.
        .console(25, "setblock 2 64 0 minecraft:air destroy")
        .console(28, "tp ann 2.5 64 0.5")
        .at(60, "ann", Action::Command("clear @s glass_bottle 0".into()))
        .steps(70)
        .assert(|view| {
            let seen = view.blocks("ann").join(" ");
            assert!(seen.contains(" minecraft:mud"), "{seen}");
            let said = view.messages("ann").join(" ");
            assert!(said.contains("Found 1 matching item"), "{said}");
        });
}
