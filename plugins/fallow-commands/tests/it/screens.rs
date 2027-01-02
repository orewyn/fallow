//! What a player reads of `/title`, `/recipe`, `/dialog` and `/test`.

use crate::commands::{alice, assert_said, said, two_players, typed};

#[test]
fn titles_answer_with_vanillas_words() {
    let lines = [
        "title alice title \"Big\"",
        "title alice subtitle \"below\"",
        "title alice actionbar \"here\"",
        "title alice times 1s 2s 10",
        "title alice clear",
        "title @a reset",
    ];
    typed(two_players(), 5, &lines).steps(50).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Showing new title for alice",
                "Showing new subtitle for alice",
                "Showing new actionbar title for alice",
                "Changed title display times for alice",
                "Cleared titles for alice",
                "Reset title options for 2 players",
            ],
        );
    });
}

#[test]
fn recipes_are_given_and_taken_once() {
    let pack = alice().data_pack(
        "data/acme/recipe/gold.json",
        r#"{"type":"minecraft:crafting_shapeless","ingredients":["minecraft:dirt"],
            "result":{"id":"minecraft:gold_ingot"}}"#,
    );
    let lines = [
        "recipe give alice acme:gold",
        "recipe give alice acme:gold",
        "recipe take alice acme:gold",
        "recipe take alice acme:gold",
        "recipe give alice acme:none",
    ];
    typed(pack, 5, &lines).steps(45).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Unlocked 1 recipe(s) for alice",
                "No new recipes were learned",
                "Took 1 recipe(s) from alice",
                "No recipes could be forgotten",
                "Unknown recipe 'acme:none'",
            ],
        );
    });
}

#[test]
fn dialogs_are_shown_and_cleared() {
    let lines = [
        "dialog show alice minecraft:server_links",
        "dialog clear alice",
        "dialog show alice nothing_at_all",
    ];
    typed(alice(), 5, &lines).steps(30).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Displayed dialog to alice",
                "Cleared dialog for alice",
                "Unknown dialog `nothing_at_all`",
            ],
        );
    });
}

#[test]
fn tests_that_are_not_there_are_said_so() {
    let lines = [
        "test runclosest",
        "test resetclosest",
        "test clearall 16",
        "test run acme:none",
    ];
    typed(alice(), 5, &lines).steps(35).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "No tests found",
                "Could not find any tests to reset",
                "Could not find any tests to clear",
                "Test acme:none could not be found",
            ],
        );
    });
}

#[test]
fn a_test_of_a_data_pack_runs_and_is_reset_and_cleared() {
    let pack = alice().data_pack(
        "data/acme/test_instance/empty.json",
        r#"{"type":"minecraft:block_based","environment":"minecraft:default",
            "structure":"minecraft:empty","max_ticks":20}"#,
    );
    let lines = [
        "test run acme:empty",
        "test runclosest",
        "test resetclosest",
        "test clearall",
    ];
    typed(pack, 10, &lines).steps(60).assert(|view| {
        let said = said(view, "alice");
        assert_eq!(said.matches("Running 1 test(s)...").count(), 2, "{said}");
        assert_said(&said, &["Reset 1 structure(s)", "Cleared 1 structure(s)"]);
    });
}
