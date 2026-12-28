//! `examples/grove`: another author's plugin that places features with what `/place` links.

use crate::commands::{alice, assert_said, typed};

#[test]
fn another_plugin_grows_an_oak_and_buries_ore() {
    typed(
        alice().sibling("fallow-example-grove"),
        20,
        &[
            "fill 0 89 0 8 96 8 stone",
            "setblock 4 100 4 dirt",
            "grove 4 101 4",
        ],
    )
    .observe_block(100, "alice", 4, 101, 4)
    .steps(120)
    .assert(|view| {
        let said = view.messages("alice").join("\n");
        assert_said(
            &said,
            &[
                "Placed \"minecraft:oak\" at 4, 101, 4",
                "Placed \"minecraft:ore_diamond_large\" at 4, 93, 4",
            ],
        );
        let blocks = view.blocks("alice").join(";");
        assert!(blocks.contains("4,101,4 minecraft:oak_log"), "{blocks}");
    });
}
