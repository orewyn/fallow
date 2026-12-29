//! What a player sees of their tamed wolves in a world that names `fallow:mobs`.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// The UUID of `alice`, who joins without an account, as the `Owner` of a tamed animal.
const ALICE: &str = "1089854291,-1535495186,-1309222130,551476948";

/// Summons a standing wolf of `alice` at `x y z`, with `more` in its data.
fn owned(scenario: Scenario, at: &str, more: &str) -> Scenario {
    let data = format!("{{Owner:[I;{ALICE}],Sitting:0b{more}}}");
    scenario.console(2, &format!("summon minecraft:wolf {at} {data}"))
}

#[test]
fn a_tamed_wolf_attacks_what_its_owner_hits() {
    let scenario = watched()
        .console(1, "gamemode survival alice")
        .console(2, "summon minecraft:sheep 2.5 64 0.5");
    let mut scenario = owned(scenario, "0.5 64 4.5", "");
    // East and down, at the sheep: a snowball hurts it by nothing.
    scenario = scenario.console(3, "give alice minecraft:snowball").at(
        10,
        "alice",
        Action::UseItem(-90.0, 20.0),
    );
    scenario.steps(400).assert(|view| {
        // Only the bites of the wolf kill the sheep of 8.
        let seen = view.entities("alice");
        let last = seen.iter().filter(|s| s.kind == "sheep").map(|s| s.step);
        assert!(last.max().is_some_and(|step| step < 390), "{seen:?}");
    });
}

#[test]
fn a_tamed_wolf_that_eats_meat_has_a_pup_with_one_in_love() {
    let mut scenario = watched().console(1, "give alice minecraft:beef 8");
    scenario = owned(scenario, "2.5 64 0.5", "");
    // Farther from alice, so she feeds the other one, which is nearer.
    scenario = owned(scenario, "2.5 64 4.5", ",InLove:600");
    scenario
        .at(8, "alice", Action::UseEntity("wolf".into()))
        .steps(300)
        .assert(|view| {
            let seen = view.entities("alice");
            let wolves = |step| {
                let at = seen.iter().filter(|s| s.kind == "wolf" && s.step == step);
                at.count()
            };
            let most = seen.iter().map(|s| wolves(s.step)).max();
            assert_eq!(most, Some(3));
        });
}
