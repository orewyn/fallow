//! What a player sees of `/team` and `/teammsg`.

use orewyn::test::prelude::*;

use crate::commands::said;

fn two_players() -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .player("bob")
        .operator("alice", 4)
}

/// Types the lines of `who`, a few ticks apart.
fn typed(mut scenario: Scenario, lines: &[(&str, &str)]) -> Scenario {
    for (i, (who, line)) in (0..).zip(lines) {
        scenario = scenario.at(10 + i * 3, who, Action::Command((*line).into()));
    }
    scenario
}

/// Everything `player` saw, without the colours of the words.
fn heard(view: &View, player: &str) -> String {
    ["[red]", "[dark_red]", "[white]"]
        .iter()
        .fold(said(view, player), |heard, colour| {
            heard.replace(colour, "")
        })
}

fn assert_all(said: &str, messages: &[&str]) {
    for message in messages {
        assert!(said.contains(message), "{message}: {said}");
    }
}

#[test]
fn a_team_is_made_changed_and_removed_with_vanillas_words() {
    let lines = [
        "team list",
        "team add ops",
        "team add ops",
        "team modify ops color red",
        "team modify ops color red",
        "team modify ops prefix \"R \"",
        "team modify ops suffix \" r\"",
        "team modify ops friendlyFire false",
        "team modify ops friendlyFire false",
        "team modify ops seeFriendlyInvisibles false",
        "team modify ops nametagVisibility hideForOtherTeams",
        "team modify ops collisionRule pushOwnTeam",
        "team modify ops displayName \"Reds\"",
        "team join ops @a",
        "team list",
        "team list ops",
        "team leave bob",
        "team empty ops",
        "team empty ops",
        "team list ops",
        "team remove ops",
        "team remove ops",
    ];
    let lines: Vec<_> = lines.iter().map(|line| ("alice", *line)).collect();
    typed(two_players(), &lines).steps(90).assert(|view| {
        assert_all(
            &heard(view, "alice"),
            &[
                "There are no teams",
                "Created team [ops]",
                "A team already exists by that name",
                "Updated the color for team [ops] to red",
                "Nothing changed. That team already has that color",
                "Team prefix set to R ",
                "Team suffix set to  r",
                "Disabled friendly fire for team [ops]",
                "Nothing changed. Friendly fire is already disabled for that team",
                "Team [ops] can no longer see invisible teammates",
                "Nametag visibility for team [ops] is now \\\"Hide for other teams\\\"",
                "Collision rule for team [ops] is now \\\"Push own team\\\"",
                "Updated the name of team [Reds]",
                "Added 2 members to team [Reds]",
                "There are 1 team(s): [Reds]",
                "Team [Reds] has 2 member(s): alice, bob",
                "Removed bob from any team",
                "Removed 1 member(s) from team [Reds]",
                "Nothing changed. That team is already empty",
                "There are no members on team [Reds]",
                "Removed team [Reds]",
                "Unknown team 'ops'",
            ],
        );
        // What the other player's client is told about the team.
        let seen: Vec<String> = ["team", "team-joined", "team-left", "team-removed"]
            .iter()
            .flat_map(|kind| view.log().of_kind(kind))
            .filter(|o| o.subject == "bob")
            .map(|o| format!("{} {}", o.kind, o.value))
            .collect();
        let seen = format!("{seen:?}");
        assert_all(
            &seen,
            &[
                "R ",
                "name-tags",
                "see-invisible=false",
                "team-joined",
                "team-left",
                "team-removed",
            ],
        );
    });
}

#[test]
fn commands_of_one_tick_see_each_other() {
    let mut scenario = two_players();
    for line in [
        "team add ops",
        "team modify ops color red",
        "team modify ops friendlyFire false",
        "team add ops",
    ] {
        scenario = scenario.at(10, "alice", Action::Command(line.into()));
    }
    scenario.steps(20).assert(|view| {
        assert_all(
            &heard(view, "alice"),
            &[
                "Updated the color for team [ops] to red",
                "Disabled friendly fire for team [ops]",
                "A team already exists by that name",
            ],
        );
    });
}

#[test]
fn a_team_message_reaches_the_team_and_spares_it() {
    let lines = [
        ("bob", "tm early"),
        ("alice", "team add ops"),
        ("alice", "team join ops @a[name=!carol]"),
        ("bob", "teammsg hello"),
        // The selector and friendly fire are the instance's.
        ("alice", "msg @a[team=ops] found"),
        ("alice", "team modify ops friendlyFire false"),
        ("alice", "damage bob 5000 player_attack by alice"),
    ];
    let scenario = two_players().player("carol");
    typed(scenario, &lines)
        .at(20, "carol", Action::Command("tm outsider".into()))
        .steps(50)
        .assert(|view| {
            let bob = heard(view, "bob");
            assert_all(
                &bob,
                &[
                    "You must be on a team to message your team",
                    "-> [ops] <bob> hello",
                    "whispers to you: found",
                ],
            );
            // Had the blow landed, everyone would see the death.
            assert!(!bob.contains("death.attack"), "{bob}");
        });
}

#[test]
fn the_console_makes_a_team() {
    two_players()
        .console(10, "team add blue \"Blues\"")
        .at(15, "alice", Action::Command("team list".into()))
        .steps(25)
        .assert(|view| {
            assert_all(&heard(view, "alice"), &["There are 1 team(s): [Blues]"]);
        });
}

#[test]
fn a_change_keeps_the_colours_that_the_team_already_had() {
    let lines = [
        ("alice", "team add ops"),
        (
            "alice",
            "team modify ops prefix {\"text\":\"R \",\"color\":\"gold\"}",
        ),
        ("alice", "team join ops bob"),
        ("alice", "team modify ops suffix \" r\""),
    ];
    // After the reload the plugin has not written the prefix, as with a team of another plugin.
    typed(two_players(), &lines)
        .reload_at(17)
        .steps(30)
        .assert(|view| {
            let teams = view.log().of_kind("team");
            let last = teams
                .iter()
                .rfind(|o| o.subject == "bob")
                .map(|o| o.value.clone())
                .unwrap_or_default();
            assert!(last.contains("[gold]R ") && last.contains("| r "), "{last}");
        });
}
