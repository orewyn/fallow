//! What a test client sees of a vault.

use orewyn::test::prelude::*;

/// The place of the vault, in reach of where the players stand.
const AT: [i32; 3] = [2, 64, 2];
/// The steps of a run.
const STEPS: u64 = 420;

/// An arena with a vault and `players` in survival, who each have `keys`.
fn arena(players: &[&str], vault: &str, keys: &str) -> Scenario {
    let [x, y, z] = AT;
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .sibling("fallow-commands")
        .without("fallow:commands/setblock")
        .arena()
        .console(1, "time set day")
        .steps(STEPS);
    for name in players {
        scenario = scenario
            .player(name)
            .console(1, &format!("gamemode survival {name}"))
            .console(2, &format!("give {name} {keys}"));
    }
    scenario = scenario
        .console(3, &format!("setblock {x} {y} {z} {vault}"))
        .watch_entities(players[0]);
    for step in (5..STEPS).step_by(2) {
        scenario = scenario.observe_block(step, players[0], x, y, z);
    }
    scenario
}

/// The click of a player on the vault.
fn click(scenario: Scenario, step: u64, player: &str) -> Scenario {
    let [x, y, z] = AT;
    scenario.at(step, player, Action::Use(x, y, z, Face::Up))
}

/// Whether the vault was seen to unlock between the two steps.
fn unlocked(view: &View, from: u64, to: u64) -> bool {
    view.log()
        .of_kind("block")
        .iter()
        .any(|o| (from..to).contains(&o.step) && o.value.contains("vault_state=unlocking"))
}

#[test]
fn a_key_pays_each_player_once_also_after_a_restart() {
    let [x, y, z] = AT;
    let scenario = arena(&["Ann", "Bob"], "minecraft:vault", "minecraft:trial_key 3")
        .observe_block_entity(45, "Ann", x, y, z);
    let scenario = click(scenario, 50, "Ann");
    // Paid: her second key stays hers.
    let scenario = click(scenario, 200, "Ann").restart_at(220);
    let scenario = click(scenario, 280, "Ann");
    let scenario = click(scenario, 320, "Bob");
    scenario.assert(|view| {
        let shown = view.block_entities("Ann");
        assert!(
            shown.iter().any(|e| e.contains("display_item")),
            "it shows no item: {shown:?}"
        );
        assert!(unlocked(view, 50, 190), "{:?}", view.blocks("Ann"));
        assert!(!unlocked(view, 200, 320), "{:?}", view.blocks("Ann"));
        assert!(unlocked(view, 320, STEPS), "{:?}", view.blocks("Ann"));
        let rewards = view.entities("Ann").iter().any(|s| s.kind == "item");
        let taken = !view.log().of_kind("collected").is_empty();
        assert!(rewards || taken, "no reward came out");
    });
}

#[test]
fn an_ominous_vault_takes_only_the_ominous_key() {
    let vault = "minecraft:vault[ominous=true]{config:{\
        key_item:{id:\"minecraft:ominous_trial_key\",count:1},\
        loot_table:\"minecraft:chests/trial_chambers/reward_ominous\"}}";
    let scenario = arena(&["Ann"], vault, "minecraft:trial_key")
        .console(100, "clear Ann")
        .console(102, "give Ann minecraft:ominous_trial_key");
    let scenario = click(scenario, 60, "Ann");
    let scenario = click(scenario, 130, "Ann");
    scenario.assert(|view| {
        assert!(!unlocked(view, 60, 100), "{:?}", view.blocks("Ann"));
        assert!(unlocked(view, 130, STEPS), "{:?}", view.blocks("Ann"));
    });
}
