//! A hopper feeds a composter that the plugin claims. The recorded case `composters` holds what
//! a hand does.

use orewyn::test::prelude::*;

const DONE: u64 = 260;

#[test]
fn a_hopper_fills_a_composter_and_takes_its_bone_meal() {
    // Seven pies fill it, it ripens, the lower hopper takes the bone meal and the eighth goes in.
    let pies = r#"hopper{Items:[{Slot:0b,id:"minecraft:pumpkin_pie",count:8}]}"#;
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("ann")
        .console(1, "tp ann 0.5 64 0.5")
        .console(2, "setblock 2 64 0 hopper")
        .console(2, "setblock 2 65 0 composter")
        .console(3, &format!("setblock 2 66 0 {pies}"))
        .observe_block(DONE - 1, "ann", 2, 65, 0)
        .steps(DONE)
        .assert(|view| {
            let blocks = view.blocks("ann").join(" ");
            assert!(blocks.contains("composter[level=1]"), "{blocks}");
        });
}
