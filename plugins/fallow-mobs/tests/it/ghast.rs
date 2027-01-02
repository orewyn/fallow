//! The ghast: it shoots at a player from afar, and dies of a fireball that they hit back.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// `alice` in survival, looking east at a ghast. It is in a glass cell with a window that is
/// too small for it, so that it stays where she looks.
fn watched_by_a_ghast() -> Scenario {
    watched()
        // It gives the advancement of the ghast.
        .sibling("fallow-advancements")
        .console(1, "gamemode survival alice")
        .console(1, "difficulty easy")
        .console(1, "gamerule spawn_mobs false")
        .console(1, "fill 13 63 -3 19 69 3 minecraft:glass hollow")
        .console(1, "fill 13 65 -1 13 68 1 minecraft:air")
        .at(1, "alice", Action::Look(-90.0, -6.0))
        .console(2, "summon minecraft:ghast 16.5 64 0.5")
}

#[test]
fn a_ghast_shoots_a_fireball_that_explodes_and_sets_fires() {
    // The floor around `alice`, after the first fireball.
    let around = (-1..=1).flat_map(|x| (-1..=1).map(move |z| (x, z)));
    around
        .fold(watched_by_a_ghast(), |scenario, (x, z)| {
            scenario.observe_block(25, "alice", x, 64, z)
        })
        .steps(30)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(seen.iter().any(|s| s.kind == "fireball"), "{seen:?}");
            let blocks = view.blocks("alice");
            assert!(
                blocks.iter().any(|b| b.contains("minecraft:fire[")),
                "{blocks:?}"
            );
        });
}

#[test]
fn a_player_hits_a_fireball_back_and_kills_the_ghast() {
    (3..60)
        .fold(watched_by_a_ghast(), |scenario, step| {
            scenario.at(step, "alice", Action::AttackEntity("fireball".into()))
        })
        .steps(100)
        .assert(|view| {
            let said = view.messages("alice");
            assert!(
                said.iter().any(|l| l.contains("return_to_sender")),
                "{said:?} {:?}",
                view.log()
            );
        });
}

#[test]
fn a_ghast_that_is_turned_off_shoots_nothing() {
    watched_by_a_ghast()
        .without("fallow:mobs/ghast")
        .steps(60)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(!seen.iter().any(|s| s.kind == "fireball"), "{seen:?}");
        });
}
