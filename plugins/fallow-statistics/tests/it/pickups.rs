//! Picking a stack up, sleeping a night, resting and leaving, counted.

use orewyn::test::prelude::*;

use super::counts;

fn pick_up_and_sleep() -> Scenario {
    Scenario::new()
        .arena()
        // Orewyn puts no player to bed: `fallow:daylight` does.
        .sibling("fallow-daylight")
        .player("alice")
        .console(11, "give alice minecraft:iron_pickaxe")
        .console(11, "setblock 2 64 0 minecraft:stone")
        .console(
            11,
            "setblock 0 64 4 minecraft:red_bed[part=foot,facing=south]",
        )
        .console(
            11,
            "setblock 0 64 5 minecraft:red_bed[part=head,facing=south]",
        )
        .console(11, "difficulty peaceful")
        .console(11, "time set midnight")
        .at(13, "alice", Action::StartDig(2, 64, 0))
        .at(19, "alice", Action::FinishDig(2, 64, 0))
        // Onto what the stone dropped.
        .at(24, "alice", Action::MoveTo(2.5, 64.0, 0.5))
        .at(30, "alice", Action::MoveTo(0.5, 64.0, 2.5))
        .at(32, "alice", Action::Use(0, 64, 4, Face::Up))
}

#[test]
fn a_pickup_and_a_night_are_counted() {
    counts(
        pick_up_and_sleep,
        36,
        &[
            ("picked_up", "cobblestone", 1),
            ("custom", "sleep_in_bed", 1),
        ],
    );
}

#[test]
fn lying_down_resets_the_time_since_rest() {
    // Asked while alice still lies: vanilla counts no time since rest in bed.
    counts(pick_up_and_sleep, 60, &[("custom", "time_since_rest", 0)]);
}

fn walk_and_leave_at_once() -> Scenario {
    Scenario::new()
        .arena()
        .keep_players()
        .player("alice")
        // The move is kept for the tick, and the player is gone by then.
        .at(13, "alice", Action::MoveTo(0.5, 64.0, 3.5))
        .at(13, "alice", Action::Leave)
        .at(16, "alice", Action::Join)
}

#[test]
fn a_move_in_the_tick_of_a_leave_is_counted() {
    counts(
        walk_and_leave_at_once,
        30,
        &[("custom", "walk_one_cm", 300)],
    );
}
