//! For the seed of a world, the plugin puts the way back where the vanilla server puts it.
//! The position was read from vanilla: a gateway set at `96 75 0` of the End of seed 4242, an
//! armour stand summoned into it, and `data get block` for its `exit_portal`.

use orewyn::test::prelude::*;

const SEED: i64 = 4242;
/// Where vanilla puts the gateway back.
const BACK: [i32; 3] = [1113, 80, 11];
/// The step by which the chunks of the search are generated.
const FOUND: u64 = 700;

#[test]
fn the_exit_on_the_outer_islands_is_vanillas() {
    let [x, y, z] = BACK;
    Scenario::new()
        .plugin_under_test()
        .sibling("fallow-world-gen")
        .generated_world("orewyn:world", "fallow:world-gen", SEED)
        .dimension("orewyn:world", "minecraft:the_end")
        .player("alice")
        .console(1, "tp alice 96.5 90 0.5")
        .console(100, "setblock 96 75 0 minecraft:end_gateway")
        .console(105, "tp alice 96.5 75 0.5")
        .observe_block(FOUND, "alice", x, y, z)
        .steps(FOUND + 2)
        .assert(|view| {
            let blocks = view.blocks("alice");
            assert!(
                blocks[0].contains("minecraft:end_gateway"),
                "{:?}",
                view.log()
            );
        });
}
