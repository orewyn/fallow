//! What a player sees of the horses, donkeys and mules of a world that names `fallow:mobs`.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// The UUID of `alice`, who joins without an account, as the `Owner` of a tamed animal.
const ALICE: &str = "1089854291,-1535495186,-1309222130,551476948";

/// `alice` in survival on the arena, in a pen that no mount gets out of. It is wide enough
/// for two, whose bodies reach 0.7 blocks to each side.
fn pen() -> Scenario {
    watched()
        .operator("alice", 2)
        .console(1, "gamemode survival alice")
        .console(1, "fill -2 64 -3 6 66 -3 minecraft:stone")
        .console(1, "fill -2 64 3 6 66 3 minecraft:stone")
        .console(1, "fill -2 64 -2 -2 66 2 minecraft:stone")
        .console(1, "fill 6 64 -2 6 66 2 minecraft:stone")
}

/// Summons a mount of `alice` at `x = 2.5`, with `more` in its data.
fn owned(scenario: Scenario, kind: &str, at: &str, more: &str) -> Scenario {
    let data = format!("{{Owner:[I;{ALICE}]{more}}}");
    scenario.console(2, &format!("summon minecraft:{kind} {at} {data}"))
}

/// Uses `item` on the mount of `kind` at `step`, then asks how many are left.
fn use_item(scenario: Scenario, step: u64, kind: &str, item: &str) -> Scenario {
    scenario
        .console(step, &format!("give alice minecraft:{item}"))
        .at(step + 10, "alice", Action::UseEntity(kind.into()))
        .at(
            step + 20,
            "alice",
            Action::Command(format!("clear @s minecraft:{item} 0")),
        )
}

/// Whether the last count that `alice` was asked for found nothing: the mount took the item.
fn taken(view: &View) -> bool {
    let said = view.messages("alice");
    said.iter()
        .any(|line| line.contains("No items were found on player alice"))
}

#[test]
fn a_wild_horse_gives_in_to_a_rider_and_is_then_saddled() {
    let mut scenario = pen().console(2, "summon minecraft:horse 2.5 64 0.5");
    for step in (20..1_500).step_by(10) {
        scenario = scenario.at(step, "alice", Action::UseEntity("horse".into()));
    }
    use_item(scenario, 1_500, "horse", "saddle")
        .steps(1_530)
        .assert(|view| {
            assert!(taken(view), "{:?}", view.messages("alice"));
        });
}

#[test]
fn a_tamed_horse_takes_horse_armor() {
    let scenario = owned(pen(), "horse", "2.5 64 0.5", "");
    use_item(scenario, 20, "horse", "iron_horse_armor")
        .steps(60)
        .assert(|view| {
            assert!(taken(view), "{:?}", view.messages("alice"));
        });
}

#[test]
fn a_tamed_donkey_takes_a_chest() {
    let scenario = owned(pen(), "donkey", "2.5 64 0.5", "");
    use_item(scenario, 20, "donkey", "chest")
        .steps(60)
        .assert(|view| {
            assert!(taken(view), "{:?}", view.messages("alice"));
        });
}

/// A horse and a donkey in love that stand together, both of `alice` when `tamed`.
fn courting(tamed: bool) -> Scenario {
    let mut scenario = pen();
    for (kind, at) in [("horse", "1.5 64 0.5"), ("donkey", "4.0 64 0.5")] {
        scenario = if tamed {
            owned(scenario, kind, at, ",InLove:600")
        } else {
            scenario.console(2, &format!("summon minecraft:{kind} {at} {{InLove:600}}"))
        };
    }
    scenario.steps(300)
}

#[test]
fn a_tamed_horse_and_donkey_have_a_mule() {
    courting(true).assert(|view| {
        let seen = view.entities("alice");
        assert!(seen.iter().any(|s| s.kind == "mule"), "{seen:?}");
    });
}

#[test]
fn a_wild_horse_and_donkey_have_no_foal() {
    courting(false).assert(|view| {
        let seen = view.entities("alice");
        assert!(seen.iter().all(|s| s.kind != "mule"), "{seen:?}");
    });
}
