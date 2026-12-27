//! Plays one case on an arena and compares the area that a player sees with vanilla's after
//! each step.

use std::collections::BTreeMap;

use orewyn::test::prelude::*;
use serde_json::Value;

use crate::case::{Blocks, Case, Pos, Seen, pos, sorted, world};
use crate::items::{self, Items};

const PLAYER: &str = "alice";
/// Ticks of a step of the harness.
const TICKS_PER_STEP: u64 = 3;
/// Steps after an action until what it did has reached the player.
const SETTLE: u64 = 3;
/// Steps of many random ticks, enough that a block that can change does.
const RANDOM: u64 = 20;

/// When the area was seen, and when the screen of each container was open.
struct Look {
    step: u64,
    screens: Vec<[u64; 2]>,
}

/// A scenario and the step that the next action goes into.
struct Script {
    scenario: Option<Scenario>,
    step: u64,
}

impl Script {
    fn add(&mut self, change: impl FnOnce(Scenario, u64) -> Scenario) {
        let step = self.step;
        self.scenario = self.scenario.take().map(|s| change(s, step));
    }

    fn console(&mut self, line: &str) {
        self.add(|s, step| s.console(step, line));
    }

    fn wait(&mut self, steps: u64) {
        self.step += steps;
    }

    /// Looks at the whole area and into every container.
    fn observe(&mut self, case: &Case) -> Look {
        self.wait(SETTLE);
        for &at in &case.area {
            let [x, y, z] = world(at);
            self.add(|s, step| s.observe_block(step, PLAYER, x, y, z));
        }
        let step = self.step;
        self.wait(1);
        let screens = case.containers.iter().map(|&at| self.open(at)).collect();
        Look { step, screens }
    }

    /// Opens the screen of a container with an empty hand, and closes it again.
    fn open(&mut self, at: Pos) -> [u64; 2] {
        let [x, y, z] = world(at);
        self.console(&format!("clear {PLAYER}"));
        self.wait(SETTLE);
        let from = self.step;
        self.add(|s, step| s.at(step, PLAYER, Action::Use(x, y, z, Face::Up)));
        self.wait(SETTLE);
        let to = self.step;
        self.add(|s, step| s.at(step, PLAYER, Action::CloseMenu));
        self.wait(1);
        [from, to]
    }

    /// Does one step of the case.
    fn act(&mut self, action: &Value) {
        let number = |key: &str| action[key].as_u64().unwrap();
        match action["do"].as_str().unwrap() {
            "step" => self.wait(number("ticks").div_ceil(TICKS_PER_STEP)),
            "random" => {
                self.console("gamerule random_tick_speed 4096");
                self.wait(RANDOM);
                self.console("gamerule random_tick_speed 0");
            }
            "break" => {
                let [x, y, z] = world(pos(&action["at"]));
                self.add(|s, step| s.at(step, PLAYER, Action::StartDig(x, y, z)));
            }
            "use" => {
                let item = action["item"].as_str().unwrap();
                self.console(&format!("clear {PLAYER}"));
                self.console(&format!("give {PLAYER} {item}"));
                self.wait(SETTLE);
                let [x, y, z] = world(pos(&action["against"]));
                let face = face(action["face"].as_str().unwrap());
                self.add(|s, step| s.at(step, PLAYER, Action::Use(x, y, z, face)));
            }
            other => panic!("unknown step {other}"),
        }
    }
}

fn face(name: &str) -> Face {
    match name {
        "down" => Face::Down,
        "up" => Face::Up,
        "north" => Face::North,
        "south" => Face::South,
        "west" => Face::West,
        "east" => Face::East,
        other => panic!("no face {other}"),
    }
}

/// The scenario of a case, and when it looks: after the setup and after each step of the
/// case.
fn scenario(case: &Case) -> (Scenario, Vec<Look>) {
    let start = Scenario::new().plugin_under_test().arena().player(PLAYER);
    let start = case.without.iter().fold(start, |s, part| s.without(part));
    let mut script = Script {
        scenario: Some(start),
        step: 1,
    };
    script.console("gamerule random_tick_speed 0");
    script.console(&format!("gamemode creative {PLAYER}"));
    script.console(&format!("tp {PLAYER} 0.5 64 -3.5"));
    script.wait(SETTLE);
    for (at, state) in &case.setup {
        let [x, y, z] = world(*at);
        script.console(&format!("setblock {x} {y} {z} {state} strict"));
    }
    let mut looks = vec![script.observe(case)];
    for (action, _) in &case.steps {
        script.act(action);
        looks.push(script.observe(case));
    }
    let steps = script.step;
    (script.scenario.unwrap().steps(steps), looks)
}

