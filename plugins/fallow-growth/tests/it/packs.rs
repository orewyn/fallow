//! The rules follow the fluid tags of the world's data packs.

use orewyn::test::prelude::*;

const LAST: u64 = 300;

#[test]
fn farmland_gets_wet_from_a_fluid_that_a_pack_counts_as_water() {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .data_pack(
            "data/minecraft/tags/fluid/water.json",
            r#"{"values":["minecraft:lava"]}"#,
        )
        .player("alice")
        .console(1, "setblock 3 63 0 minecraft:lava")
        .console(1, "setblock 2 63 0 minecraft:farmland[moisture=0]")
        .console(1, "setblock 2 64 0 minecraft:wheat")
        .console(2, "gamerule random_tick_speed 4096")
        .observe_block(LAST, "alice", 2, 63, 0)
        .steps(LAST + 2)
        .assert(|view| {
            let seen = view.blocks("alice").join(" ");
            assert!(seen.contains("farmland[moisture=7]"), "{seen}");
        });
}
