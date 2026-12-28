//! What a player sees of the pandas of a world that names `fallow:mobs`.

use orewyn::test::prelude::*;

const PANDA: &str = "summon minecraft:panda";

/// `alice` on the arena, in creative mode.
fn arena() -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .mobs("fallow:mobs")
        .player("alice")
        .watch_entities("alice")
        .console(1, "gamemode creative alice")
}

/// Has the console tell `alice` `word` at `step` if a panda has the data `data`.
fn ask(scenario: Scenario, step: u64, data: &str, word: &str) -> Scenario {
    let line =
        format!("execute as @e[type=panda] if data entity @s {data} run tellraw alice \"{word}\"");
    scenario.console(step, &line)
}

fn told(view: &View, word: &str) -> bool {
    view.messages("alice").iter().any(|m| m.contains(word))
}

#[test]
fn a_panda_has_genes_and_eats_the_bamboo_that_it_finds() {
    let scenario = arena()
        .console(2, &format!("{PANDA} 6.5 64 0.5 {{Age:0}}"))
        .console(
            40,
            "summon minecraft:item 4.5 64 0.5 {Item:{id:\"minecraft:bamboo\",count:1}}",
        );
    let scenario = ask(scenario, 30, "MainGene", "genes");
    let scenario = ask(scenario, 120, "equipment.mainhand", "carried");
    ask(scenario, 600, "equipment.mainhand", "kept")
        .steps(620)
        .assert(|view| {
            let messages = view.messages("alice");
            assert!(told(view, "genes"), "{messages:?}");
            assert!(told(view, "carried"), "{messages:?}");
            assert!(!told(view, "kept"), "{messages:?}");
        });
}

/// Two pandas that `alice` feeds bamboo, after `setup`.
fn fed(setup: &str) -> Scenario {
    let mut scenario = arena()
        .console(1, "setblock 3 63 3 minecraft:grass_block")
        .console(1, setup)
        .console(2, "give alice minecraft:bamboo 64")
        .console(3, &format!("{PANDA} 2.5 64 0.5 {{Age:0}}"));
    for step in [20, 30] {
        scenario = scenario.at(step, "alice", Action::UseEntity("panda".into()));
    }
    scenario = scenario.console(40, &format!("{PANDA} 1.5 64 0.5 {{Age:0}}"));
    for step in [50, 60] {
        scenario = scenario.at(step, "alice", Action::UseEntity("panda".into()));
    }
    scenario
}

fn pandas(view: &View) -> usize {
    let seen = view.entities("alice");
    seen.iter().filter(|s| s.kind == "panda").count()
}

#[test]
fn pandas_breed_with_bamboo_near() {
    fed("setblock 3 64 3 minecraft:bamboo")
        .steps(400)
        .assert(|view| assert_eq!(pandas(view), 3, "{:?}", view.entities("alice")));
}

#[test]
fn pandas_do_not_breed_without_bamboo() {
    fed("setblock 3 64 3 minecraft:air")
        .steps(400)
        .assert(|view| assert_eq!(pandas(view), 2, "{:?}", view.entities("alice")));
}
