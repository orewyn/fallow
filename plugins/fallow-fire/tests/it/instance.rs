//! What a player sees: fire that the plugin claims burns the wool beside it, which no rule of
//! orewyn then does.

use orewyn::test::prelude::*;

/// After the blocks are placed, and before the first tick of the fire.
const PLACED: u64 = 5;
const LAST: u64 = 600;
const WOOL: [(i32, i32); 4] = [(1, 0), (3, 0), (2, -1), (2, 1)];

#[test]
fn fire_burns_wool_away() {
    assert!(wool_burns(&[]), "no wool burnt");
}

/// Sets fire among four blocks of wool after `commands`, and answers whether alice then sees
/// any of them gone.
pub(crate) fn wool_burns(commands: &[&str]) -> bool {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .console(1, "setblock 2 63 0 minecraft:netherrack");
    for command in commands {
        scenario = scenario.console(1, command);
    }
    for (x, z) in WOOL {
        scenario = scenario.console(1, &format!("setblock {x} 64 {z} minecraft:white_wool"));
    }
    scenario = scenario.console(2, "setblock 2 64 0 minecraft:fire");
    for (x, z) in WOOL {
        scenario = scenario
            .observe_block(PLACED, "alice", x, 64, z)
            .observe_block(LAST, "alice", x, 64, z);
    }
    let mut burnt = false;
    scenario.steps(LAST + 2).assert(|view| {
        let seen = view.blocks("alice");
        // Wool that was never placed is air, which must not pass for burnt.
        let wool = |b: &&str| b.contains("white_wool");
        let placed = seen.iter().take(WOOL.len()).filter(|b| wool(b)).count();
        assert_eq!(placed, WOOL.len(), "{seen:?}");
        burnt = !seen.iter().skip(WOOL.len()).all(wool);
    });
    burnt
}