/// The area and the containers as the player saw them in each look.
fn seen(view: &View, case: &Case, looks: &[Look]) -> (Vec<Blocks>, Vec<Items>) {
    let mut blocks = vec![Blocks::new(); looks.len()];
    for observation in view.log().of_kind("block") {
        let look = looks.iter().position(|l| l.step == observation.step);
        let (at, state) = observation.value.split_once(' ').unwrap();
        let mut at = at.split(',').map(|v| v.parse::<i32>().unwrap());
        let origin = world([0; 3]);
        let at: Pos = [0, 1, 2].map(|i| at.next().unwrap() - origin[i]);
        blocks[look.unwrap()].insert(at, sorted(state));
    }
    let items = looks
        .iter()
        .map(|look| {
            let mut items = Items::new();
            for (&at, &open) in case.containers.iter().zip(&look.screens) {
                items::seen(view, at, open, &mut items);
            }
            items
        })
        .collect();
    (blocks, items)
}

/// What differs from vanilla, at the first step where something does.
pub(crate) fn play(case: &Case, item_id: &dyn Fn(&str) -> i32) -> Vec<String> {
    let (scenario, looks) = scenario(case);
    let mut blocks = Vec::new();
    let mut held = Vec::new();
    scenario.assert(|view| (blocks, held) = seen(view, case, &looks));
    let wrong = differences(case, &blocks);
    if !wrong.is_empty() {
        return wrong;
    }
    // Not after the setup: vanilla's game stands still then and the instance's runs.
    let vanilla = items::recorded(&case.recording, item_id);
    if !case.containers.is_empty() {
        assert_eq!(
            vanilla.len(),
            case.steps.len(),
            "the case needs a new recording"
        );
    }
    let after = vanilla.iter().zip(&held[1..]).enumerate();
    after
        .filter(|(_, (vanilla, got))| vanilla != got)
        .map(|(step, (vanilla, got))| {
            let step = step + 1;
            format!("step {step}: holds {got:?}, vanilla {vanilla:?}")
        })
        .take(1)
        .collect()
}

fn differences(case: &Case, seen: &[Blocks]) -> Vec<String> {
    let mut want = seen[0].clone();
    for (at, state) in &case.setup {
        let got = want.get(at);
        // The case may leave properties of a state out, which then have their defaults.
        let name = state.split(['[', '{']).next().unwrap();
        let placed = got.is_some_and(|got| got.starts_with(name));
        if !placed {
            return vec![format!(
                "the setup did not place {state} at {at:?}: {got:?}"
            )];
        }
    }
    for (number, ((_, vanilla), got)) in case.steps.iter().zip(&seen[1..]).enumerate() {
        let wrong = match vanilla {
            Seen::Changes(changes) => {
                want.extend(changes.clone());
                compare(got, &want)
            }
            Seen::Outcomes(outcomes) => {
                let wrong = strange(&want, got, outcomes);
                want.clone_from(got);
                wrong
            }
        };
        if !wrong.is_empty() {
            let number = number + 1;
            return wrong
                .iter()
                .map(|w| format!("step {number}: {w}"))
                .collect();
        }
    }
    Vec::new()
}

fn compare(got: &Blocks, want: &Blocks) -> Vec<String> {
    want.iter()
        .filter(|(at, state)| got.get(*at) != Some(*state))
        .map(|(at, state)| format!("{at:?} is {:?}, vanilla {state}", got.get(at)))
        .collect()
}

/// After many random ticks each block is as before or as in some outcome of vanilla, and
/// where vanilla changed something, something changed.
fn strange(before: &Blocks, got: &Blocks, outcomes: &[Blocks]) -> Vec<String> {
    let mut allowed: BTreeMap<Pos, Vec<&String>> = BTreeMap::new();
    for (at, state) in outcomes.iter().flatten() {
        allowed.entry(*at).or_default().push(state);
    }
    let mut wrong: Vec<String> = got
        .iter()
        .filter(|(at, state)| before.get(*at) != Some(*state))
        .filter(|(at, state)| !allowed.get(*at).is_some_and(|a| a.contains(state)))
        .map(|(at, state)| format!("{at:?} became {state}, which vanilla never had"))
        .collect();
    if !allowed.is_empty() && got == before {
        wrong.push("nothing changed, and in vanilla something did".to_owned());
    }
    wrong
}
