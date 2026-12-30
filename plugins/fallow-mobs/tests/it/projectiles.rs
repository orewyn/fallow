//! The bell that a projectile hits.

use orewyn::test::prelude::*;

/// `block`, which a dispenser then throws `item` at.
fn shot(block: &str, item: &str) -> Scenario {
    let dispenser = format!(
        "setblock 2 64 0 minecraft:dispenser[facing=east]{{Items:[{{Slot:0b,id:\"minecraft:{item}\",count:1}}]}}"
    );
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .console(1, "gamerule random_tick_speed 0")
        .console(1, &format!("setblock 3 64 0 minecraft:{block}"))
        .console(3, &dispenser)
        .console(5, "setblock 1 64 0 minecraft:redstone_block")
        .observe_block(40, "alice", 3, 64, 0)
        .steps(42)
}

#[test]
fn a_snowball_rings_a_bell() {
    shot("bell[attachment=floor,facing=east]", "snowball").assert(|view| {
        let sounds = view.log().of_kind("sound");
        let rung = sounds
            .iter()
            .any(|o| format!("{o:?}").contains("block.bell.use"));
        assert!(rung, "{sounds:?}");
        // The bell swings toward the side that was hit: west is 4.
        let events = view.log().of_kind("block-event");
        let swung = events.iter().any(|o| o.value == "1 4 at 3,64,0");
        assert!(swung, "{events:?}");
    });
}
