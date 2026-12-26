//! What a player sees: fire that the plugin claims burns the wool beside it, which no rule of
//! orewyn then does.

use orewyn::test::prelude::*;

const LAST: u64 = 600;
const WOOL: [(i32, i32); 4] = [(1, 0), (3, 0), (2, -1), (2, 1)];

#[test]
fn fire_burns_wool_away() {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .console(1, "setblock 2 63 0 minecraft:netherrack");
    for (x, z) in WOOL {
        scenario = scenario.console(1, &format!("setblock {x} 64 {z} minecraft:white_wool"));
    }
    scenario = scenario.console(2, "setblock 2 64 0 minecraft:fire");
    for (x, z) in WOOL {
        scenario = scenario.observe_block(LAST, "alice", x, 64, z);
    }
    scenario.steps(LAST + 2).assert(|view| {
        let seen = view.blocks("alice");
        let burnt = seen.iter().any(|b| !b.contains("white_wool"));
        assert!(burnt, "{seen:?}");
    });
}
