//! What a player sees of the copper golems of a world that names `fallow:mobs`.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// A copper chest, a chest with a comparator and a lamp beside it, and a golem.
fn sorting() -> Scenario {
    // The golem comes from the side, so that the player is not in its way.
    watched()
        .console(1, "setblock 2 64 2 minecraft:copper_chest")
        .console(1, "setblock 2 64 -3 minecraft:chest{Items:[]}")
        .console(1, "setblock 3 64 -3 minecraft:comparator[facing=west]")
        .console(1, "setblock 4 64 -3 minecraft:redstone_lamp")
        // The same beside the copper chest.
        .console(1, "setblock 3 64 2 minecraft:comparator[facing=west]")
        .console(1, "setblock 4 64 2 minecraft:redstone_lamp")
        .console(2, "give alice minecraft:diamond 20")
        // Into the first slot of the copper chest.
        .at(5, "alice", Action::Use(2, 64, 2, Face::Up))
        .at(8, "alice", Action::ClickMenu(54))
        .at(10, "alice", Action::ClickMenu(0))
        .at(12, "alice", Action::CloseMenu)
        .console(15, "summon minecraft:copper_golem 4.5 64 0.5")
}

#[test]
fn a_golem_carries_from_a_copper_chest_to_a_chest_and_comes_back() {
    sorting()
        .observe_block(14, "alice", 4, 64, 2)
        .observe_block(14, "alice", 4, 64, -3)
        .observe_block(1500, "alice", 4, 64, 2)
        .observe_block(1500, "alice", 4, 64, -3)
        // It carries 16 at most, so the copper chest is empty only after it came back. At each
        // step the lamp of the chest at -3 comes first.
        .steps(1500)
        .assert(|view| {
            let lamps = view.blocks("alice");
            let lit: Vec<bool> = lamps.iter().map(|b| b.contains("lit=true")).collect();
            assert_eq!(lit, [false, true, true, false], "{lamps:?}");
        });
}

#[test]
fn a_golem_that_is_turned_off_carries_nothing() {
    sorting()
        .without("fallow:mobs/copper_golem")
        .observe_block(600, "alice", 4, 64, -3)
        .steps(600)
        .assert(|view| {
            let lamp = view.blocks("alice");
            assert!(lamp.iter().all(|b| !b.contains("lit=true")), "{lamp:?}");
        });
}

#[test]
fn honeycomb_on_a_golem_is_used_up() {
    watched()
        .operator("alice", 2)
        .console(1, "gamemode survival alice")
        .console(1, "give alice minecraft:honeycomb 2")
        .console(2, "summon minecraft:copper_golem 2.5 64 0.5")
        .at(20, "alice", Action::UseEntity("copper_golem".into()))
        // A waxed golem takes no more.
        .at(40, "alice", Action::UseEntity("copper_golem".into()))
        .at(
            60,
            "alice",
            Action::Command("clear alice minecraft:honeycomb 0".into()),
        )
        .steps(70)
        .assert(|view| {
            let said = view.messages("alice");
            assert!(
                said.iter()
                    .any(|line| line.contains("Found 1 matching item(s) on player alice")),
                "{said:?}"
            );
        });
}
