//! What a player sees of the foxes of a world that names `fallow:mobs`.

use orewyn::test::prelude::*;

/// A fox that spawns with nothing in its mouth.
const FOX: &str = "summon minecraft:fox";

/// `alice` on the arena, in `mode`.
fn arena(mode: &str) -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .mobs("fallow:mobs")
        .player("alice")
        .watch_entities("alice")
        .console(1, &format!("gamemode {mode} alice"))
}

/// Has the console tell `alice` `word` at `step` if a fox has the data `data`.
fn ask(scenario: Scenario, step: u64, data: &str, word: &str) -> Scenario {
    let line =
        format!("execute as @e[type=fox] if data entity @s {data} run tellraw alice \"{word}\"");
    scenario.console(step, &line)
}

fn told(view: &View, word: &str) -> bool {
    view.messages("alice").iter().any(|m| m.contains(word))
}

#[test]
fn a_fox_flees_from_a_player_who_does_not_sneak() {
    arena("survival")
        .console(2, &format!("{FOX} 4.5 64 0.5 {{Age:0}}"))
        .steps(200)
        .assert(|view| {
            let seen = view.entities("alice");
            let away = |s: &Sighting| s.kind == "fox" && s.at[0].hypot(s.at[2]) > 9.0;
            assert!(seen.iter().any(away), "{seen:?}");
        });
}

#[test]
fn a_fox_pounces_on_a_chicken() {
    arena("creative")
        .console(2, &format!("{FOX} 8.5 64 0.5 {{Age:0}}"))
        .console(2, "summon minecraft:chicken 4.5 64 0.5")
        .steps(300)
        .assert(|view| {
            let seen = view.entities("alice");
            // What a dead chicken leaves.
            assert!(seen.iter().any(|s| s.kind == "item"), "{seen:?}");
        });
}

#[test]
fn a_fox_picks_up_an_item_and_carries_it() {
    let scenario = arena("creative")
        .console(2, &format!("{FOX} 6.5 64 0.5 {{Age:0}}"))
        .console(
            3,
            "summon minecraft:item 3.5 64 0.5 {Item:{id:\"minecraft:emerald\",count:1}}",
        );
    ask(scenario, 200, "equipment.mainhand", "carried")
        .steps(220)
        .assert(|view| {
            assert!(told(view, "carried"), "{:?}", view.messages("alice"));
        });
}

#[test]
fn a_fox_eats_the_berries_of_a_bush() {
    arena("creative")
        .console(1, "setblock 4 63 0 minecraft:grass_block")
        .console(1, "setblock 4 64 0 minecraft:sweet_berry_bush[age=3]")
        .console(2, &format!("{FOX} 7.5 64 0.5 {{Age:0}}"))
        .observe_block(300, "alice", 4, 64, 0)
        .steps(320)
        .assert(|view| {
            let blocks = view.blocks("alice");
            assert!(blocks.iter().any(|b| !b.contains("age=3")), "{blocks:?}");
        });
}

#[test]
fn a_fox_sleeps_by_day_under_a_roof() {
    let scenario = arena("creative")
        .console(1, "time set noon")
        .console(1, "fill 1 66 -3 7 66 3 minecraft:stone")
        .console(2, &format!("{FOX} 4.5 64 0.5 {{Age:0}}"));
    ask(scenario, 100, "{Sleeping:1b}", "asleep")
        .steps(120)
        .assert(|view| {
            assert!(told(view, "asleep"), "{:?}", view.entities("alice"));
        });
}

#[test]
fn a_cub_trusts_the_player_who_bred_its_parents() {
    let mut scenario = arena("creative")
        .console(2, "give alice minecraft:sweet_berries 64")
        .console(3, &format!("{FOX} 2.5 64 0.5 {{Age:0}}"));
    for step in [20, 30, 40] {
        scenario = scenario.at(step, "alice", Action::UseEntity("fox".into()));
    }
    scenario = scenario.console(50, &format!("{FOX} 1.5 64 0.5 {{Age:0}}"));
    for step in [60, 70, 80] {
        scenario = scenario.at(step, "alice", Action::UseEntity("fox".into()));
    }
    ask(scenario, 400, "Trusted", "trusted")
        .steps(420)
        .assert(|view| {
            assert!(told(view, "trusted"), "{:?}", view.entities("alice"));
        });
}
