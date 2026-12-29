//! What a player sees of the villagers of a world that names `fallow:mobs`.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// The arena with the villagers of the part, without monsters that appear by themselves.
fn village() -> Scenario {
    watched().console(1, "gamerule spawn_mobs false")
}

/// A bed whose head is at `x = 9`.
fn bed(scenario: Scenario) -> Scenario {
    scenario
        .console(
            1,
            "setblock 8 64 0 minecraft:red_bed[part=foot,facing=east]",
        )
        .console(
            1,
            "setblock 9 64 0 minecraft:red_bed[part=head,facing=east]",
        )
}

/// A wall with a door at `z = 3`, in a room that has no other way out.
fn room(scenario: Scenario) -> Scenario {
    [
        "fill -6 64 3 6 66 3 minecraft:stone",
        "fill -6 64 -4 -6 66 3 minecraft:stone",
        "fill 6 64 -4 6 66 3 minecraft:stone",
        "fill -6 64 -4 6 66 -4 minecraft:stone",
        "setblock 0 64 3 minecraft:oak_door[half=lower,facing=north]",
        "setblock 0 65 3 minecraft:oak_door[half=upper,facing=north]",
    ]
    .into_iter()
    .fold(scenario, |scenario, line| scenario.console(1, line))
}

/// Whether `alice` saw the block at `at` with `property` in one of its looks.
fn seen_with(blocks: &[&str], at: &str, property: &str) -> bool {
    blocks
        .iter()
        .any(|line| line.starts_with(at) && line.contains(property))
}

/// Looks at `at` every 10 steps from `from` to `to`.
fn look(scenario: Scenario, at: [i32; 3], from: u64, to: u64) -> Scenario {
    (from..to).step_by(10).fold(scenario, |scenario, step| {
        let [x, y, z] = at;
        scenario.at(step, "alice", Action::ObserveBlock(x, y, z))
    })
}

#[test]
fn a_villager_takes_a_bed_sleeps_in_it_at_night_and_gets_up_in_the_morning() {
    let scenario = bed(village())
        .console(1, "time set midnight")
        .console(2, "summon minecraft:villager 3.5 64 0.5")
        .console(600, "time set day");
    look(scenario, [9, 64, 0], 20, 700)
        .steps(700)
        .assert(|view| {
            let beds = view.blocks("alice");
            assert!(seen_with(&beds, "9,64,0", "occupied=true"), "{beds:?}");
            let last = beds.last().copied().unwrap_or_default();
            assert!(last.contains("occupied=false"), "{beds:?}");
        });
}

#[test]
fn a_villager_opens_the_door_to_its_bed_and_closes_it() {
    let scenario = bed(room(village()))
        .console(1, "setblock 8 64 0 minecraft:air")
        .console(1, "setblock 9 64 0 minecraft:air")
        .console(
            1,
            "setblock 0 64 6 minecraft:red_bed[part=foot,facing=south]",
        )
        .console(
            1,
            "setblock 0 64 7 minecraft:red_bed[part=head,facing=south]",
        )
        .console(1, "time set midnight")
        .console(2, "summon minecraft:villager 0.5 64 0.5");
    let scenario = (2..60).fold(scenario, |scenario, step| {
        scenario.at(step, "alice", Action::ObserveBlock(0, 64, 3))
    });
    scenario.steps(200).assert(|view| {
        let doors = view.blocks("alice");
        assert!(seen_with(&doors, "0,64,3", "open=true"), "{doors:?}");
        let last = doors.last().copied().unwrap_or_default();
        assert!(last.contains("open=false"), "{doors:?}");
        let inside = view.reached("alice", "villager", [0.5, 64.0, 6.5], 2.5);
        assert!(inside.is_some(), "{:?}", view.entities("alice"));
    });
}

#[test]
fn villagers_meet_at_the_bell_at_noon() {
    village()
        .console(1, "setblock 12 64 0 minecraft:bell[attachment=floor]")
        .console(1, "time set 9000")
        .console(2, "summon minecraft:villager -4.5 64 0.5")
        .steps(500)
        .assert(|view| {
            let seen = view.entities("alice");
            let came = view.reached("alice", "villager", [12.5, 64.0, 0.5], 5.0);
            assert!(came.is_some(), "{seen:?}");
        });
}

#[test]
fn a_villager_runs_from_a_zombie() {
    village()
        .console(1, "time set day")
        .console(2, "summon minecraft:zombie 3.5 64 0.5 {NoAI:1b}")
        .console(3, "summon minecraft:villager 5.5 64 0.5")
        .steps(300)
        .assert(|view| {
            let seen = view.entities("alice");
            let fled = seen.iter().any(|s| {
                let [x, _, z] = s.at;
                s.kind == "villager" && (x - 3.5).hypot(z - 0.5) > 8.0
            });
            assert!(fled, "{seen:?}");
        });
}

#[test]
fn a_rung_bell_sends_a_villager_to_its_bed() {
    let bell = "setblock 2 64 0 minecraft:bell[attachment=floor]";
    let mut scenario = bed(village())
        .console(1, bell)
        .console(1, "time set day")
        .console(2, "summon minecraft:villager -3.5 64 0.5");
    // Once it has taken the bed.
    scenario = scenario.at(100, "alice", Action::Use(2, 64, 0, Face::North));
    scenario.steps(400).assert(|view| {
        let seen = view.entities("alice");
        let hid = view.reached("alice", "villager", [9.5, 64.0, 0.5], 2.0);
        assert!(hid.is_some(), "{seen:?}");
    });
}

#[test]
fn a_villager_that_is_turned_off_stands_still() {
    bed(village())
        .without("fallow:mobs/villager")
        .console(1, "time set midnight")
        .console(2, "summon minecraft:villager 3.5 64 0.5")
        .steps(200)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(!seen.is_empty(), "no villager was seen");
            let still = |s: &Sighting| (s.at[0] - 3.5).abs() < 0.1 && (s.at[2] - 0.5).abs() < 0.1;
            assert!(seen.iter().all(still), "{seen:?}");
        });
}
