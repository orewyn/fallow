//! What a player sees of the blazes of a world that names `fallow:mobs`.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// `alice` in survival, who lives through the fire, and a blaze 12 blocks away.
fn shot_at(scenario: Scenario) -> Scenario {
    scenario
        .operator("alice", 2)
        .console(1, "gamemode survival alice")
        .console(1, "effect give alice minecraft:resistance infinite 4")
        .console(1, "effect give alice minecraft:fire_resistance infinite")
        .console(1, "gamerule spawn_mobs false")
        .console(2, "summon minecraft:blaze 12.5 64 0.5")
}

#[test]
fn a_blaze_shoots_three_small_fireballs_at_a_time() {
    shot_at(watched().every_tick()).steps(420).assert(|view| {
        let seen = view.entities("alice");
        let flying = |step| {
            let at = seen.iter().filter(|s| s.step == step);
            at.filter(|s| s.kind == "small_fireball").count()
        };
        // The steps in which one more is in the air.
        let shots: Vec<u64> = (1..=420).filter(|&s| flying(s) > flying(s - 1)).collect();
        let gaps: Vec<u64> = shots.windows(2).map(|w| w[1] - w[0]).collect();
        assert_eq!(gaps.get(..5), Some(&[6, 6, 166, 6, 6][..]), "{shots:?}");
    });
}

#[test]
fn a_blaze_that_is_turned_off_shoots_nothing() {
    shot_at(watched().without("fallow:mobs/blaze"))
        .steps(200)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(seen.iter().all(|s| s.kind != "small_fireball"), "{seen:?}");
        });
}

#[test]
fn a_blaze_rises_above_its_target() {
    shot_at(watched()).steps(900).assert(|view| {
        let seen = view.entities("alice");
        let above = |s: &Sighting| s.kind == "blaze" && s.at[1] > 65.0;
        assert!(seen.iter().any(above), "{seen:?}");
    });
}

/// Whether the blaze is gone before the last step: 20 health, and 1 of it every half second.
fn dies(scenario: Scenario) {
    const LAST: u64 = 400;
    scenario.steps(LAST).assert(|view| {
        let seen = view.entities("alice");
        let mut blazes = seen.iter().filter(|s| s.kind == "blaze").map(|s| s.step);
        let last = blazes.next_back();
        assert!(last.is_some_and(|step| step < LAST), "{last:?}");
    });
}

#[test]
fn water_kills_a_blaze() {
    dies(
        watched()
            .console(1, "fill 4 64 -4 8 64 4 minecraft:water")
            .console(2, "summon minecraft:blaze 6.5 64 0.5"),
    );
}

#[test]
fn rain_kills_a_blaze() {
    dies(
        watched()
            .console(1, "weather rain")
            .console(2, "summon minecraft:blaze 6.5 64 0.5"),
    );
}

#[test]
fn snowballs_kill_blazes_which_leave_blaze_rods() {
    let mut scenario = watched()
        .operator("alice", 2)
        .console(1, "gamemode survival alice");
    // Seven snowballs of 3 damage kill a blaze of 20 health, which leaves a rod or none.
    for at in (0..5).map(|n| 5 + n * 40) {
        scenario = scenario
            .console(at, "give alice minecraft:snowball 7")
            .console(at, "summon minecraft:blaze 4.5 64 0.5 {NoAI:1b}");
        for n in 0..7 {
            // East and a little down, at the blaze.
            scenario = scenario.at(at + 2 + n * 4, "alice", Action::UseItem(-90.0, 5.0));
        }
    }
    let clear = Action::Command("clear alice minecraft:blaze_rod 0".into());
    scenario
        // To where the rods lie.
        .at(210, "alice", Action::MoveTo(3.5, 64.0, 0.5))
        .at(215, "alice", Action::MoveTo(4.5, 64.0, 0.5))
        .at(230, "alice", clear)
        .steps(235)
        .assert(|view| {
            let said = view.messages("alice");
            let had = said.iter().any(|line| line.contains("matching item(s)"));
            assert!(had, "{said:?}");
        });
}
