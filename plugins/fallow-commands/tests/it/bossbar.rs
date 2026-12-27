//! What a player sees of `/bossbar`.

use orewyn::test::prelude::*;

use crate::commands;

/// What `player` saw, without the colours and hovers of the words.
fn said(view: &View, player: &str) -> String {
    let mut said = commands::said(view, player);
    while let Some((before, after)) = said.split_once('<') {
        let rest = after.split_once('>').map_or("", |(_, rest)| rest);
        said = format!("{before}{rest}");
    }
    said.replace("[white]", "").replace("[dark_red]", "")
}

/// The boss bar packets that `player` saw, as `kind value`.
fn bars(view: &View, player: &str) -> Vec<String> {
    [
        "boss-bar",
        "boss-bar-name",
        "boss-bar-progress",
        "boss-bar-removed",
    ]
    .iter()
    .flat_map(|kind| view.log().of_kind(kind))
    .filter(|o| o.subject == player)
    .map(|o| format!("{} {}", o.kind, o.value))
    .collect()
}

fn typed(mut scenario: Scenario, lines: &[&str]) -> Scenario {
    for (i, line) in (0..).zip(lines) {
        scenario = scenario.at(10 + i * 3, "alice", Action::Command((*line).into()));
    }
    scenario
}

fn two_players() -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .player("bob")
        .operator("alice", 4)
}

#[test]
fn a_boss_bar_is_shown_changed_and_removed_with_vanillas_words() {
    let lines = [
        "bossbar list",
        "bossbar add raid \"Raid\"",
        "bossbar add raid \"Raid\"",
        "bossbar set raid players @a",
        "bossbar set raid players @a",
        "bossbar set raid value 25",
        "bossbar set raid value 25",
        "bossbar set raid color red",
        "bossbar set raid style notched_10",
        "bossbar set raid max 50",
        "bossbar set raid name \"Siege\"",
        "bossbar get raid value",
        "bossbar get raid players",
        "bossbar set raid visible false",
        "bossbar get raid visible",
        "bossbar set raid visible true",
        "bossbar set raid players bob",
        "bossbar list",
        "bossbar remove raid",
        "bossbar get raid max",
    ];
    typed(two_players(), &lines).steps(75).assert(|view| {
        let said = said(view, "alice");
        for message in [
            "There are no custom bossbars active",
            "Created custom bossbar [Raid]",
            "A bossbar already exists with the ID 'minecraft:raid'",
            "now has 2 player(s): ",
            "Those players are already on the bossbar",
            "Custom bossbar [Raid] has changed value to 25",
            "That's already the value of this bossbar",
            "has changed color",
            "has changed style",
            "has changed maximum to 50",
            "Custom bossbar [Siege] has been renamed",
            "Custom bossbar [Siege] has a value of 25",
            "has 2 player(s) currently online: ",
            "is now hidden",
            "is currently hidden",
            "is now visible",
            "now has 1 player(s): bob",
            "There are 1 custom bossbar(s) active: [Siege]",
            "Removed custom bossbar [Siege]",
            "No bossbar exists with the ID 'minecraft:raid'",
        ] {
            assert!(said.contains(message), "{message}: {said}");
        }
        let alice = bars(view, "alice");
        let bob = bars(view, "bob");
        assert!(alice.iter().any(|b| b.contains("Raid 0.00 ")), "{alice:?}");
        assert!(bob.iter().any(|b| b.contains("0.50")), "{bob:?}");
        assert!(bob.iter().any(|b| b.contains("Siege")), "{bob:?}");
        // Hidden, then taken off the bar: gone for alice.
        let gone = |seen: &[String]| seen.iter().filter(|b| b.contains("removed")).count();
        assert_eq!(gone(&alice), 2, "{alice:?}");
        assert_eq!(gone(&bob), 2, "{bob:?}");
    });
}

#[test]
fn boss_bars_are_kept_on_the_world_and_answer_the_console() {
    let scenario = two_players()
        .console(2, "bossbar add fallow:wave \"Wave\"")
        .console(3, "bossbar set fallow:wave players @a");
    // The new copy of the plugin has only what the world kept.
    typed(scenario, &["bossbar set fallow:wave value 10"])
        .reload_at(6)
        .steps(15)
        .assert(|view| {
            let said = said(view, "alice");
            let message = "Custom bossbar [Wave] has changed value to 10";
            assert!(said.contains(message), "{message}: {said}");
            let bob = bars(view, "bob");
            assert!(bob.iter().any(|b| b.contains("0.10")), "{bob:?}");
        });
}
