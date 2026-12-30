//! Plays one case on an arena, a step for each tick, and compares every watch after every tick.

use std::collections::{BTreeMap, BTreeSet};

use orewyn::test::prelude::*;
use serde_json::Value;

use super::case::{Case, Pos, sorted, toward};
use super::queries::{self, Rules, Seen};

const PLAYER: &str = "alice";
/// The step in which the player goes under the case.
const ENTER: u64 = 1;
/// The step in which the blocks are placed, once the player has the chunks.
const LAY: u64 = 12;

/// What the plugin is asked to play that the harness has no way to do.
fn unplayable(case: &Case) -> Option<String> {
    if case.list("blocks").iter().any(|b| b.get("pages").is_some()) {
        return Some("a book on a lectern cannot be put there".to_owned());
    }
    let known = ["set", "place", "break", "use", "enter", "leave"];
    let mut actions = case.list("actions").iter();
    let strange = actions.find(|a| !known.contains(&a["do"].as_str().unwrap()))?;
    Some(format!("the action {} cannot be played", strange["do"]))
}

/// The positions that the player looks at after each tick.
fn looked_at(case: &Case) -> BTreeSet<Pos> {
    case.list("watch")
        .iter()
        .flat_map(|watch| {
            let (kind, at) = watch.as_object().unwrap().iter().next().unwrap();
            let at = case.at(at);
            match kind.as_str() {
                "state" | "moving" => vec![at],
                // The dust in front of a comparator, which faces west in each such case.
                "output" => vec![toward(at, "east", 1)],
                _ => queries::around(at),
            }
        })
        .collect()
}

fn setblock(case: &Case, at: &Value, state: &str) -> String {
    let [x, y, z] = case.at(at);
    format!("setblock {x} {y} {z} {state}")
}

fn lay(case: &Case, mut scenario: Scenario) -> Scenario {
    for block in case.list("blocks") {
        let [x, y, z] = case.at(&block["at"]);
        let state = block["state"].as_str().unwrap();
        let count = block["count"].as_i64().unwrap_or(1);
        let direction = block["toward"].as_str().unwrap_or("east");
        for i in 0..i32::try_from(count).unwrap() {
            let [x, y, z] = toward([x, y, z], direction, i);
            scenario = scenario.console(LAY, &format!("setblock {x} {y} {z} {state}"));
        }
    }
    scenario
}

fn act(case: &Case, scenario: Scenario, action: &Value) -> Scenario {
    let step = LAY + action["tick"].as_u64().unwrap();
    let at = &action["at"];
    let [x, y, z] = case.at(at);
    let state = || action["state"].as_str().unwrap();
    match action["do"].as_str().unwrap() {
        "set" | "place" => scenario.console(step, &setblock(case, at, state())),
        "break" => scenario.console(step, &setblock(case, at, "minecraft:air")),
        "use" => scenario.at(step, PLAYER, Action::Use(x, y, z, Face::Up)),
        "enter" => (0..action["count"].as_u64().unwrap_or(1)).fold(scenario, |s, _| {
            s.console(
                step,
                &format!("summon minecraft:armor_stand {x}.5 {y} {z}.5"),
            )
        }),
        "leave" => scenario.console(
            step,
            &format!("kill @e[type=minecraft:armor_stand,x={x},y={y},z={z},distance=..1.5]"),
        ),
        other => panic!("unplayable action {other}"),
    }
}

/// Under the middle of the blocks that are used, or of the watched ones.
fn stand(case: &Case) -> String {
    let used = case.list("actions").iter().filter(|a| a["do"] == "use");
    let mut at: Vec<Pos> = used.map(|a| case.at(&a["at"])).collect();
    if at.is_empty() {
        at = looked_at(case).into_iter().collect();
    }
    let middle = |i: usize| {
        let low = at.iter().map(|p| p[i]).min().unwrap();
        let high = at.iter().map(|p| p[i]).max().unwrap();
        f64::from(low + high) / 2.0 + 0.5
    };
    format!("tp {PLAYER} {} 64 {}", middle(0), middle(2))
}

fn scenario(case: &Case) -> Scenario {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .every_tick()
        // So that only the plugin runs circuits.
        .without("vanilla:redstone")
        .player(PLAYER)
        .console(ENTER, "gamerule random_tick_speed 0")
        .console(ENTER, &stand(case));
    scenario = lay(case, scenario);
    scenario = case
        .list("actions")
        .iter()
        .fold(scenario, |s, action| act(case, s, action));
    let looked = looked_at(case);
    for tick in 1..=case.ticks() {
        for &[x, y, z] in &looked {
            scenario = scenario.observe_block(LAY + tick, PLAYER, x, y, z);
        }
    }
    scenario.steps(LAY + case.ticks() + 1)
}

/// What the player saw after each tick.
fn seen(view: &View) -> BTreeMap<u64, Seen> {
    let mut seen: BTreeMap<u64, Seen> = BTreeMap::new();
    for observation in view.log().of_kind("block") {
        let (at, state) = observation.value.split_once(' ').unwrap();
        let mut at = at.split(',').map(|v| v.parse::<i32>().unwrap());
        let at: Pos = std::array::from_fn(|_| at.next().unwrap());
        let tick = observation.step - LAY;
        seen.entry(tick).or_default().insert(at, sorted(state));
    }
    seen
}

/// The first tick and position that differ from vanilla, if any.
pub(crate) fn difference(case: &Case, rules: &Rules) -> Option<String> {
    if let Some(why) = unplayable(case) {
        return Some(why);
    }
    let watch = case.list("watch");
    let ticks = case.recording["ticks"].as_array().unwrap();
    assert_eq!(ticks.len() as u64, case.ticks() + 1, "a stale recording");
    let mut wrong = None;
    scenario(case).assert(|view| {
        let seen = seen(view);
        // Tick 0 of a recording is the setup before any tick, which no player is told apart.
        wrong = ticks.iter().zip(0u64..).skip(1).find_map(|(want, tick)| {
            let here = &seen[&tick];
            watch.iter().enumerate().find_map(|(i, item)| {
                let (kind, at) = item.as_object().unwrap().iter().next().unwrap();
                let got = rules.answer(kind, case.at(at), here);
                (got != want[i])
                    .then(|| format!("tick {tick}, {item}: got {got}, vanilla {}", want[i]))
            })
        });
    });
    wrong
}
