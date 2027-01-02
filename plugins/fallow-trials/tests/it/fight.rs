//! What a test client sees of a fight.

use orewyn::test::{Scenario, View};

/// The place of the spawner.
const AT: [i32; 3] = [3, 64, 3];
/// A spawner of zombies, with a short rest.
const ZOMBIES: &str = "setblock 3 64 3 minecraft:trial_spawner{target_cooldown_length:300,\
    normal_config:{total_mobs:2f,simultaneous_mobs:2f,ticks_between_spawn:10,spawn_range:2,\
    spawn_potentials:[{data:{entity:{id:\"minecraft:zombie\"}},weight:1}]}}";
/// The steps of a run.
const STEPS: u64 = 240;

/// An arena with the spawner and `players` in survival, who watch it.
fn arena(players: &[&str], spawner: &str) -> Scenario {
    let [x, y, z] = AT;
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .console(1, "time set day")
        .steps(STEPS);
    for name in players {
        scenario = scenario
            .player(name)
            .console(1, &format!("gamemode survival {name}"));
    }
    scenario = scenario.console(2, spawner).watch_entities(players[0]);
    for step in (5..STEPS).step_by(5) {
        scenario = scenario.observe_block(step, players[0], x, y, z);
    }
    scenario
}

/// The most zombies that were there at once.
fn zombies_at_once(view: &View, player: &str) -> usize {
    let seen = view.entities(player);
    let at = |step| {
        seen.iter()
            .filter(move |s| s.step == step && s.kind == "zombie")
    };
    (0..STEPS).map(|step| at(step).count()).max().unwrap_or(0)
}

/// Whether the spawner was ever seen with `property`.
fn shown(view: &View, player: &str, property: &str) -> bool {
    view.blocks(player).iter().any(|b| b.contains(property))
}

#[test]
fn a_beaten_wave_pays_and_rests() {
    // `/kill` is Fallow's; Orewyn keeps `/setblock`, which takes block data.
    let mut scenario = arena(&["Ann"], ZOMBIES)
        .sibling("fallow-commands")
        .without("fallow:commands/setblock");
    for step in (60..120).step_by(10) {
        scenario = scenario.console(step, "kill @e[type=zombie]");
    }
    scenario.assert(|view| {
        assert_eq!(zombies_at_once(view, "Ann"), 2);
        for state in ["active", "ejecting_reward", "cooldown"] {
            let property = format!("trial_spawner_state={state}");
            assert!(shown(view, "Ann", &property), "{:?}", view.blocks("Ann"));
        }
        let rewards = view.entities("Ann").iter().any(|s| s.kind == "item");
        let taken = !view.log().of_kind("collected").is_empty();
        assert!(rewards || taken, "no reward came out");
    });
}

#[test]
fn a_second_player_makes_the_wave_larger() {
    arena(&["Ann", "Bob"], ZOMBIES).assert(|view| {
        assert_eq!(zombies_at_once(view, "Ann"), 3);
    });
}

#[test]
fn bad_omen_turns_vanillas_spawner_ominous() {
    let spawner = "setblock 3 64 3 minecraft:trial_spawner{\
        normal_config:\"minecraft:trial_chamber/melee/zombie/normal\",\
        ominous_config:\"minecraft:trial_chamber/melee/zombie/ominous\"}";
    arena(&["Ann"], spawner)
        // The first item comes 160 ticks after the omen and hovers up to 120.
        .steps(420)
        .console(60, "effect give Ann minecraft:bad_omen 1000")
        .assert(|view| {
            assert!(
                shown(view, "Ann", "ominous=true"),
                "{:?}",
                view.blocks("Ann")
            );
            assert_eq!(zombies_at_once(view, "Ann"), 3);
            // What rains on the fight: potions, arrows and charges.
            let thrown = ["potion", "arrow", "charge"];
            let seen = view.entities("Ann");
            let rained = seen
                .iter()
                .any(|s| thrown.iter().any(|t| s.kind.contains(t)));
            assert!(rained, "nothing rained");
            // The item hovers before it falls.
            let first = |wanted: &dyn Fn(&str) -> bool| {
                seen.iter()
                    .filter(|s| wanted(&s.kind))
                    .map(|s| s.step)
                    .min()
            };
            let hovered = first(&|kind| kind == "ominous_item_spawner");
            let fell = first(&|kind| thrown.iter().any(|t| kind.contains(t)));
            assert!(
                hovered.zip(fell).is_some_and(|(h, f)| h < f),
                "{hovered:?} {fell:?}"
            );
        });
}
