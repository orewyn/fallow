//! What a player sees of `/scoreboard` and `/trigger`.

use orewyn::test::prelude::*;

use crate::commands::{assert_said, said, two_players};

/// Alice types `lines` from step 10 on, three steps apart.
fn typed(lines: &[&str]) -> Scenario {
    crate::commands::typed(two_players(), 3, lines)
}

/// Everything `player` saw, without the colours of the words.
fn heard(view: &View, player: &str) -> String {
    said(view, player)
        .replace("[red]", "")
        .replace("[white]", "")
}

/// Every observation of `kind` that `player` made.
fn seen(view: &View, player: &str, kind: &str) -> String {
    let found: Vec<String> = view
        .log()
        .of_kind(kind)
        .iter()
        .filter(|o| o.subject == player)
        .map(|o| o.value.clone())
        .collect();
    format!("{found:?}")
}

#[test]
fn objectives_and_scores_answer_with_vanillas_words() {
    let lines = [
        "scoreboard objectives list",
        "scoreboard objectives add kills dummy \"Kills\"",
        "scoreboard objectives add kills dummy",
        "scoreboard objectives add bad food",
        "scoreboard objectives list",
        "scoreboard players list",
        "scoreboard players set alice kills 7",
        "scoreboard players add alice kills 2",
        "scoreboard players remove alice kills 1",
        "scoreboard players set #half kills -7",
        "scoreboard players set #two kills 2",
        "scoreboard players operation #half kills /= #two kills",
        "scoreboard players operation alice kills >< bob kills",
        "scoreboard players operation alice kills += @a kills",
        "scoreboard players get bob kills",
        "scoreboard players get carol kills",
        "scoreboard players list bob",
        "scoreboard players list",
        "scoreboard players reset #two",
        "scoreboard players reset @a kills",
        "scoreboard objectives setdisplay sidebar kills",
        "scoreboard objectives setdisplay sidebar kills",
        "scoreboard objectives setdisplay below_name kills",
        "scoreboard objectives setdisplay list kills",
        "scoreboard objectives setdisplay sidebar",
        "scoreboard objectives setdisplay sidebar",
        "scoreboard objectives modify kills displayname \"Slain\"",
        "scoreboard objectives remove kills",
        "scoreboard objectives remove kills",
    ];
    typed(&lines).steps(110).assert(|view| {
        assert_said(
            &heard(view, "alice"),
            &[
                "There are no objectives",
                "Created new objective [Kills]",
                "An objective already exists by that name",
                "Unknown criterion 'food'",
                "There are 1 objective(s): [Kills]",
                "There are no tracked entities",
                "Set [Kills] for alice to 7",
                "Added 2 to [Kills] for alice (now 9)",
                "Removed 1 from [Kills] for alice (now 8)",
                "Set [Kills] for #half to -4",
                "Set [Kills] for alice to 0",
                "Set [Kills] for alice to 8",
                "bob has 8 [Kills]",
                "Can't get value of kills for carol; none is set",
                "bob has 1 score(s):",
                "There are 4 tracked entity/entities: #half, #two, alice, bob",
                "Reset all scores for #two",
                "Reset [Kills] for 2 entities",
                "Set display slot sidebar to show objective [Kills]",
                "That display slot is already showing that objective",
                "Set display slot below_name to show objective [Kills]",
                "Cleared any objectives in display slot sidebar",
                "That display slot is already empty",
                "Changed the display name of kills to [Slain]",
                "Removed objective [Slain]",
                "Unknown scoreboard objective 'kills'",
            ],
        );
        let bob = seen(view, "bob", "display");
        assert_said(&bob, &["kills"]);
    });
}

#[test]
fn a_player_uses_a_trigger_once_for_each_time_it_is_enabled() {
    two_players()
        .at(
            10,
            "alice",
            command("scoreboard objectives add vote trigger"),
        )
        .at(13, "bob", command("trigger vote"))
        .at(16, "alice", command("scoreboard players enable bob vote"))
        .at(19, "alice", command("scoreboard players enable bob vote"))
        .at(22, "bob", command("trigger vote"))
        .at(25, "bob", command("trigger vote"))
        .at(28, "alice", command("scoreboard players enable @a vote"))
        .at(31, "bob", command("trigger vote add 5"))
        .at(34, "alice", command("trigger vote set 3"))
        .at(37, "alice", command("tag @a[scores={vote=6}] add voted"))
        .console(40, "trigger vote")
        .steps(50)
        .assert(|view| {
            assert_said(
                &heard(view, "bob"),
                &[
                    "You cannot trigger this objective yet",
                    "Triggered [vote]",
                    "Triggered [vote] (added 5 to value)",
                ],
            );
            assert_said(
                &heard(view, "alice"),
                &[
                    "Enabled trigger [vote] for bob",
                    "That trigger is already enabled",
                    "Enabled trigger [vote] for 2 entities",
                    "Triggered [vote] (set value to 3)",
                    "Added tag",
                    "to bob",
                ],
            );
        });
}

fn command(line: &str) -> Action {
    Action::Command(line.into())
}

#[test]
fn deaths_health_and_statistics_change_their_objectives() {
    let lines = [
        "scoreboard objectives add deaths deathCount",
        "scoreboard objectives add hp health",
        "scoreboard objectives add died minecraft.custom:minecraft.deaths",
        "scoreboard objectives add played minecraft.custom:minecraft.play_time",
        "scoreboard players set bob hp 1",
        "damage bob 5 generic",
        "scoreboard players get bob hp",
        "kill bob",
        "scoreboard players get bob deaths",
        "scoreboard players get bob died",
        "msg @a[scores={played=1..}] counted",
    ];
    // Orewyn counts no statistics of its own.
    typed(&lines)
        .sibling("fallow-statistics")
        .steps(55)
        .assert(|view| {
            assert_said(
                &heard(view, "alice"),
                &[
                    "Scoreboard objective 'hp' is read-only",
                    "bob has 15 [hp]",
                    "bob has 1 [deaths]",
                    "bob has 1 [died]",
                ],
            );
            assert_said(&heard(view, "bob"), &["whispers to you: counted"]);
        });
}

#[test]
fn the_console_keeps_scores_and_a_selector_picks_by_them() {
    two_players()
        .console(10, "scoreboard objectives add rank dummy")
        .console(13, "scoreboard players set alice rank 3")
        .console(16, "scoreboard players add @a[name=bob] rank 5")
        .at(20, "alice", command("msg @a[scores={rank=4..}] high"))
        .at(23, "alice", command("scoreboard players list bob"))
        .steps(35)
        .assert(|view| {
            assert_said(&heard(view, "bob"), &["whispers to you: high"]);
            assert_said(&heard(view, "alice"), &["bob has 1 score(s):", "[rank]: 5"]);
        });
}

#[test]
fn a_criterion_counts_on_after_a_reload() {
    typed(&["scoreboard objectives add deaths deathCount"])
        .reload_at(17)
        .at(25, "alice", command("kill bob"))
        .at(30, "alice", command("scoreboard players get bob deaths"))
        .steps(40)
        .assert(|view| {
            assert_said(&heard(view, "alice"), &["bob has 1 [deaths]"]);
        });
}
