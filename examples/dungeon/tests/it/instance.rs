//! The example on a real instance.

use orewyn::test::prelude::*;

#[test]
fn a_spawner_of_the_example_spawns() {
    Scenario::new()
        .arena()
        .plugin_under_test()
        .player("alice")
        .watch_entities("alice")
        .console(1, "gamerule spawn_mobs false")
        .console(
            2,
            "setblock 4 64 0 spawner{SpawnData:{entity:{id:\"minecraft:silverfish\"}},Delay:10}",
        )
        .at(20, "alice", Action::Command("dungeon".into()))
        .steps(25)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(seen.iter().any(|s| s.kind == "silverfish"), "{seen:?}");
            let heard = view.messages("alice");
            assert!(heard.contains(&"the spawners run"), "{heard:?}");
        });
}
