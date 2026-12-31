//! What a player sees of `/spreadplayers`.

use orewyn::test::prelude::*;

use crate::commands::{assert_said, said, two_players, typed};

/// The blocks where the teleports put `who`.
fn landed(view: &View, who: &str) -> Vec<String> {
    view.log()
        .of_kind("teleport")
        .into_iter()
        .filter(|o| o.subject == who)
        .map(|o| o.value.clone())
        .collect()
}

#[test]
fn spreadplayers_keeps_teams_together_and_answers_with_vanillas_words() {
    let lines = [
        "spreadplayers 0 0 3 20 false @a",
        "team add reds",
        "team join reds @a",
        "spreadplayers 0 0 3 20 true @a",
        "summon armor_stand 0.5 64 0.5",
        "spreadplayers 0 0 3 20 false @e[type=armor_stand]",
        "spreadplayers 0 0 50 1 false @a",
        "spreadplayers 0 0 3 20 under -100 false @a",
        "spreadplayers 0 0 3 20 under 10 false @a",
    ];
    typed(two_players(), 10, &lines).steps(130).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Spread 2 entity/entities around 0.5, 0.5 with an average distance of ",
                "Spread 1 team(s) around 0.5, 0.5 with an average distance of ",
                "Spread 1 entity/entities around 0.5, 0.5 with an average distance of 0.00 block(s) apart",
                "Could not spread 2 entity/entities around 0.5, 0.5 (too many entities for space - try using spread of at most ",
                "Invalid maxHeight '-100'; expected higher than world minimum -64",
                // Nothing of the arena is below y 10.
                "try using spread of at most ",
            ],
        );
        let (alice, bob) = (landed(view, "alice"), landed(view, "bob"));
        assert_eq!(alice.len(), 2, "{alice:?} {bob:?}");
        assert_eq!(alice[1], bob[1], "a team lands together");
        assert_ne!(alice[0], bob[0], "{alice:?} {bob:?}");
    });
}

#[test]
fn spreadplayers_waits_for_chunks_that_are_not_loaded() {
    let lines = ["spreadplayers 3000 3000 2 8 false @a"];
    typed(two_players(), 1, &lines).steps(110).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &["Spread 2 entity/entities around 3000.5, 3000.5"],
        );
    });
}

/// Nothing of the arena is below y 10, so every pass draws new columns. Reading them all in one
/// tick passes the hang deadline.
#[test]
fn spreadplayers_reads_a_wide_area_over_several_ticks() {
    let lines = ["spreadplayers 0 0 3 100 under 10 false @a"];
    typed(two_players(), 1, &lines).steps(130).assert(|view| {
        assert_said(&said(view, "alice"), &["try using spread of at most "]);
    });
}
