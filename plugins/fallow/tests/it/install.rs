//! What an admin sees when the packages are installed.

use orewyn::test::prelude::*;

#[test]
fn fallow_starts_with_every_part() {
    Scenario::new().plugin_under_test().steps(2).assert(|_| {});
}

#[test]
fn fallow_beside_one_part_stops_the_start_and_names_both() {
    let message = Scenario::new()
        .plugin_under_test()
        .sibling("fallow-copper-plugin")
        .steps(2)
        .execute()
        .err()
        .unwrap_or_default();
    assert!(message.contains("did not start"), "{message}");
    assert!(
        message.contains("fallow:copper is supplied twice"),
        "{message}"
    );
    assert!(message.contains("fallow-copper-plugin.wasm"), "{message}");
    assert!(message.contains("-fallow.wasm"), "{message}");
}
