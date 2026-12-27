//! What a player sees of the day: the plugin moves it, at the pace of the world's clock.

use orewyn::test::prelude::*;

use crate::common::{rested, times};

#[test]
fn the_plugin_moves_the_day() {
    rested("run")
        .at(5, "alice", Action::Command("time query daytime".into()))
        .at(25, "alice", Action::Command("time query daytime".into()))
        .steps(30)
        .assert(|view| {
            // 20 steps are 60 ticks.
            let t = times(view);
            assert!((50..=70).contains(&(t[1] - t[0])), "{t:?}");
        });
}

#[test]
fn the_day_stands_until_the_config_asks() {
    Scenario::new()
        .arena()
        .plugin_under_test()
        .without("vanilla:daylight")
        .player("alice")
        .operator("alice", 4)
        .at(5, "alice", Action::Command("time query daytime".into()))
        .at(25, "alice", Action::Command("time query daytime".into()))
        .steps(30)
        .assert(|view| {
            let t = times(view);
            assert_eq!(t[1], t[0], "{t:?}");
        });
}
