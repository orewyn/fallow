//! The example in an instance.

use orewyn::test::{Action, Scenario};

#[test]
fn a_shopkeeper_of_the_plugin_opens_its_shop() {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("Ann")
        .watch_entities("Ann")
        .at(2, "Ann", Action::Command("shop 2 64 0".into()))
        .at(20, "Ann", Action::UseEntity("villager".into()))
        .steps(40)
        .assert(|view| {
            let opened = view.log().of_kind("screen");
            assert!(!opened.is_empty(), "{:?}", view.log());
        });
}
