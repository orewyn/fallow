//! Score holders and death messages in `/team`.

use orewyn::test::prelude::*;

use crate::commands::{assert_said, two_players};
use crate::team::{heard, typed};

#[test]
fn join_and_leave_take_any_score_holder() {
    let lines = [
        "team add ops",
        "team join ops Zed",
        "team join ops *",
        "scoreboard objectives add points dummy",
        "scoreboard players set Yan points 1",
        "scoreboard players set #half points 1",
        "team join ops *",
        "team list ops",
        "team leave Zed",
        "team leave *",
        "team list ops",
    ];
    let lines: Vec<_> = lines.iter().map(|line| ("alice", *line)).collect();
    typed(two_players(), &lines).steps(50).assert(|view| {
        assert_said(
            &heard(view, "alice"),
            &[
                "Added Zed to team [ops]",
                "No relevant score holders could be found",
                "Added 2 members to team [ops]",
                "Team [ops] has 3 member(s): #half, Yan, Zed",
                "Removed Zed from any team",
                "Removed 2 members from any team",
                "There are no members on team [ops]",
            ],
        );
    });
}

#[test]
fn a_team_says_who_hears_of_its_deaths() {
    let lines = [
        "team add ops",
        "team modify ops deathMessageVisibility always",
        "team modify ops deathMessageVisibility hideForOwnTeam",
        "team modify ops deathMessageVisibility never",
        "team join ops bob",
        "damage bob 5000 player_attack by alice",
    ];
    let lines: Vec<_> = lines.iter().map(|line| ("alice", *line)).collect();
    typed(two_players(), &lines).steps(40).assert(|view| {
        let alice = heard(view, "alice");
        assert_said(
            &alice,
            &[
                "Nothing changed. Death message visibility is already that value",
                "Death message visibility for team [ops] is now \\\"Hide for own team\\\"",
                "Death message visibility for team [ops] is now \\\"Never\\\"",
            ],
        );
        assert!(!alice.contains("death.attack"), "{alice}");
    });
}

#[test]
fn the_console_joins_and_leaves_offline_names() {
    two_players()
        .console(10, "team add blue")
        .console(13, "team join blue Zed")
        .console(16, "team join blue Yan")
        .console(19, "team leave Yan")
        .console(22, "team modify blue deathMessageVisibility never")
        .at(25, "alice", Action::Command("team list blue".into()))
        .steps(35)
        .assert(|view| {
            let alice = heard(view, "alice");
            assert_said(&alice, &["Team [blue] has 1 member(s): Zed"]);
        });
}
