//! Plays one case on an arena, a step for each tick, and compares every watch after every tick.

use std::collections::{BTreeMap, BTreeSet};

use orewyn::test::prelude::*;
use serde_json::Value;

use super::case::{Case, Pos, sorted, toward};
use super::queries::{self, Rules, Seen};

const PLAYER: &str = "alice";
/// The step in which the player goes under the case.
const ENTER: u64 = 1;
/// The step in which the floor is placed, once the player has the chunks.
const FLOOR: u64 = 12;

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

/// Every block of the case: where it goes and its state.
fn laid(case: &Case) -> impl Iterator<Item = (Pos, &str)> {
    case.list("blocks").iter().flat_map(|block| {
        let at = case.at(&block["at"]);
        let state = block["state"].as_str().unwrap();
        let count = block["count"].as_i64().unwrap_or(1);
        let direction = block["toward"].as_str().unwrap_or("east");
        (0..i32::try_from(count).unwrap()).map(move |i| (toward(at, direction, i), state))
    })
}

/// Vanilla's recorder placed every block as a player does, which is all that differs from a
/// `setblock` for a comparator that has an input at once. Such a case names it here.
const BY_HAND: &[&str] = &["comparator_reads_containers"];

/// Places every block in one step, in order. Orewyn runs the hooks of each before the next
/// one is there. Comparators of a case in [`BY_HAND`] follow a step later, from the hand of
/// the player, who looks east as each faces west. The second value is the step of tick 0.
fn lay(case: &Case, mut scenario: Scenario) -> (Scenario, u64) {
    let by_hand = BY_HAND.contains(&case.name.as_str());
    let mut held = Vec::new();
    for ([x, y, z], state) in laid(case) {
        if by_hand && state.starts_with("minecraft:comparator") {
            held.push([x, y, z]);
        } else {
            scenario = scenario.console(FLOOR, &format!("setblock {x} {y} {z} {state}"));
        }
    }
    if held.is_empty() {
        return (scenario, FLOOR);
    }
    scenario = scenario
        .console(ENTER, &format!("give {PLAYER} minecraft:comparator 64"))
        .at(FLOOR, PLAYER, Action::Look(-90.0, 0.0));
    for [x, y, z] in held {
        scenario = scenario.at(FLOOR + 1, PLAYER, Action::Use(x, y - 1, z, Face::Up));
    }
    (scenario, FLOOR + 1)
}

fn act(case: &Case, scenario: Scenario, start: u64, action: &Value) -> Scenario {
    let step = start + action["tick"].as_u64().unwrap();
    let at = &action["at"];
    let [x, y, z] = case.at(at);
    let state = || action["state"].as_str().unwrap();
    match action["do"].as_str().unwrap() {
        "set" | "place" => scenario.console(step, &setblock(case, at, state())),
        // As the recorder breaks it, which names the block that was there to its neighbours.
        "break" => scenario.console(step, &setblock(case, at, "minecraft:air destroy")),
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

fn scenario(case: &Case) -> (Scenario, u64) {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .every_tick()
        // So that only the plugin runs circuits.
        .without("vanilla:redstone")
        .player(PLAYER)
        .console(ENTER, "gamerule random_tick_speed 0")
        .console(ENTER, &stand(case));
    // `kill` is no command of Orewyn. The plugin that has it replaces `setblock` too, which
    // the cases are laid with and which drops what hangs on a wall, so that one stays out.
    if case.list("actions").iter().any(|a| a["do"] == "leave") {
        scenario = scenario
            .sibling("fallow-commands")
            .without("fallow:commands/setblock");
    }
    let (mut scenario, start) = lay(case, scenario);
    scenario = case
        .list("actions")
        .iter()
        .fold(scenario, |s, action| act(case, s, start, action));
    let looked = looked_at(case);
    for tick in 1..=case.ticks() {
        for &[x, y, z] in &looked {
            scenario = scenario.observe_block(start + tick, PLAYER, x, y, z);
        }
    }
    (scenario.steps(start + case.ticks() + 1), start)
}

/// What the player saw after each tick.
fn seen(view: &View, start: u64) -> BTreeMap<u64, Seen> {
    let mut seen: BTreeMap<u64, Seen> = BTreeMap::new();
    for observation in view.log().of_kind("block") {
        let (at, state) = observation.value.split_once(' ').unwrap();
        let mut at = at.split(',').map(|v| v.parse::<i32>().unwrap());
        let at: Pos = std::array::from_fn(|_| at.next().unwrap());
        let tick = observation.step - start;
        seen.entry(tick).or_default().insert(at, sorted(state));
    }
    seen
}

/// Whether the watch is of a block on its way, which no client is sent: it moves the block
/// itself when it is told of the piston's block event. What the move leaves is compared.
fn unsent(kind: &str, want: &Value) -> bool {
    let on_its_way = |state: &str| state.starts_with("minecraft:moving_piston");
    match kind {
        "state" => want.as_str().is_some_and(on_its_way),
        "moving" => !want.is_null(),
        _ => false,
    }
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
    let (scenario, start) = scenario(case);
    scenario.assert(|view| {
        let seen = seen(view, start);
        // Tick 0 of a recording is the setup before any tick, which no player is told apart.
        wrong = ticks.iter().zip(0u64..).skip(1).find_map(|(want, tick)| {
            // What the client cannot be told is what vanilla's server holds there.
            let mut here = seen[&tick].clone();
            for (item, value) in watch.iter().zip(want.as_array().unwrap()) {
                if let Some(at) = item.get("state")
                    && unsent("state", value)
                {
                    here.insert(case.at(at), sorted(value.as_str().unwrap()));
                }
            }
            watch.iter().enumerate().find_map(|(i, item)| {
                let (kind, at) = item.as_object().unwrap().iter().next().unwrap();
                let got = rules.answer(kind, case.at(at), &here);
                (got != want[i] && !unsent(kind, &want[i]))
                    .then(|| format!("tick {tick}, {item}: got {got}, vanilla {}", want[i]))
            })
        });
    });
    wrong
}
