//! What players see of the commands that operate the instance.

use orewyn::test::prelude::*;

fn said(view: &View, player: &str) -> String {
    format!("{:?}", view.messages(player))
}

fn assert_said(said: &str, messages: &[&str]) {
    for message in messages {
        assert!(said.contains(message), "{message}: {said}");
    }
}

/// Alice, an operator, bob and cat.
fn players() -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .player("bob")
        .player("cat")
        .operator("alice", 4)
}

/// Alice types `lines` from step 10 on, five steps apart.
fn typed(mut scenario: Scenario, lines: &[&str]) -> Scenario {
    for (i, line) in (0..).zip(lines) {
        scenario = scenario.at(10 + i * 5, "alice", Action::Command((*line).into()));
    }
    scenario
}

#[test]
fn operators_are_made_and_unmade_with_vanillas_words() {
    let lines = ["op bob", "op bob", "deop bob", "deop bob"];
    typed(players(), &lines).steps(40).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Made bob a server operator",
                "Nothing changed. The player already is an operator",
                "Made bob no longer a server operator",
                "Nothing changed. The player is not an operator",
            ],
        );
    });
}

#[test]
fn the_whitelist_is_switched_filled_and_listed() {
    let lines = [
        "whitelist on",
        "whitelist on",
        "whitelist add bob",
        "whitelist add bob",
        "whitelist list",
        "whitelist remove bob",
        "whitelist remove bob",
        "whitelist off",
    ];
    typed(players(), &lines).steps(60).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Whitelist is now turned on",
                "Whitelist is already turned on",
                "Added bob to the whitelist",
                "Player is already whitelisted",
                "There are 1 whitelisted player(s): bob",
                "Removed bob from the whitelist",
                "Player is not whitelisted",
                "Whitelist is now turned off",
            ],
        );
    });
}

#[test]
fn players_are_kicked_banned_and_pardoned() {
    let lines = [
        "kick bob be kind",
        "ban cat spam",
        "ban cat",
        "banlist",
        "pardon cat",
        "pardon cat",
        "ban-ip 203.0.113.9",
        "ban-ip 203.0.113.9",
        "banlist ips",
        "pardon-ip 203.0.113.9",
        "pardon-ip 203.0.113.9",
        "ban-ip nowhere",
    ];
    typed(players(), &lines).steps(80).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Kicked bob: be kind",
                "Banned cat: spam",
                "Nothing changed. The player is already banned",
                "There are 1 ban(s):",
                "cat was banned by alice: spam",
                "Unbanned cat",
                "Nothing changed. The player isn't banned",
                "Banned IP 203.0.113.9: Banned by an operator.",
                "Nothing changed. That IP is already banned",
                "203.0.113.9 was banned by alice: Banned by an operator.",
                "Unbanned IP 203.0.113.9",
                "Nothing changed. That IP isn't banned",
                "Invalid IP address or unknown player",
            ],
        );
    });
}

#[test]
fn a_player_who_is_no_operator_runs_none_of_them() {
    players()
        .at(10, "bob", Action::Command("op bob".into()))
        .at(20, "bob", Action::Command("ban alice".into()))
        .steps(30)
        .assert(|view| {
            let said = said(view, "bob");
            assert!(!said.contains("Made bob"), "{said}");
            assert!(!said.contains("Banned alice"), "{said}");
        });
}

#[test]
fn saving_is_switched_and_asked_for_with_vanillas_words() {
    let lines = [
        "save-off",
        "save-off",
        "save-all flush",
        "save-on",
        "save-on",
        "setidletimeout 5",
        "setidletimeout 0",
    ];
    typed(players(), &lines).steps(80).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Automatic saving is now disabled",
                "Saving is already turned off",
                "Saving the game (this may take a moment!)",
                "Saved the game",
                "Automatic saving is now enabled",
                "Saving is already turned on",
                "The player idle timeout is now 5 minute(s)",
                "The player idle timeout is now disabled",
            ],
        );
    });
}

#[test]
fn a_player_who_is_no_operator_cannot_stop_the_instance() {
    players()
        .at(10, "bob", Action::Command("stop".into()))
        .at(15, "alice", Action::Command("stop".into()))
        .steps(30)
        .assert(|view| {
            let bob = said(view, "bob");
            assert!(!bob.contains("Stopping the server"), "{bob}");
            assert_said(&said(view, "alice"), &["Stopping the server"]);
        });
}
