//! The plugin on a real instance.

use orewyn::test::prelude::*;

fn replacing() -> Scenario {
    // Orewyn holds no vanilla recipes: `fallow:crafting` turns them on.
    Scenario::new().sibling("fallow-crafting").arena()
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
    // Orewyn has no advancements of its own.
    let scenario = replacing().plugin_under_test();
    let heard = book(finding(scenario.sibling("fallow-advancements")));
    assert!(!heard.is_empty(), "nothing was unlocked");
}

#[test]
fn without_the_plugin_nothing_is_unlocked() {
    assert_eq!(book(crafting(replacing())), Vec::<String>::new());
    assert_eq!(book(finding(replacing())), Vec::<String>::new());
}

/// Alice uses a knowledge book with `recipes`, then opens a crafting table, which shows what
/// she holds. What her client heard of the recipe book, and what that screen showed.
fn reading(scenario: Scenario, recipes: &str) -> (Vec<String>, String) {
    let give = format!("give alice minecraft:knowledge_book[recipes=[{recipes}]]");
    let scenario = scenario
        .player("alice")
        .console(10, "setblock 1 63 0 minecraft:crafting_table")
        .console(11, &give)
        .at(20, "alice", Action::UseItem(0.0, 0.0))
        .at(40, "alice", Action::Use(1, 63, 0, Face::Up));
    let mut heard = Vec::new();
    let mut screen = String::new();
    scenario.steps(60).assert(|view| {
        heard = view
            .log()
            .of_kind("recipe-book")
            .iter()
            .filter(|o| o.value.starts_with("Added") && !o.value.contains("recipes: []"))
            .map(|o| o.value.clone())
            .collect();
        let seen = view.log().of_kind("inventory");
        screen = seen.last().map(|o| o.value.clone()).unwrap_or_default();
    });
    assert!(!screen.is_empty(), "the crafting table did not open");
    (heard, screen)
}

#[test]
fn a_knowledge_book_unlocks_its_recipes_and_is_used_up() {
    let book = r#""minecraft:oak_planks","minecraft:stick""#;
    let (heard, screen) = reading(replacing().plugin_under_test(), book);
    assert_eq!(heard.len(), 2, "{heard:?}");
    assert!(!screen.contains("Stack"), "{screen}");
}

#[test]
fn a_knowledge_book_with_an_unknown_recipe_unlocks_nothing() {
    let book = r#""minecraft:oak_planks","minecraft:no_such""#;
    let (heard, screen) = reading(replacing().plugin_under_test(), book);
    assert_eq!(heard, Vec::<String>::new());
    assert!(!screen.contains("Stack"), "{screen}");
}

#[test]
fn without_the_plugin_a_knowledge_book_stays() {
    let (heard, screen) = reading(replacing(), r#""minecraft:oak_planks""#);
    assert_eq!(heard, Vec::<String>::new());
    assert!(screen.contains("Stack"), "{screen}");
}
