//! The plugin on a real instance, in place of Orewyn's unlocking.

use orewyn::test::prelude::*;

fn replacing() -> Scenario {
    // Orewyn holds no vanilla recipes: `fallow:crafting` turns them on.
    Scenario::new()
        .without("vanilla:recipe-book")
        .sibling("fallow-crafting")
        .arena()
}

/// What the client of alice heard of its recipe book from step 10 on.
fn book(scenario: Scenario) -> Vec<String> {
    let mut heard = Vec::new();
    scenario.steps(60).assert(|view| {
        let log = view.log().of_kind("recipe-book");
        heard = log
            .iter()
            .filter(|o| o.value.starts_with("Added") && !o.value.contains("recipes: []"))
            .map(|o| o.value.clone())
            .collect();
    });
    heard
}

/// Alice is given a log at a crafting table and crafts planks from it. No advancement is
/// there, so only the crafting unlocks.
fn crafting(scenario: Scenario) -> Scenario {
    scenario
        .without("vanilla:advancements")
        .player("alice")
        .console(10, "setblock 1 63 0 minecraft:crafting_table")
        .console(11, "give alice minecraft:oak_log")
        .at(20, "alice", Action::Use(1, 63, 0, Face::Up))
        // The first slot of the hotbar, a cell of the grid, and the result.
        .at(25, "alice", Action::ClickMenu(37))
        .at(27, "alice", Action::ClickMenu(1))
        .at(30, "alice", Action::ClickMenu(0))
}

/// Alice is given a log, which earns the advancement that rewards planks.
fn finding(scenario: Scenario) -> Scenario {
    scenario
        .player("alice")
        .console(10, "give alice minecraft:oak_log")
}

#[test]
fn crafting_unlocks_the_recipe() {
    let heard = book(crafting(replacing().plugin_under_test()));
    assert!(!heard.is_empty(), "nothing was unlocked");
}

#[test]
fn finding_an_item_unlocks_what_its_advancement_rewards() {
    let heard = book(finding(replacing().plugin_under_test()));
    assert!(!heard.is_empty(), "nothing was unlocked");
}

#[test]
fn without_the_plugin_and_orewyns_nothing_is_unlocked() {
    assert_eq!(book(crafting(replacing())), Vec::<String>::new());
    assert_eq!(book(finding(replacing())), Vec::<String>::new());
}
