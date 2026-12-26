//! The plugin's overworld is block for block the one of `vanilla:overworld`.
//!
//! The plugin has no structures yet (orewyn#1529), so the columns are ones where the native
//! generator puts none at these heights.

use orewyn::test::prelude::*;

/// The step at which the chunks around the spawn point are there.
const LOADED: u64 = 600;
/// Columns in several chunks around the spawn point.
const COLUMNS: [(i32, i32); 6] = [(0, 0), (7, 9), (-13, 4), (21, -18), (-24, -27), (15, 14)];

/// What a player reads in [`COLUMNS`], from bedrock to above the sea.
fn seen(generator: &str) -> Vec<String> {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .worlds(["a"])
        .generated_world("a", generator, 4242)
        .player("alice")
        .steps(LOADED + 2);
    for (x, z) in COLUMNS {
        for y in (-64..128).step_by(3) {
            scenario = scenario.observe_block(LOADED, "alice", x, y, z);
        }
    }
    let mut read = Vec::new();
    scenario.assert(|view| {
        read = view
            .blocks("alice")
            .into_iter()
            .map(str::to_owned)
            .collect();
    });
    read
}

// ponytail: 600 steps, so that the first chunks of a debug build are there.
#[test]
fn the_overworld_of_the_plugin_is_that_of_the_native_generator() {
    let native = seen("vanilla:overworld");
    let plugin = seen("fallow:world-gen");
    assert!(
        !native.iter().any(|b| b.ends_with("unloaded")),
        "{native:?}"
    );
    assert!(
        native.iter().any(|b| b.ends_with("stone")),
        "{:?}",
        &native[..40]
    );
    assert_eq!(native, plugin);
}
