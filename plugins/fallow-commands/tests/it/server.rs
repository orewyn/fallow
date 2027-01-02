//! What a player sees of `/help` and `/transfer`.

use orewyn::test::prelude::*;

use crate::commands::{alice, assert_said, said, two_players, typed};

#[test]
fn help_lists_the_ways_of_the_commands_that_the_sender_can_run() {
    let lines = ["help weather rain", "help tp", "help nothing"];
    typed(alice(), 10, &lines).steps(50).assert(|view| {
        let said = said(view, "alice");
        assert_said(
            &said,
            &["/weather rain", "/tp <location>", "Unknown command"],
        );
        assert!(!said.contains("/weather thunder"), "{said}");
    });
}

#[test]
fn help_leaves_out_what_the_sender_may_not_run() {
    two_players()
        .at(10, "bob", Action::Command("help".into()))
        .steps(30)
        .assert(|view| {
            let said = said(view, "bob");
            assert_said(&said, &["/help", "/me <action>"]);
            assert!(!said.contains("/weather"), "{said}");
            assert!(!said.contains("/transfer"), "{said}");
        });
}

#[test]
fn a_transfer_says_where_the_players_go() {
    let lines = ["transfer example.org 25000 bob"];
    typed(two_players(), 5, &lines).steps(30).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &["Transferring bob to example.org:25000"],
        );
    });
}

#[test]
fn the_players_online_are_listed_with_vanillas_words() {
    let lines = ["list", "list uuids"];
    typed(two_players(), 5, &lines).steps(30).assert(|view| {
        let said = said(view, "alice");
        assert_said(
            &said,
            &[
                "There are 2 of a max of 20 players online: alice, bob",
                "players online: alice (",
            ],
        );
    });
}
