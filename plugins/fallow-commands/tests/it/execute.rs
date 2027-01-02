//! `/execute`: its steps, its conditions and what it answers.

use crate::commands::{alice, assert_said, said, two_players, typed};

#[test]
fn execute_changes_who_and_where_a_command_runs() {
    let lines = [
        "execute as @a run say hi",
        "execute at alice positioned ~ ~3 ~ run setblock ~ ~ ~ stone",
        "execute at alice if block ~ ~3 ~ stone",
        "execute at alice unless block ~ ~3 ~ #minecraft:logs",
        "execute positioned 0 70 0 align xyz anchored eyes facing 0 70 5 run say faced",
        "execute at alice facing entity bob eyes rotated as bob run say turned",
        "execute as bob at @s positioned as @s run execute as @s run say again",
        "execute in minecraft:overworld if dimension overworld run say here",
        "execute in minecraft:the_end run say nowhere",
    ];
    typed(two_players(), 5, &lines).steps(80).assert(|view| {
        let said = said(view, "alice");
        assert_said(
            &said,
            &[
                "[alice] hi",
                "[bob] hi",
                "Test passed",
                "[alice] faced",
                "[alice] turned",
                "[bob] again",
                "[alice] here",
                "Unknown dimension 'minecraft:the_end'",
            ],
        );
        assert!(!said.contains("nowhere"), "{said}");
    });
}

#[test]
fn execute_answers_its_conditions_with_vanillas_words() {
    let lines = [
        "execute if entity @e[type=pig]",
        "execute unless entity @e[type=pig]",
        "summon pig 0 80 0",
        "execute if entity @e[type=pig]",
        "execute at alice if loaded ~ ~ ~",
        "execute at alice if blocks ~ ~ ~ ~1 ~1 ~1 ~ ~ ~ all",
        "execute as @e[type=cow] run say nobody",
    ];
    typed(alice(), 5, &lines).steps(70).assert(|view| {
        let said = said(view, "alice");
        assert_said(
            &said,
            &[
                "Test failed",
                "Test passed",
                "Test passed. Count: 1",
                "Test passed. Count: 8",
            ],
        );
        assert!(!said.contains("nobody"), "{said}");
    });
}

#[test]
fn execute_works_with_functions() {
    let pack = [
        ("yes", "return 1"),
        ("no", "say ran"),
        ("fan", "execute as @a run say fanned\nsay after"),
        (
            "count",
            "return run execute if entity @e[type=pig]\nsay not",
        ),
    ];
    let scenario = pack.iter().fold(alice(), |scenario, (name, text)| {
        scenario.data_pack(&format!("data/t/function/{name}.mcfunction"), *text)
    });
    let lines = [
        "execute if function t:yes run say yes",
        "execute if function t:no run say no",
        "function t:fan",
        "function t:count",
    ];
    typed(scenario, 10, &lines).steps(70).assert(|view| {
        let said = said(view, "alice");
        assert_said(
            &said,
            &[
                "[alice] yes",
                "[alice] ran",
                "[alice] fanned",
                "[alice] after",
                "Function t:count returned 0",
            ],
        );
        assert!(!said.contains("[alice] no\""), "{said}");
        assert!(!said.contains("[alice] not"), "{said}");
    });
}
