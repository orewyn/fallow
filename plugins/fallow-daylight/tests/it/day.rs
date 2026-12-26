//! What a player sees: the plugin moves the day. A test instance cannot turn `vanilla:daylight`
//! off, so here both run and the day passes twice as fast.

use orewyn::test::prelude::*;

const FIRST: u64 = 10;
const LAST: u64 = 40;

#[test]
fn the_plugin_moves_the_day() {
    Scenario::new()
        .plugin_under_test()
        .setting("fallow:daylight", "run", "true")
        .arena()
        .player("alice")
        .operator("alice", 4)
        .at(FIRST, "alice", Action::Command("time query daytime".into()))
        .at(LAST, "alice", Action::Command("time query daytime".into()))
        .steps(LAST + 4)
        .assert(|view| {
            let said: Vec<String> = view
                .messages("alice")
                .iter()
                .map(|m| format!("{m:?}"))
                .collect();
            let times: Vec<u64> = said.iter().filter_map(|m| number(m)).collect();
            // 30 steps are 90 ticks, which the two clocks make 180.
            assert!(times[1] - times[0] > 140, "{said:?}");
        });
}

/// The last number of a message.
fn number(message: &str) -> Option<u64> {
    message
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|n| n.parse().ok())
        .next_back()
}
