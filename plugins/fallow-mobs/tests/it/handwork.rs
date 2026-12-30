//! What a player takes from a mob with the item in hand, in a world that names `fallow:mobs`.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// `alice` in survival with `item`, and a mob of `kind` in front of them.
fn holding(item: &str, kind: &str, data: &str) -> Scenario {
    watched()
        .operator("alice", 2)
        .console(1, "gamemode survival alice")
        .console(1, &format!("give alice minecraft:{item}"))
        .console(2, &format!("summon minecraft:{kind} 2.5 64 0.5 {data}"))
        .at(20, "alice", Action::UseEntity(kind.into()))
}

/// Runs `command` as `alice` at `step`.
fn then(scenario: Scenario, step: u64, command: &str) -> Scenario {
    scenario.at(step, "alice", Action::Command(command.into()))
}

/// Whether the game answered `alice` with a line that holds `part`.
fn told(scenario: Scenario, part: &'static str) {
    scenario.steps(60).assert(move |view| {
        let said = view.messages("alice");
        assert!(said.iter().any(|line| line.contains(part)), "{said:?}");
    });
}

/// Whether `alice` has one stack that `item` matches.
fn has(scenario: Scenario, item: &str) {
    let count = format!("clear alice minecraft:{item} 0");
    told(
        then(scenario, 40, &count),
        "Found 1 matching item(s) on player alice",
    );
}

#[test]
fn a_cow_gives_milk() {
    has(holding("bucket", "cow", ""), "milk_bucket");
}

#[test]
fn a_calf_gives_none() {
    let asked = holding("bucket", "cow", "{Age:-24000}");
    has(asked, "bucket");
}

#[test]
fn a_mooshroom_gives_stew() {
    has(holding("bowl", "mooshroom", ""), "mushroom_stew");
}

#[test]
fn a_brush_takes_a_scute_and_wears() {
    has(holding("brush", "armadillo", ""), "brush[damage=16]");
}

#[test]
fn a_bucket_takes_a_sulfur_cube_with_its_block() {
    let cube = "{equipment:{body:{id:\"minecraft:stone\",count:1}}}";
    has(
        holding("bucket", "sulfur_cube", cube),
        "sulfur_cube_bucket[sulfur_cube_content]",
    );
}

/// Shears `kind` twice: the first use drops what it wears, the second finds nothing, so the
/// shears lose 1 durability and not 2.
fn shears_once(kind: &str, data: &str) {
    let twice = holding("shears", kind, data).at(40, "alice", Action::UseEntity(kind.into()));
    then(twice, 60, "clear alice minecraft:shears[damage=1] 0")
        .steps(80)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(seen.iter().any(|s| s.kind == "item"), "{seen:?}");
            let said = view.messages("alice");
            let once = "Found 1 matching item(s) on player alice";
            assert!(said.iter().any(|line| line.contains(once)), "{said:?}");
        });
}

#[test]
fn shears_take_the_block_of_a_sulfur_cube() {
    shears_once(
        "sulfur_cube",
        "{equipment:{body:{id:\"minecraft:stone\",count:1}}}",
    );
}

#[test]
fn shears_take_the_poppy_of_a_copper_golem() {
    shears_once(
        "copper_golem",
        "{equipment:{saddle:{id:\"minecraft:poppy\",count:1}}}",
    );
}
