//! An arena where `fallow:daylight` has taken the place of Orewyn's day and sleep.

use orewyn::test::prelude::*;

/// The scenario, with `switch` on in the config of the plugin and alice an operator.
pub(crate) fn rested(switch: &str) -> Scenario {
    Scenario::new()
        .arena()
        .plugin_under_test()
        .without("vanilla:daylight")
        .without("vanilla:sleep")
        .setting("fallow:daylight", switch, "true")
        .player("alice")
        .operator("alice", 4)
}

/// The lines that alice heard, in the chat and above the hotbar.
pub(crate) fn said(view: &View) -> Vec<String> {
    let bar = view.log().of_kind("action-bar");
    let bar = bar.into_iter().filter(|o| o.subject == "alice");
    let chat = view.messages("alice").into_iter().map(str::to_owned);
    chat.chain(bar.map(|o| o.value.clone())).collect()
}

/// The times of day that `time query daytime` answered, in order.
pub(crate) fn times(view: &View) -> Vec<u64> {
    said(view)
        .iter()
        .filter_map(|m| m.strip_prefix("The time is ")?.parse().ok())
        .collect()
}
