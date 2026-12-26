//! The plugin's overworld is block for block the one of orewyn's native generator, recorded in
//! `overworld.txt` from orewyn c89a42d, the last commit that had it.

use orewyn::test::prelude::*;

/// What the native generator had in [`COLUMNS`] with [`SEED`], one block on each line.
const RECORDED: &str = include_str!("overworld.txt");
const SEED: i64 = 4242;
/// The step at which the chunks around the spawn point are there.
const LOADED: u64 = 600;
/// Columns in several chunks around the spawn point; (31, 30) crosses a mineshaft.
const COLUMNS: [(i32, i32); 6] = [(0, 0), (7, 9), (-13, 4), (21, -18), (-24, -27), (31, 30)];

// ponytail: 600 steps, so that the first chunks of a debug build are there.
#[test]
fn the_overworld_of_the_plugin_is_that_of_the_native_generator() {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .worlds(["a"])
        .generated_world("a", "fallow:world-gen", SEED)
        .player("alice")
        .steps(LOADED + 2);
    for (x, z) in COLUMNS {
        for y in (-64..128).step_by(3) {
            scenario = scenario.observe_block(LOADED, "alice", x, y, z);
        }
    }
    scenario.assert(|view| {
        assert_eq!(view.blocks("alice"), RECORDED.lines().collect::<Vec<_>>());
    });
}
