//! The example on a real instance.

use orewyn::test::prelude::*;

#[test]
fn only_the_story_is_there() {
    Scenario::new()
        .arena()
        .plugin_under_test()
        .without("vanilla:advancements")
        .player("alice")
        .console(10, "give alice minecraft:crafting_table")
        .console(11, "give alice minecraft:wheat")
        .steps(30)
        .assert(|view| {
            let done: Vec<_> = view
                .log()
                .of_kind("advancements")
                .iter()
                .map(|o| o.value.as_str())
                .collect();
            assert!(
                done.iter().any(|a| a.contains("minecraft:story/root")),
                "{done:?}"
            );
            assert!(!done.iter().any(|a| a.contains("husbandry")), "{done:?}");
        });
}
