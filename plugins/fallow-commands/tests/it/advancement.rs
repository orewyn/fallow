//! What a player sees of `/advancement`.

use crate::commands::{assert_said, said, two_players, typed};

#[test]
fn advancement_grants_and_revokes_with_vanillas_words() {
    let lines = [
        "advancement grant bob only minecraft:story/mine_stone",
        "advancement grant bob only story/mine_stone",
        "advancement grant bob until minecraft:story/upgrade_tools",
        "advancement revoke bob from minecraft:story/root",
        "advancement revoke bob from minecraft:story/root",
        "advancement grant @a only minecraft:story/root crafting_table",
        "advancement revoke bob only minecraft:story/root crafting_table",
        "advancement revoke bob only minecraft:story/root crafting_table",
        "advancement grant bob only minecraft:story/root nothing",
        "advancement grant bob only minecraft:story/nothing",
        "advancement grant bob through minecraft:story/lava_bucket",
        "advancement grant bob everything",
        "advancement revoke bob everything",
    ];
    // The console and RCON run a command the same way, with no player behind it.
    // Orewyn has no advancements of its own.
    let players = two_players().sibling("fallow-advancements");
    let scenario = typed(players, 20, &lines)
        .console(290, "advancement grant alice only minecraft:story/root");
    scenario.steps(310).assert(|view| {
        let said = said(view, "alice");
        assert_said(
            &said,
            &[
                "Granted the advancement ",
                "advancements.story.mine_stone.title",
                "Couldn't grant advancement ",
                " to bob as they already have it",
                "advancements to bob",
                "Revoked ",
                "advancements from bob",
                "as they don't have them",
                "Granted criterion 'crafting_table' of advancement ",
                " to 2 players",
                "Revoked criterion 'crafting_table' of advancement ",
                "Couldn't revoke criterion 'crafting_table' of advancement ",
                "does not contain the criterion 'nothing'",
                "Unknown advancement 'minecraft:story/nothing'",
            ],
        );
        let seen: Vec<String> = view
            .log()
            .of_kind("advancements")
            .into_iter()
            .filter(|o| o.subject == "bob")
            .map(|o| o.value.clone())
            .collect();
        // What bob's client is told it has.
        assert!(
            seen.iter()
                .any(|s| s.contains("minecraft:story/mine_stone")),
            "{seen:?}"
        );
    });
}
