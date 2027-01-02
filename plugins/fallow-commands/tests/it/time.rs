//! What a player sees of `/time`.

use crate::commands::{alice, assert_said, said, typed};

/// Runs `lines` as an operator, one every five steps, and asserts that the player hears
/// each message.
fn answered(lines: &[&str], messages: &'static [&str]) {
    let count = u64::try_from(lines.len()).unwrap_or(0);
    typed(alice(), 5, lines)
        .steps(30 + count * 5)
        .assert(move |view| assert_said(&said(view, "alice"), messages));
}

#[test]
fn a_clock_is_set_to_ticks_and_to_markers() {
    answered(
        &[
            "time pause",
            "time set 1d",
            "time set 24000",
            "time set day",
            "time set minecraft:day",
            "time add -100",
            "time query time",
            "time query day",
            "time query day repetition",
            "time set dawn",
        ],
        &[
            "Paused clock minecraft:overworld",
            "Set minecraft:overworld to 24000 tick(s)",
            "Clock minecraft:overworld is already set to 24000 tick(s)",
            "Set minecraft:overworld to time marker minecraft:day",
            "Clock minecraft:overworld is already at time marker minecraft:day",
            "Set minecraft:overworld to 24900 tick(s)",
            "Clock minecraft:overworld is at 24900 tick(s)",
            "Timeline minecraft:day is at 900 tick(s)",
            "Timeline minecraft:day has passed 1 repetition(s)",
            "Time marker minecraft:dawn does not exist for clock minecraft:overworld",
        ],
    );
}

#[test]
fn a_clock_is_paused_resumed_and_given_a_rate() {
    answered(
        &[
            "time pause",
            "time pause",
            "time resume",
            "time resume",
            "time rate 2",
            "time rate 2",
        ],
        &[
            "Paused clock minecraft:overworld",
            "Clock minecraft:overworld is already paused",
            "Resumed clock minecraft:overworld",
            "Clock minecraft:overworld is already running",
            "Clock minecraft:overworld will now advance at 2.0x normal rate",
            "Clock minecraft:overworld is already advancing at 2.0x normal rate",
        ],
    );
}

#[test]
fn a_named_clock_answers_for_its_own_timelines() {
    answered(
        &[
            "time of overworld pause",
            "time of minecraft:overworld set noon",
            "time of overworld query time",
            "time of overworld query moon repetition",
            "time of sundial query time",
            "time query sundial",
        ],
        &[
            "Paused clock minecraft:overworld",
            "Set minecraft:overworld to time marker minecraft:noon",
            "Clock minecraft:overworld is at 6000 tick(s)",
            "Timeline minecraft:moon has passed 0 repetition(s)",
            "Can't find element 'minecraft:sundial' of type 'minecraft:world_clock'",
            "Can't find element 'minecraft:sundial' of type 'minecraft:timeline'",
        ],
    );
}
