//! The gear that shears take off a mob, in a world that names `fallow:mobs`.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// The UUID of `alice`, who joins without an account, as the `Owner` of a tamed animal.
const ALICE: &str = "1089854291,-1535495186,-1309222130,551476948";
const SADDLE: &str = r#"equipment:{saddle:{id:"minecraft:saddle",count:1}}"#;
const BOUND: &str = concat!(
    r#"equipment:{saddle:{id:"minecraft:saddle",count:1,"#,
    r#"components:{"minecraft:enchantments":{"minecraft:binding_curse":1}}}}"#
);

/// `alice` in survival uses shears twice on a mob of `kind` that `owner` tamed and that wears
/// `gear`, then counts the shears that are worn by `damage`.
fn sheared(kind: &str, owner: &str, gear: &str, damage: u32) -> Scenario {
    let data = format!("{{Owner:[I;{owner}],NoAI:1b,{gear}}}");
    watched()
        .operator("alice", 2)
        .console(1, "gamemode survival alice")
        .console(1, "give alice minecraft:shears")
        .console(2, &format!("summon minecraft:{kind} 2.5 64 0.5 {data}"))
        .at(20, "alice", Action::UseEntity(kind.into()))
        .at(40, "alice", Action::UseEntity(kind.into()))
        .at(
            60,
            "alice",
            Action::Command(format!("clear @s minecraft:shears[damage={damage}] 0")),
        )
}

/// Runs the scenario and says that the shears are as counted, and what was seen.
fn found(scenario: Scenario, drops: bool) {
    scenario.steps(80).assert(move |view| {
        let said = view.messages("alice");
        let once = "Found 1 matching item(s) on player alice";
        assert!(said.iter().any(|line| line.contains(once)), "{said:?}");
        let seen = view.entities("alice");
        assert_eq!(seen.iter().any(|s| s.kind == "item"), drops, "{seen:?}");
    });
}

#[test]
fn shears_take_a_saddle() {
    found(sheared("horse", ALICE, SADDLE, 1), true);
}

#[test]
fn shears_take_horse_armor() {
    let armor = r#"equipment:{body:{id:"minecraft:iron_horse_armor",count:1}}"#;
    found(sheared("horse", ALICE, armor, 1), true);
}

#[test]
fn only_the_owner_takes_the_armor_of_a_wolf() {
    let armor = r#"equipment:{body:{id:"minecraft:wolf_armor",count:1}}"#;
    found(sheared("wolf", "1,2,3,4", armor, 0), false);
    // Vanilla's own advancement for it is earned and told.
    // Orewyn has no advancements of its own.
    let told = sheared("wolf", ALICE, armor, 1).sibling("fallow-advancements");
    told.steps(80).assert(|view| {
        let said = view.messages("alice");
        let earned = said.iter().any(|line| line.contains("remove_wolf_armor"));
        assert!(earned, "{said:?}");
    });
    found(sheared("wolf", ALICE, armor, 1), true);
}

#[test]
fn the_curse_of_binding_keeps_a_saddle_on() {
    found(sheared("horse", ALICE, BOUND, 0), false);
}
