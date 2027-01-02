//! What a player sees of honeycomb, an axe, a dispenser and lightning on copper.

use orewyn::test::prelude::*;

fn click(x: i32) -> Action {
    Action::Use(x, 64, 0, Face::Up)
}

/// Alice beside the floor, with no random tick to weather anything.
fn scene() -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .console(1, "gamerule random_tick_speed 0")
}

#[test]
fn honeycomb_waxes_and_an_axe_takes_off_the_wax_then_a_stage() {
    // Orewyn has no advancements of its own.
    scene()
        .sibling("fallow-advancements")
        .console(
            1,
            "setblock 2 64 0 minecraft:exposed_cut_copper_stairs[facing=east]",
        )
        .console(2, "give alice minecraft:honeycomb 1")
        .at(4, "alice", click(2))
        .observe_block(8, "alice", 2, 64, 0)
        .console(9, "clear alice")
        .console(10, "give alice minecraft:iron_axe 1")
        .at(12, "alice", click(2))
        .observe_block(16, "alice", 2, 64, 0)
        .at(18, "alice", click(2))
        .observe_block(22, "alice", 2, 64, 0)
        .steps(24)
        .assert(|view| {
            let seen = view.blocks("alice");
            let want = [
                "minecraft:waxed_exposed_cut_copper_stairs[facing=east",
                "minecraft:exposed_cut_copper_stairs[facing=east",
                "minecraft:cut_copper_stairs[facing=east",
            ];
            let messages = view.messages("alice").join(" ");
            for advancement in ["wax_on", "wax_off"] {
                assert!(messages.contains(advancement), "{messages}");
            }
            assert_eq!(seen.len(), want.len(), "{seen:?}");
            for (got, want) in seen.iter().zip(want) {
                assert!(got.contains(want), "{seen:?}");
            }
        });
}

#[test]
fn an_axe_leaves_copper_as_it_is_in_adventure_mode() {
    scene()
        .console(1, "setblock 2 64 0 minecraft:exposed_copper")
        .console(2, "give alice minecraft:iron_axe 1")
        .console(2, "gamemode adventure alice")
        .at(4, "alice", click(2))
        .observe_block(8, "alice", 2, 64, 0)
        .steps(10)
        .assert(|view| {
            let seen = view.blocks("alice").join(" ");
            assert!(seen.contains("minecraft:exposed_copper"), "{seen}");
        });
}

/// A dispenser at `x` that faces east with one honeycomb.
fn dispenser(x: i32) -> String {
    let item = r#"{Slot:0b,id:"minecraft:honeycomb",count:1}"#;
    format!("setblock {x} 64 0 minecraft:dispenser[facing=east]{{Items:[{item}]}}")
}

#[test]
fn a_dispenser_waxes_both_halves_of_a_door() {
    scene()
        .console(1, "setblock 3 64 0 minecraft:copper_door[half=lower]")
        .console(1, "setblock 3 65 0 minecraft:copper_door[half=upper]")
        .console(2, &dispenser(2))
        .console(4, "setblock 1 64 0 minecraft:redstone_block")
        .observe_block(20, "alice", 3, 64, 0)
        .observe_block(20, "alice", 3, 65, 0)
        .steps(22)
        .assert(|view| {
            let seen = view.blocks("alice");
            assert_eq!(seen.len(), 2, "{seen:?}");
            for got in &seen {
                assert!(got.contains("minecraft:waxed_copper_door"), "{seen:?}");
            }
        });
}

#[test]
fn lightning_cleans_struck_copper_but_not_its_wax() {
    scene()
        .console(1, "setblock 2 64 0 minecraft:oxidized_copper")
        .console(1, "setblock 2 64 8 minecraft:waxed_oxidized_copper")
        .console(2, "summon minecraft:lightning_bolt 2.5 65 0.5")
        .console(2, "summon minecraft:lightning_bolt 2.5 65 8.5")
        .observe_block(20, "alice", 2, 64, 0)
        .observe_block(20, "alice", 2, 64, 8)
        .steps(22)
        .assert(|view| {
            let seen = view.blocks("alice").join(" ");
            assert!(seen.contains("minecraft:copper_block"), "{seen}");
            assert!(seen.contains("minecraft:waxed_oxidized_copper"), "{seen}");
        });
}
