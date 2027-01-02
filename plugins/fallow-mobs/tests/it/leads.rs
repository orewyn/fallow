//! What a player leads, passed on to a mob or a boat, and what a happy ghast carries, in a
//! world that names `fallow:mobs`.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// `alice` in survival leads the mob or boat of type `held`, which is summoned at `at`.
fn leading(held: &str, at: &str) -> Scenario {
    watched()
        .operator("alice", 2)
        .console(1, "gamemode survival alice")
        .console(1, "give alice minecraft:lead")
        .console(2, &format!("summon minecraft:{held} {at}"))
        .at(10, "alice", Action::UseEntity(held.into()))
}

/// Summons a still mob, and then sneaks and uses it, with an empty hand.
fn passed(scenario: Scenario, to: &str, at: &str) -> Scenario {
    scenario
        .console(15, &format!("summon minecraft:{to} {at} {{NoAI:1b}}"))
        .at(25, "alice", Action::Sneak(true))
        .at(30, "alice", Action::UseEntity(to.into()))
        .at(35, "alice", Action::Sneak(false))
}

#[test]
fn a_led_cow_is_passed_to_a_pig_and_follows_it() {
    passed(leading("cow", "2.5 64 2.5"), "pig", "2.5 64 0.5")
        .console(40, "tp @e[type=pig] 9.5 64 0.5")
        .steps(160)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(
                view.reached("alice", "cow", [9.5, 64.0, 0.5], 3.0)
                    .is_some(),
                "{seen:?}"
            );
        });
}

#[test]
fn a_lead_takes_the_cow_back() {
    passed(leading("cow", "2.5 64 2.5"), "pig", "2.5 64 0.5")
        .console(36, "give alice minecraft:lead")
        .at(45, "alice", Action::UseEntity("cow".into()))
        .console(55, "tp alice -7.5 64 0.5")
        .steps(160)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(
                view.reached("alice", "cow", [-7.5, 64.0, 0.5], 3.0)
                    .is_some(),
                "{seen:?}"
            );
        });
}

/// Whether the entity of `kind` was ever seen at least `height` up.
fn rose(view: &View, kind: &str, height: f64) -> bool {
    let seen = view.entities("alice");
    seen.iter().any(|s| s.kind == kind && s.at[1] > height)
}

/// What `alice` leads is passed to a happy ghast that hangs above it.
fn carried(leading: Scenario) -> Scenario {
    passed(leading, "happy_ghast", "2.5 68 0.5").steps(200)
}

/// `alice` in survival puts a boat down to the east of her and leads it. The instance summons
/// no boat.
fn leading_a_boat() -> Scenario {
    watched()
        .operator("alice", 2)
        .console(1, "gamemode survival alice")
        .console(1, "give alice minecraft:oak_boat")
        .at(3, "alice", Action::UseItem(-90.0, 45.0))
        .console(6, "give alice minecraft:lead")
        .at(10, "alice", Action::UseEntity("oak_boat".into()))
}

#[test]
fn a_boat_hangs_from_a_happy_ghast() {
    carried(leading_a_boat()).assert(|view| {
        let seen = view.entities("alice");
        assert!(rose(view, "oak_boat", 64.5), "{seen:?}");
        assert!(!rose(view, "oak_boat", 68.0), "{seen:?}");
    });
}

#[test]
fn a_horse_hangs_from_a_happy_ghast() {
    carried(leading("horse", "2.5 64 0.5")).assert(|view| {
        let seen = view.entities("alice");
        assert!(rose(view, "horse", 64.5), "{seen:?}");
    });
}

#[test]
fn a_happy_ghast_keeps_the_leash_of_a_player_to_sixteen_blocks() {
    leading("happy_ghast", "2.5 66 0.5 {NoAI:1b}")
        .console(20, "tp @e[type=happy_ghast] 15.5 66 0.5")
        .steps(80)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(!seen.iter().any(|s| s.kind == "item"), "{seen:?}");
        });
}
