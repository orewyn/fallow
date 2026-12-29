//! What a player sees of `/ride`.

use orewyn::test::prelude::*;

use crate::commands::{alice, assert_said, said, two_players, typed};

#[test]
fn ride_seats_entities_with_vanillas_words() {
    let lines = [
        "summon pig 2 64 2",
        "summon cow 3 64 2",
        "ride alice dismount",
        "ride alice mount bob",
        "ride alice mount alice",
        "ride alice mount @e[type=pig,limit=1]",
        "ride alice mount @e[type=cow,limit=1]",
        "ride @e[type=pig,limit=1] mount @e[type=pig,limit=1]",
        "ride alice dismount",
        "gamemode spectator",
        "ride alice mount @e[type=pig,limit=1]",
    ];
    typed(two_players(), 10, &lines).steps(130).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "alice is not riding any vehicle",
                "Players can't be ridden",
                "alice started riding minecraft:pig",
                "alice is already riding minecraft:pig",
                "Can't mount entity on itself or any of its passengers",
                "alice stopped riding minecraft:pig",
                "alice couldn't start riding minecraft:pig",
            ],
        );
    });
}

#[test]
fn the_console_seats_a_mob_and_a_passenger_cannot_carry_its_vehicle() {
    let lines = [
        "ride @e[type=cow,limit=1] mount @e[type=pig,limit=1]",
        "ride @e[type=cow,limit=1] dismount",
    ];
    typed(
        alice()
            .console(2, "summon pig 2 64 2")
            .console(3, "summon cow 3 64 2")
            .console(6, "ride @e[type=pig,limit=1] mount @e[type=cow,limit=1]"),
        10,
        &lines,
    )
    .steps(40)
    .assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Can't mount entity on itself or any of its passengers",
                "minecraft:cow is not riding any vehicle",
            ],
        );
    });
}

#[test]
fn a_player_in_a_boat_is_taken_off_it() {
    alice()
        .console(2, "give alice oak_boat")
        // Looks east and down, at the ground two blocks away.
        .at(10, "alice", Action::UseItem(-90.0, 40.0))
        .at(20, "alice", Action::UseEntity("oak_boat".into()))
        .at(30, "alice", Action::Command("ride alice dismount".into()))
        .steps(40)
        .assert(|view| {
            assert_said(
                &said(view, "alice"),
                &["alice stopped riding minecraft:oak_boat"],
            );
        });
}
