//! The example on a real instance.

use orewyn::test::prelude::*;

#[test]
fn the_day_passes_without_orewyns() {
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
            let said = view.messages("alice");
            let times: Vec<u64> = said
                .iter()
                .filter_map(|m| {
                    m.split(|c: char| !c.is_ascii_digit())
                        .rfind(|n| !n.is_empty())
                })
                .filter_map(|n| n.parse().ok())
                .collect();
            // 20 steps are 60 ticks.
            assert!((50..=70).contains(&(times[1] - times[0])), "{said:?}");
        });
}
