//! What a player does to a mob (issue #306).

use orewyn::test::prelude::*;

use super::counts;

/// Ann kills a cow that a splash potion of the turtle master made resist, which
/// takes 3.6 off each blow of her iron sword. Absorption is tested with the event,
/// in Orewyn: no command and no potion gives it to a mob.
fn hunt_a_cow() -> Scenario {
    let mut scenario = Scenario::new()
        .arena()
        .sibling("fallow-mobs")
        .mobs("fallow:mobs")
        .player("alice")
        .console(11, "summon minecraft:cow 1.5 64 0.5 {NoAI:1b}")
        .console(
            11,
            "give alice minecraft:splash_potion[minecraft:potion_contents=\
             {potion:\"minecraft:turtle_master\"}]",
        )
        // Straight down, so that it splashes on both of them.
        .at(15, "alice", Action::UseItem(0.0, 90.0))
        .console(30, "give alice minecraft:iron_sword");
    // A full swing of the sword each time; the fifth one kills.
    for swing in 0..6 {
        let step = 50 + swing * 20;
        scenario = scenario.at(step, "alice", Action::AttackEntity("cow".into()));
    }
    scenario
}

#[test]
fn damage_dealt_and_the_kill_are_counted() {
    counts(
        hunt_a_cow,
        180,
        &[
            ("custom", "damage_dealt", 100),
            ("custom", "damage_dealt_resisted", 180),
            ("custom", "mob_kills", 1),
            ("killed", "cow", 1),
        ],
    );
}
