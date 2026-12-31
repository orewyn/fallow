//! What a player sees of the monster spawners that `fallow:mobs/spawners` runs, in place of
//! Orewyn's. A step is three ticks.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// The arena at noon, in which only spawners make mobs.
fn arena() -> Scenario {
    watched()
        .without("vanilla:spawners")
        .console(1, "gamerule spawn_mobs false")
        .console(1, "gamerule advance_time false")
        .console(1, "time set noon")
}

/// A spawner of `kind` at `x`, 64, 0, which spawns each second, with `more` settings.
fn spawner(x: i32, kind: &str, more: &str) -> String {
    format!(
        "setblock {x} 64 0 spawner{{SpawnData:{{entity:{{id:\"minecraft:{kind}\"}}}},\
         Delay:10,MinSpawnDelay:20,MaxSpawnDelay:20{more}}}"
    )
}

/// The steps at which alice saw a mob of `kind`.
fn seen(view: &View, kind: &str) -> Vec<u64> {
    let all = view.entities("alice").into_iter();
    all.filter(|s| s.kind == kind).map(|s| s.step).collect()
}

#[test]
fn a_spawner_spawns_around_itself_up_to_its_limit() {
    arena()
        .console(2, &spawner(4, "silverfish", ",MaxNearbyEntities:3"))
        .steps(120)
        .assert(|view| {
            let last = view.entities("alice");
            let last: Vec<_> = last.iter().filter(|s| s.step == 120).collect();
            assert_eq!(last.len(), 3, "{last:?}");
            let near = |s: &&Sighting| (s.at[0] - 4.5).abs() <= 4.0 && s.at[2].abs() <= 4.5;
            assert!(last.iter().all(near), "{last:?}");
        });
}

#[test]
fn a_spawner_rests_until_a_player_is_in_its_range() {
    arena()
        .console(2, &spawner(10, "silverfish", ",RequiredPlayerRange:4"))
        .console(30, "tp alice 8.5 64 0.5")
        .steps(60)
        .assert(|view| {
            let steps = seen(view, "silverfish");
            assert!(steps.first().is_some_and(|&s| s >= 30), "{steps:?}");
        });
}

#[test]
fn the_game_rule_stops_spawners() {
    arena()
        .console(1, "gamerule spawner_blocks_work false")
        .console(2, &spawner(4, "silverfish", ""))
        .console(30, "gamerule spawner_blocks_work true")
        .steps(60)
        .assert(|view| {
            let steps = seen(view, "silverfish");
            assert!(steps.first().is_some_and(|&s| s >= 30), "{steps:?}");
        });
}

#[test]
fn a_spawned_monster_needs_the_dark() {
    arena()
        .console(2, &spawner(4, "zombie", ""))
        .console(30, "time set midnight")
        .steps(60)
        .assert(|view| {
            let steps = seen(view, "zombie");
            assert!(steps.first().is_some_and(|&s| s >= 30), "{steps:?}");
        });
}

#[test]
fn the_light_rules_of_the_spawn_data_take_the_place_of_those_of_the_type() {
    arena()
        .console(
            2,
            "setblock 4 64 0 spawner{SpawnData:{entity:{id:\"minecraft:zombie\"},\
             custom_spawn_rules:{}},Delay:10}",
        )
        .steps(30)
        .assert(|view| assert!(!seen(view, "zombie").is_empty()));
}

/// Without `SpawnData`, a spawner draws one of its potentials and saves it.
#[test]
fn a_spawner_draws_from_its_potentials() {
    arena()
        .console(
            2,
            "setblock 4 64 0 spawner{SpawnPotentials:[{weight:1,data:{entity:\
             {id:\"minecraft:silverfish\"}}}],Delay:10}",
        )
        .observe_block_entity(30, "alice", 4, 64, 0)
        .steps(35)
        .assert(|view| {
            assert!(!seen(view, "silverfish").is_empty());
            let entity = view.block_entities("alice");
            let saved = |e: &&str| e.contains("SpawnData") && e.contains("silverfish");
            assert!(entity.iter().any(saved), "{entity:?}");
        });
}

#[test]
fn a_slime_spawner_needs_no_slime_chunk() {
    arena()
        .console(2, &spawner(4, "slime", ""))
        .steps(30)
        .assert(|view| assert!(!seen(view, "slime").is_empty()));
}
