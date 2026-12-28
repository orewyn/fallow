//! The plugin in an instance: a player uses an empty map and gets a filled one.

use orewyn::test::{Action, Scenario};

#[test]
fn an_empty_map_becomes_a_map_of_where_the_player_stands() {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("Ann")
        .console(1, "give Ann minecraft:map")
        .at(3, "Ann", Action::UseItem(0.0, 0.0))
        .steps(20)
        .assert(|view| {
            let log = view.log();
            let sounds = log.of_kind("sound");
            let made = sounds
                .iter()
                .any(|o| format!("{o:?}").contains("cartography_table.take_result"));
            assert!(made, "{sounds:?}");
            // The client is sent the pixels and markers of the map that it now holds.
            assert!(!log.of_kind("map-data").is_empty());
        });
}
