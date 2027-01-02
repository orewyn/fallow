//! A minecart that Orewyn moves over the rails of the plugin.

use orewyn::test::prelude::*;

const BUILD: u64 = 5;
const PUT: u64 = 60;
const LAST: u64 = 240;

#[test]
fn a_cart_from_a_powered_rail_switches_a_detector_rail_on_and_off() {
    // The powered rail climbs to the first rail, so a cart on it rolls off and is sped up.
    let mut blocks = vec![
        "0 64 0 minecraft:stone".to_owned(),
        "0 65 0 minecraft:rail[shape=east_west]".to_owned(),
        "1 63 0 minecraft:redstone_block".to_owned(),
        "1 64 0 minecraft:powered_rail[shape=east_west]".to_owned(),
    ];
    blocks.extend((2..12).map(|x| {
        let rail = if x == 4 { "detector_rail" } else { "rail" };
        format!("{x} 64 0 minecraft:{rail}[shape=east_west]")
    }));
    blocks.push("4 64 1 minecraft:redstone_lamp".to_owned());
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .every_tick()
        .without("vanilla:redstone")
        .player("alice")
        .at(1, "alice", Action::MoveTo(2.5, 64.0, 2.5))
        .console(2, "give alice minecraft:minecart");
    for (step, block) in (BUILD..).zip(&blocks) {
        scenario = scenario.console(step, &format!("setblock {block}"));
    }
    // A player puts the cart on the slope.
    scenario = scenario.at(PUT, "alice", Action::Use(1, 64, 0, Face::Up));
    for step in PUT - 1..=LAST {
        scenario = scenario.observe_block(step, "alice", 4, 64, 1);
    }
    scenario.steps(LAST + 2).assert(|view| {
        let seen = view.blocks("alice");
        let lit = |state: &&str| state.contains("lit=true");
        assert!(!lit(&seen[0]), "{seen:?}");
        assert!(seen.iter().any(lit), "{seen:?}");
        assert!(!lit(&seen[seen.len() - 1]), "{seen:?}");
    });
}
