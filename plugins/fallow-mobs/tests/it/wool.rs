//! The wool of sheep in a world that names `fallow:mobs`: a player dyes it, and a lamb gets the
//! mix of its parents' colours. A sheep keeps a dye of its own colour, which shows its colour.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// `alice` in survival with two red dyes, who uses one on a sheep of `data`.
fn dyeing(data: &str) -> Scenario {
    watched()
        .operator("alice", 2)
        .console(1, "gamemode survival alice")
        .console(1, "give alice minecraft:red_dye 2")
        .console(2, &format!("summon minecraft:sheep 2.5 64 0.5 {data}"))
        .at(20, "alice", Action::UseEntity("sheep".into()))
}

/// Whether `alice` has `count` stacks or items of `item` left at `step`.
fn left(scenario: Scenario, step: u64, item: &str, count: u32) {
    let command = format!("clear @s minecraft:{item} 0");
    let found = format!("Found {count} matching item(s) on player alice");
    scenario
        .at(step, "alice", Action::Command(command))
        .steps(step + 20)
        .assert(move |view| {
            let said = view.messages("alice");
            assert!(said.iter().any(|line| line.contains(&found)), "{said:?}");
        });
}

#[test]
fn a_dye_colours_a_sheep_and_is_used_up_once() {
    left(dyeing(""), 40, "red_dye", 1);
    // The sheep is red by now, so it takes no second red dye.
    let again = dyeing("").at(40, "alice", Action::UseEntity("sheep".into()));
    left(again, 60, "red_dye", 1);
}

#[test]
fn a_sheep_keeps_a_dye_of_its_own_colour_and_a_shorn_one_keeps_any() {
    left(dyeing("{Color:14b}"), 40, "red_dye", 2);
    left(dyeing("{Sheared:1b}"), 40, "red_dye", 2);
}

/// `alice` with the lamb of a red and a yellow sheep alone near them.
fn lamb() -> Scenario {
    watched()
        .operator("alice", 2)
        .console(1, "gamemode survival alice")
        .console(1, "give alice minecraft:wheat 2")
        .console(
            2,
            "summon minecraft:sheep 2.5 64 0.5 {Color:14b,Tags:[\"parent\"]}",
        )
        .console(
            2,
            "summon minecraft:sheep 4.5 64 0.5 {Color:4b,Tags:[\"parent\",\"mate\"]}",
        )
        .at(20, "alice", Action::UseEntity("sheep".into()))
        .console(30, "tp @e[tag=mate] 1.5 64 0.5")
        .at(40, "alice", Action::UseEntity("sheep".into()))
        .console(70, "tp @e[tag=parent] 30.5 64 30.5")
}

/// The lamb, to which `alice` then holds one of two dyes of `color`.
fn lamb_dyed(color: &str) -> Scenario {
    lamb()
        .console(72, &format!("give alice minecraft:{color}_dye 2"))
        .at(75, "alice", Action::UseEntity("sheep".into()))
}

#[test]
fn the_lamb_of_a_red_and_a_yellow_sheep_is_orange() {
    // A lamb that is orange takes no orange dye, but it does take a white one.
    left(lamb_dyed("orange"), 90, "orange_dye", 2);
    left(lamb_dyed("white"), 90, "white_dye", 1);
}
