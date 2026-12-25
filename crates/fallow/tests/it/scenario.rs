//! Scenario tests: a real core runs the built package.

use orewyn::test::prelude::*;

#[test]
fn the_motd_counts_server_list_requests() {
    Scenario::new()
        .plugin_under_test()
        .player("alice")
        .steps(6)
        .status_at(2)
        .status_at(4)
        .assert(|view| {
            let motds = view.statuses();
            assert_eq!(motds.len(), 2);
            assert!(motds[0].value.contains("Ping 1"), "{:?}", motds[0]);
            assert!(motds[1].value.contains("Ping 2"), "{:?}", motds[1]);
        });
}
