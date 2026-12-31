//! The example on a real instance.

use orewyn::test::prelude::*;

#[test]
fn a_player_who_joins_has_a_recipe() {
    Scenario::new()
        .arena()
        .plugin_under_test()
        // Orewyn holds no vanilla recipes: `fallow:crafting` turns them on.
        .sibling("fallow-crafting")
        .without("vanilla:recipe-book")
        .without("vanilla:advancements")
        .at(10, "alice", Action::Join)
        .steps(40)
        .assert(|view| {
            let book = view.log().of_kind("recipe-book");
            let given = |v: &str| v.starts_with("Added") && !v.contains("recipes: []");
            assert!(book.iter().any(|o| given(&o.value)), "{book:?}");
        });
}
