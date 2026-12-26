//! The example on a real instance.

use orewyn::test::prelude::*;

#[test]
fn a_player_hears_how_a_pool_and_a_dry_place_would_fish() {
    Scenario::new()
        .arena()
        .plugin_under_test()
        .player("alice")
        .console(1, "fill 8 64 8 12 65 12 minecraft:water")
        .at(3, "alice", Action::Command("spot 10 65 10".into()))
        .at(4, "alice", Action::Command("spot 0 70 0".into()))
        .steps(8)
        .assert(|view| {
            let heard = view.messages("alice");
            assert!(
                heard
                    .iter()
                    .any(|m| m.starts_with("open water, a bite after ")),
                "{heard:?}"
            );
            assert!(heard.contains(&"no open water, no bite"), "{heard:?}");
        });
}
