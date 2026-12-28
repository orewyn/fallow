//! The example on a real instance.

use orewyn::test::prelude::*;

#[test]
fn a_player_hears_what_a_hive_holds() {
    Scenario::new()
        .arena()
        .plugin_under_test()
        .player("alice")
        .console(
            1,
            "setblock 2 64 0 minecraft:bee_nest[facing=west,honey_level=2]",
        )
        .at(3, "alice", Action::Command("hive 2 64 0".into()))
        .steps(8)
        .assert(|view| {
            let heard = view.messages("alice");
            let told = "hive 1: honey 2, bees 0, they can come out";
            assert!(heard.contains(&told), "{heard:?}");
        });
}
