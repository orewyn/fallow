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

/// Where each fox stood, from `step` on, as `alice` saw it.
fn foxes_from(view: &View, step: u64) -> Vec<[f64; 3]> {
    let seen = view.entities("alice");
    let after = seen.iter().filter(|s| s.kind == "fox" && s.step >= step);
    after.map(|s| s.at).collect()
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
    arena("creative")
        .console(2, "summon minecraft:chicken 3.5 64 0.5")
        .console(3, "kill @e[type=chicken]")
        .console(4, &format!("{FOX} 6.5 64 0.5 {{Age:0}}"))
        .steps(220)
        .assert(|view| {
            // One of the stacks that the chicken left lies nowhere once the fox has it.
            let seen = view.entities("alice");
            let lie = |step| {
                let there = seen.iter().filter(|s| s.kind == "item" && s.step == step);
                there.count()
            };
            let most = (3..=30).map(lie).max().unwrap_or(0);
            assert!(lie(200) < most, "{seen:?}");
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
            assert!(
                blocks.iter().any(|b| !b.contains("age=3")),
                "{blocks:?} {:?}",
                view.entities("alice")
            );
        });
}

#[test]
fn a_fox_sleeps_by_day_under_a_roof() {
    arena("creative")
        .console(1, "time set noon")
        .console(1, "fill 1 66 -3 7 66 3 minecraft:stone")
        .console(2, &format!("{FOX} 4.5 64 0.5 {{Age:0}}"))
        .steps(600)
        .assert(|view| {
            // One that is awake strolls in this time.
            let seen = foxes_from(view, 40);
            assert!(!seen.is_empty(), "no fox");
            let moved = |w: &[[f64; 3]]| (w[1][0] - w[0][0]).hypot(w[1][2] - w[0][2]) > 0.01;
            assert!(!seen.windows(2).any(moved), "{seen:?}");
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
    // Before there is a cub, so that the tag marks only its parents.
    scenario = scenario.console(55, "tag @e[type=fox] add parent");
    for step in [60, 70, 80] {
        scenario = scenario.at(step, "alice", Action::UseEntity("fox".into()));
    }
    scenario
        // Out of sight: orewyn has no `/kill` of its own.
        .console(400, "tp @e[type=fox,tag=parent] 1000 64 1000")
        .console(430, "gamemode survival alice")
        .console(440, "tp alice @e[type=fox,tag=!parent,limit=1]")
        .steps(460)
        .assert(|view| {
            // Only the cub is left, and it does not run from her. A fox that is afraid is over
            // 5 blocks away by now.
            let seen = foxes_from(view, 440);
            let (Some(first), Some(last)) = (seen.first(), seen.last()) else {
                panic!("no cub: {:?}", view.entities("alice"));
            };
            let far = (last[0] - first[0]).hypot(last[2] - first[2]);
            assert!(far < 5.0, "it ran {far}: {seen:?}");
        });
}
