//! What a player sees of the witches of a world that names `fallow:mobs`.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// The arena at midnight with `alice`, an operator in survival.
fn night() -> Scenario {
    watched()
        .operator("alice", 2)
        .console(1, "gamemode survival alice")
        .console(1, "difficulty hard")
        .console(1, "time set midnight")
        .console(1, "gamerule spawn_mobs false")
}

/// `alice` clears `effect` of herself at `step`, which says whether she had it.
fn clears(scenario: Scenario, step: u64, effect: &str) -> Scenario {
    let line = format!("effect clear alice minecraft:{effect}");
    scenario.at(step, "alice", Action::Command(line))
}

fn removed(said: &[&str]) -> usize {
    let had = |m: &&&str| m.starts_with("Removed effect");
    said.iter().filter(had).count()
}

#[test]
fn a_witch_throws_slowness_at_a_far_player_and_poison_at_a_near_one() {
    for (at, effect) in [("9.5", "slowness"), ("5.5", "poison")] {
        let scenario = night().console(2, &format!("summon minecraft:witch {at} 64 0.5"));
        clears(scenario, 60, effect).steps(65).assert(|view| {
            let said = view.messages("alice");
            let seen = view.entities("alice");
            assert_eq!(removed(&said), 1, "{effect} {said:?} {seen:?}");
        });
    }
}

#[test]
fn a_witch_kills_a_player_with_its_potions() {
    night()
        .console(2, "summon minecraft:witch 5.5 64 0.5")
        .steps(900)
        .assert(|view| {
            let said = view.messages("alice");
            let killed = said.iter().any(|l| l.contains("death.attack."));
            assert!(killed, "{said:?} {:?}", view.entities("alice"));
        });
}

/// A witch six blocks from `alice`, who is in creative and can read its data.
fn idle(summon: &str) -> Scenario {
    night()
        .sibling("fallow-commands")
        .console(2, "gamemode creative alice")
        .console(3, &format!("summon minecraft:witch 6.5 64 0.5 {summon}"))
}

/// `alice` reads `path` of the witch at `step`.
fn reads(scenario: Scenario, step: u64, path: &str) -> Scenario {
    let line = format!("data get entity @e[type=witch,limit=1] {path}");
    scenario.at(step, "alice", Action::Command(line))
}

#[test]
fn a_witch_drinks_what_it_needs() {
    for (first, effect) in [
        ("fill 5 64 -1 7 66 1 minecraft:water", "water_breathing"),
        (
            "data merge entity @e[type=witch,limit=1] {Fire:2000s}",
            "fire_resistance",
        ),
    ] {
        reads(idle("").console(4, first), 100, "active_effects")
            .steps(105)
            .assert(|view| {
                let said = view.messages("alice");
                let drank = said.iter().any(|l| l.contains(effect));
                assert!(drank, "{effect} {said:?}");
            });
    }
}

#[test]
fn a_hurt_witch_drinks_healing() {
    reads(idle("{Health:10f}"), 400, "Health")
        .steps(405)
        .assert(|view| {
            let said = view.messages("alice");
            let healed = said
                .iter()
                .any(|l| l.contains("entity data") && !l.contains("10.0f"));
            assert!(healed, "{said:?}");
        });
}

#[test]
fn a_killed_witch_drops_its_loot() {
    idle("")
        .console(20, "kill @e[type=witch]")
        .steps(60)
        .assert(|view| {
            let seen = view.entities("alice");
            let said = view.messages("alice");
            assert!(seen.iter().any(|s| s.kind == "item"), "{said:?}");
        });
}

#[test]
fn a_witch_that_is_turned_off_throws_nothing() {
    night()
        .without("fallow:mobs/witch")
        .console(2, "summon minecraft:witch 5.5 64 0.5")
        .steps(200)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(!seen.is_empty(), "no witch was seen");
            assert!(!seen.iter().any(|s| s.kind == "splash_potion"), "{seen:?}");
        });
}
