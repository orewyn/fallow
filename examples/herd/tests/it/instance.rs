//! What a player sees of the pigs of the example.

use orewyn::test::prelude::*;

#[test]
fn a_pig_follows_gold() {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .mobs("example:herd")
        .player("alice")
        .watch_entities("alice")
        .console(1, "give alice minecraft:gold_ingot")
        .console(2, "summon minecraft:pig 8.5 64 0.5")
        .steps(100)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(
                view.reached("alice", "pig", [0.5, 64.0, 0.5], 3.0)
                    .is_some(),
                "{seen:?}"
            );
        });
}
