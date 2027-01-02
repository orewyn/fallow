//! What a player sees of a sticky piston of the plugin: the row that it pushes and the block
//! that it pulls back, the events that move them on the client, and the sounds.

use orewyn::test::prelude::*;

const BUILD: u64 = 5;
const POWER: u64 = 40;
const UNPOWER: u64 = 60;
const LOOK: u64 = 80;

#[test]
fn a_sticky_piston_pushes_a_row_and_pulls_its_first_block_back() {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .at(1, "alice", Action::MoveTo(2.5, 64.0, 2.5));
    let blocks = [
        "1 64 0 minecraft:sticky_piston[facing=east]",
        "2 64 0 minecraft:stone",
        "3 64 0 minecraft:dirt",
    ];
    for block in blocks {
        scenario = scenario.console(BUILD, &format!("setblock {block}"));
    }
    scenario = scenario
        .console(POWER, "setblock 0 64 0 minecraft:redstone_block")
        .console(UNPOWER, "setblock 0 64 0 minecraft:air");
    for step in [UNPOWER - 1, LOOK] {
        for x in 2..=4 {
            scenario = scenario.observe_block(step, "alice", x, 64, 0);
        }
    }
    scenario.steps(LOOK + 2).assert(|view| {
        let seen = view.blocks("alice");
        let pushed = ["piston_head", "stone", "dirt"];
        let pulled = ["stone", "air", "dirt"];
        for (got, want) in seen.iter().zip(pushed.into_iter().chain(pulled)) {
            assert!(got.contains(&format!("minecraft:{want}")), "{seen:?}");
        }
        let events = view.log().of_kind("block-event");
        assert_eq!(events.len(), 2, "{events:?}");
        let sounds = format!("{:?}", view.log().of_kind("sound"));
        for sound in ["block.piston.extend", "block.piston.contract"] {
            assert!(sounds.contains(sound), "{sounds}");
        }
    });
}
