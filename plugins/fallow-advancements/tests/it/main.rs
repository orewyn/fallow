//! The plugin on a real instance, in place of Orewyn's advancements.

use orewyn::test::prelude::*;

/// What the client of alice was told is done, after she was given `items`.
fn done(scenario: Scenario, items: &[&str]) -> Vec<String> {
    let mut scenario = scenario.arena().player("alice");
    for (step, item) in (10..).zip(items) {
        scenario = scenario.console(step, &format!("give alice {item}"));
    }
    let mut done = Vec::new();
    scenario.steps(30).assert(|view| {
        done = view
            .log()
            .of_kind("advancements")
            .iter()
            .map(|o| o.value.clone())
            .collect();
    });
    done
}

fn earned(done: &[String], name: &str) -> bool {
    done.iter().any(|a| a.contains(name))
}

fn replacing() -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .without("vanilla:advancements")
}

#[test]
fn vanillas_advancements_are_earned_from_the_plugin() {
    let done = done(
        replacing(),
        &["minecraft:crafting_table", "minecraft:cobblestone"],
    );
    assert!(earned(&done, "minecraft:story/root"), "{done:?}");
    assert!(earned(&done, "minecraft:story/mine_stone"), "{done:?}");
}

#[test]
fn without_the_plugin_and_orewyns_nothing_is_earned() {
    let done = done(
        Scenario::new().without("vanilla:advancements"),
        &["minecraft:crafting_table"],
    );
    assert!(!earned(&done, "minecraft:story/root"), "{done:?}");
}
