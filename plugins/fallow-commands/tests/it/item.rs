//! What a player sees of `/item`.

use orewyn::test::prelude::*;

use crate::commands::said;

/// Runs each line as alice, ten steps apart, and looks at what alice and bob read.
pub(crate) fn run(lines: &[&str], console: &[&str], check: impl FnOnce(&str, &str)) {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .keep_players()
        .player("alice")
        .operator("alice", 4)
        .player("bob");
    let mut step = 10;
    for line in console {
        scenario = scenario.console(step, line);
        step += 10;
    }
    for line in lines {
        scenario = scenario.at(step, "alice", Action::Command((*line).into()));
        step += 10;
    }
    scenario
        .steps(step + 10)
        .assert(|view| check(&said(view, "alice"), &said(view, "bob")));
}

pub(crate) fn assert_said(said: &str, messages: &[&str]) {
    for message in messages {
        assert!(said.contains(message), "{message}: {said}");
    }
}

#[test]
fn items_are_replaced_in_players_and_blocks_and_copied_between_them() {
    run(
        &[
            "clear bob diamond 0",
            "setblock 3 101 3 chest",
            "item replace block 3 101 3 container.0 with diamond 3",
            "item replace entity bob hotbar.1 from block 3 101 3 container.0",
            "clear bob diamond 0",
            "item replace block 3 101 3 container.26 from entity bob hotbar.*",
            "item replace entity bob weapon.offhand from entity bob hotbar.0",
            "clear bob diamond 0",
        ],
        &["item replace entity bob hotbar.0 with diamond 2"],
        |alice, _| {
            assert_said(
                alice,
                &[
                    "Found 2 matching item(s) on player bob",
                    "Replaced 1 slot(s) at 3, 101, 3 with [",
                    "Replaced 1 slot(s) on bob",
                    "Found 5 matching item(s) on player bob",
                    "Replaced 1 slot(s) at 3, 101, 3",
                    "Found 7 matching item(s) on player bob",
                ],
            );
        },
    );
}

#[test]
fn the_slots_of_a_mob_are_filled_and_read() {
    run(
        &[
            "summon pig",
            "item replace entity @e[type=pig] weapon.mainhand with stick 4",
            "item replace entity bob hotbar.0 from entity @e[type=pig] weapon.mainhand",
            "clear bob stick 0",
        ],
        &[],
        |alice, _| {
            assert_said(
                alice,
                &[
                    "Replaced 1 slot(s) on minecraft:pig with [",
                    "Replaced 1 slot(s) on bob",
                    "Found 4 matching item(s) on player bob",
                ],
            );
        },
    );
}

#[test]
fn item_answers_a_wrong_place_slot_or_modifier_with_vanillas_words() {
    run(
        &[
            "item replace block 3 100 3 container.0 with diamond",
            "item replace entity bob nonsense with diamond",
            "item replace entity bob saddle with diamond",
            "item replace entity bob hotbar.0 with ender_pearl 17",
            "item replace entity bob hotbar.0 from entity bob saddle",
            "item modify entity bob hotbar.0 acme:nothing",
        ],
        &[],
        |alice, _| {
            assert_said(
                alice,
                &[
                    "Target position 3, 100, 3 is not a container",
                    "Unknown slot 'nonsense'",
                    "The target does not have slot saddle",
                    "can only stack up to 16",
                    "The source does not have slot saddle",
                    "Unknown item modifier 'acme:nothing'",
                ],
            );
        },
    );
}

#[test]
fn fill_repeats_the_items_and_override_empties_the_slots_that_are_left() {
    run(
        &[
            "item override entity bob hotbar.* from entity bob hotbar.0",
            "clear bob stick 0",
            "clear bob diamond 0",
            "item fill entity bob hotbar.* from entity bob hotbar.0",
            "clear bob diamond 0",
            "item override entity bob hotbar.* with stick 3",
            "clear bob stick 0",
            "item fill entity bob hotbar.* with stick 4",
            "clear bob stick 0",
        ],
        &[
            "item replace entity bob hotbar.0 with diamond 2",
            "item replace entity bob hotbar.1 with stick 5",
        ],
        |alice, _| {
            assert_said(
                alice,
                &[
                    "Replaced 9 slot(s) on bob",
                    // `override` emptied the slot with the sticks and kept one copy.
                    "No items were found on player bob",
                    "Found 2 matching item(s) on player bob",
                    // `fill` put a copy in all nine.
                    "Found 18 matching item(s) on player bob",
                    "Replaced 9 slot(s) on bob with [",
                    "Found 3 matching item(s) on player bob",
                    "Found 36 matching item(s) on player bob",
                ],
            );
        },
    );
}
