//! What a player sees of the monsters of a world that names `fallow:mobs`.

use orewyn::test::prelude::*;

use crate::instance::{appear_by_themselves, watched};

/// The arena at midnight with `alice` in survival.
fn night(difficulty: &str) -> Scenario {
    watched()
        .console(1, "gamemode survival alice")
        .console(1, &format!("difficulty {difficulty}"))
        .console(1, "time set midnight")
        .console(1, "gamerule spawn_mobs false")
}

/// Whether `alice` died of the message `key` with a mob of the name `by`.
fn killed(said: &[&str], key: &str, by: &str) -> bool {
    let line = format!("{key}(alice,{by})");
    said.iter().any(|l| l.contains(&line))
}

#[test]
fn a_zombie_sees_a_player_and_bites_them_to_death() {
    night("hard")
        .console(2, "summon minecraft:zombie 8.5 64 0.5 {IsBaby:0b}")
        .steps(500)
        .assert(|view| {
            let said = view.messages("alice");
            let seen = view.entities("alice");
            assert!(
                killed(&said, "death.attack.mob", "Zombie"),
                "{said:?} {seen:?}"
            );
        });
}

#[test]
fn a_zombie_does_not_see_a_player_behind_a_wall() {
    night("hard")
        .console(1, "fill 4 64 -8 4 67 8 minecraft:stone")
        .console(2, "summon minecraft:zombie 8.5 64 0.5 {IsBaby:0b}")
        .steps(200)
        .assert(|view| {
            let said = view.messages("alice");
            assert!(!killed(&said, "death.attack.mob", "Zombie"), "{said:?}");
        });
}

/// A creeper on a slab in a cell two blocks from `alice`, with `low` at the height of her feet
/// and `high` at that of her eyes between them. Its eyes are a little above hers.
fn peeking(low: &str, high: &str) -> Scenario {
    night("hard")
        .console(1, &format!("fill 1 64 -1 1 64 1 minecraft:{low}"))
        .console(1, &format!("fill 1 65 -1 1 65 1 minecraft:{high}"))
        .console(1, "fill 3 64 -1 3 66 1 minecraft:stone")
        .console(1, "fill 2 64 -1 2 66 -1 minecraft:stone")
        .console(1, "fill 2 64 1 2 66 1 minecraft:stone")
        .console(1, "setblock 2 64 0 minecraft:stone_slab")
        .console(2, "summon minecraft:creeper 2.5 64.5 0.5")
        .steps(100)
}

/// Whether the creeper is still there at the end: one that sees its player blows up.
fn waits(seen: &[Sighting]) -> bool {
    seen.iter().any(|s| s.step == 100 && s.kind == "creeper")
}

#[test]
fn a_creeper_sees_over_a_slab_a_fence_and_a_wall_that_end_below_its_eyes() {
    for (low, high) in [
        ("stone", "stone_slab"),
        ("oak_fence", "air"),
        ("cobblestone_wall", "air"),
    ] {
        peeking(low, high).assert(|view| {
            let seen = view.entities("alice");
            assert!(!waits(&seen), "{low} {high} {seen:?}");
        });
    }
}

#[test]
fn a_creeper_sees_through_no_fence_and_no_wall_before_its_eyes() {
    for high in ["oak_fence", "cobblestone_wall"] {
        peeking("stone", high).assert(|view| {
            let seen = view.entities("alice");
            assert!(waits(&seen), "{high} {seen:?}");
        });
    }
}

#[test]
fn a_door_breaker_of_a_hard_world_breaks_the_door_to_the_player() {
    night("hard")
        // A wall with a window at the eyes, too low to pass, and a door, in a closed room.
        .console(1, "fill -8 64 3 8 64 3 minecraft:stone")
        .console(1, "fill -8 66 3 8 67 3 minecraft:stone")
        .console(
            1,
            "setblock 0 64 3 minecraft:oak_door[half=lower,facing=north]",
        )
        .console(
            1,
            "setblock 0 65 3 minecraft:oak_door[half=upper,facing=north]",
        )
        .console(1, "fill -8 64 4 -8 67 8 minecraft:stone")
        .console(1, "fill 8 64 4 8 67 8 minecraft:stone")
        .console(1, "fill -8 64 9 8 67 9 minecraft:stone")
        .console(
            2,
            "summon minecraft:zombie 0.5 64 6.5 {CanBreakDoors:1b,IsBaby:0b}",
        )
        .steps(900)
        .assert(|view| {
            let said = view.messages("alice");
            let seen = view.entities("alice");
            assert!(
                killed(&said, "death.attack.mob", "Zombie"),
                "{said:?} {seen:?}"
            );
        });
}

#[test]
fn a_creeper_walks_up_to_a_player_and_blows_up() {
    night("hard")
        .console(2, "summon minecraft:creeper 6.5 64 0.5")
        .steps(200)
        .assert(|view| {
            let said = view.messages("alice");
            let seen = view.entities("alice");
            let blown = killed(&said, "death.attack.explosion.player", "Creeper");
            assert!(blown, "{said:?} {seen:?}");
        });
}

#[test]
fn a_big_slime_jumps_at_a_player_and_hurts_them_to_death() {
    night("hard")
        .console(2, "summon minecraft:slime 6.5 64 0.5 {Size:3}")
        .steps(900)
        .assert(|view| {
            let said = view.messages("alice");
            let seen = view.entities("alice");
            assert!(
                killed(&said, "death.attack.mob", "Slime"),
                "{said:?} {seen:?}"
            );
        });
}

#[test]
fn a_zombie_that_is_turned_off_stands_still() {
    night("hard")
        .without("fallow:mobs/zombie")
        .console(2, "summon minecraft:zombie 8.5 64 0.5 {IsBaby:0b}")
        .steps(100)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(!seen.is_empty(), "no zombie was seen");
            let still = |s: &Sighting| (s.at[0] - 8.5).abs() < 0.1 && (s.at[2] - 0.5).abs() < 0.1;
            assert!(seen.iter().all(still), "{seen:?}");
        });
}

#[test]
fn a_spawner_brings_zombies_that_hunt() {
    night("hard")
        .console(
            2,
            "setblock 8 64 0 minecraft:spawner{SpawnData:{entity:{id:\"minecraft:zombie\"}},\
             Delay:10}",
        )
        .steps(600)
        .assert(|view| {
            let said = view.messages("alice");
            let seen = view.entities("alice");
            assert!(
                killed(&said, "death.attack.mob", "Zombie"),
                "{said:?} {seen:?}"
            );
        });
}

#[test]
fn zombies_and_creepers_appear_in_the_dark() {
    appear_by_themselves(3, ["zombie", "creeper"], &["time set midnight"]);
}

#[test]
fn a_husk_bites_a_player_and_gives_them_hunger() {
    night("hard")
        .operator("alice", 2)
        // Alice lives through the bites.
        .console(1, "effect give alice minecraft:resistance infinite 3")
        .console(2, "summon minecraft:husk 3.5 64 0.5 {IsBaby:0b}")
        .at(
            100,
            "alice",
            Action::Command("effect clear alice minecraft:hunger".into()),
        )
        .steps(105)
        .assert(|view| {
            let said = view.messages("alice");
            let had = said.iter().any(|m| m.starts_with("Removed effect"));
            assert!(had, "{said:?}");
        });
}
