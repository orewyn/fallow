//! The rules run in an instance: what wakes a sculk sensor and what keeps it quiet.

use orewyn::test::prelude::*;

/// The sensor, on the floor of the arena.
const SENSOR: (i32, i32, i32) = (0, 64, 0);

/// Ann five blocks east of a sensor that already listens.
fn field() -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("Ann")
        .operator("Ann", 4)
        .console(2, "tp Ann 5.5 64 0.5")
        .console(5, "setblock 0 64 0 sculk_sensor")
}

/// The sensor as Ann's client holds it at each of `steps` of the run, about 3 ticks each.
fn sensor_at(mut scenario: Scenario, steps: &[u64]) -> Vec<String> {
    let (x, y, z) = SENSOR;
    let mut last = 0;
    for &step in steps {
        scenario = scenario.observe_block(step, "Ann", x, y, z);
        last = step;
    }
    let mut seen = Vec::new();
    scenario.steps(last + 3).assert(|view| {
        let blocks = view.log().of_kind("block");
        seen = blocks.iter().map(|o| o.value.clone()).collect();
    });
    seen
}

fn asleep(seen: &str) -> bool {
    seen.contains("power=0") && seen.contains("sculk_sensor_phase=inactive")
}

fn awake(seen: &str, power: u8) -> bool {
    seen.contains(&format!("power={power},")) && seen.contains("sculk_sensor_phase=active")
}

/// A walk along x, a little under a block a step.
fn walk(mut scenario: Scenario, from: u64) -> Scenario {
    for (step, x) in (from..).zip([5.0, 4.5, 4.0, 3.5]) {
        scenario = scenario.at(step, "Ann", Action::MoveTo(x, 64.0, 0.5));
    }
    scenario
}

#[test]
fn a_step_wakes_it_for_a_while() {
    let seen = sensor_at(walk(field(), 20), &[19, 28, 34, 45]);
    assert!(asleep(&seen[0]), "{seen:?}");
    // The first step is made four and a half blocks from its centre.
    assert!(awake(&seen[1], 7), "{seen:?}");
    assert!(seen[2].contains("sculk_sensor_phase=cooldown"), "{seen:?}");
    assert!(asleep(&seen[3]), "{seen:?}");
}

#[test]
fn whoever_sneaks_is_not_heard() {
    let scenario = field().at(10, "Ann", Action::Sneak(true));
    let seen = sensor_at(walk(scenario, 20), &[35]);
    assert!(asleep(&seen[0]), "{seen:?}");
}

#[test]
fn wool_in_between_keeps_it_quiet() {
    let scenario = walk(field().console(6, "fill 2 64 -2 2 66 2 white_wool"), 20);
    let seen = sensor_at(scenario, &[35]);
    assert!(asleep(&seen[0]), "{seen:?}");
}

#[test]
fn a_sneaking_player_on_it_wakes_it() {
    let scenario = field()
        .at(10, "Ann", Action::Sneak(true))
        .console(20, "tp Ann 0.5 64.5 0.5")
        // A client that moves is what stands on a block.
        .at(22, "Ann", Action::MoveTo(0.6, 64.5, 0.5));
    let seen = sensor_at(scenario, &[30]);
    assert!(awake(&seen[0], 15), "{seen:?}");
}

#[test]
fn a_placed_block_wakes_it_by_distance_and_a_broken_one_too() {
    let scenario = field()
        .console(6, "gamemode creative Ann")
        .console(7, "give Ann stone")
        .at(20, "Ann", Action::Use(3, 63, 0, Face::Up))
        .at(80, "Ann", Action::StartDig(3, 64, 0));
    let seen = sensor_at(scenario, &[19, 30, 79, 90]);
    assert!(asleep(&seen[0]) && asleep(&seen[2]), "{seen:?}");
    // Three blocks away.
    assert!(awake(&seen[1], 10), "{seen:?}");
    assert!(awake(&seen[3], 10), "{seen:?}");
}

#[test]
fn an_opened_chest_wakes_it() {
    let scenario = field().console(6, "setblock 3 64 0 chest").at(
        20,
        "Ann",
        Action::Use(3, 64, 0, Face::East),
    );
    let seen = sensor_at(scenario, &[30]);
    assert!(awake(&seen[0], 10), "{seen:?}");
}

#[test]
fn a_thrown_snowball_wakes_it() {
    let scenario = field()
        .console(7, "give Ann snowball")
        // West and down, at the floor short of the sensor.
        .at(20, "Ann", Action::UseItem(90.0, 30.0));
    let seen = sensor_at(scenario, &[32]);
    assert!(seen[0].contains("sculk_sensor_phase=active"), "{seen:?}");
}

/// As a sensor whose scheduled tick was lost while the plugin was off.
#[test]
fn an_active_sensor_with_no_tick_goes_back_to_sleep() {
    let scenario = field().console(6, "setblock 0 64 0 air").console(
        8,
        "setblock 0 64 0 sculk_sensor[sculk_sensor_phase=active,power=5]",
    );
    let seen = sensor_at(scenario, &[40]);
    assert!(asleep(&seen[0]), "{seen:?}");
}
