//! The actions of a case as the steps of a scenario.

use orewyn::test::prelude::*;
use serde_json::Value;

use crate::case::{Case, Pos, pos, world};

pub(crate) const PLAYER: &str = "alice";
/// Ticks of a step of the harness.
const TICKS_PER_STEP: u64 = 3;
/// Steps after an action until what it did has reached the player.
pub(crate) const SETTLE: u64 = 3;
/// Steps of many random ticks, enough that a block that can change does.
const RANDOM: u64 = 20;

/// What the player is told when the `ask` step of the number `step` meets an entity.
pub(crate) fn met(step: usize) -> String {
    format!("met-{step}.")
}

/// When the area was seen, and when the screen of each container was open.
pub(crate) struct Look {
    pub(crate) step: u64,
    pub(crate) screens: Vec<[u64; 2]>,
}

/// Puts the player of the case where the recorder's stood.
pub(crate) fn enter(script: &mut Script, case: &Case) {
    let player = case.player.as_ref();
    let mode = player.map_or("creative", |p| p["gamemode"].as_str().unwrap_or("survival"));
    script.console(&format!("gamemode {mode} {PLAYER}"));
    script.console(&format!("tp {PLAYER} 0.5 64 -3.5"));
    if let Some(levels) = player.and_then(|p| p["levels"].as_u64()) {
        script.console(&format!("experience add {PLAYER} {levels} levels"));
    }
}

/// Takes each effect of the case from the player, which tells it whether it had it.
pub(crate) fn clear_effects(script: &mut Script, case: &Case) {
    for effect in &case.effects {
        let line = format!("effect clear {PLAYER} {effect}");
        script.add(|s, step| s.at(step, PLAYER, Action::Command(line)));
        script.wait(SETTLE);
    }
}

/// A scenario and the step that the next action goes into.
pub(crate) struct Script {
    pub(crate) scenario: Option<Scenario>,
    pub(crate) step: u64,
}

impl Script {
    pub(crate) fn add(&mut self, change: impl FnOnce(Scenario, u64) -> Scenario) {
        let step = self.step;
        self.scenario = self.scenario.take().map(|s| change(s, step));
    }

    pub(crate) fn console(&mut self, line: &str) {
        self.add(|s, step| s.console(step, line));
    }

    pub(crate) fn wait(&mut self, steps: u64) {
        self.step += steps;
    }

    /// Looks at the whole area and into every container.
    pub(crate) fn observe(&mut self, case: &Case) -> Look {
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

    /// Tells the player when the condition of an `ask` step holds.
    pub(crate) fn ask(&mut self, number: usize, action: &Value) {
        let condition = match action["entity"].as_str() {
            Some(entity) => format!("entity {entity}"),
            None => format!("blocks {}", action["blocks"].as_str().unwrap()),
        };
        let said = met(number);
        self.console(&format!(
            "execute if {condition} run tellraw {PLAYER} \"{said}\""
        ));
        self.wait(SETTLE);
    }

    /// Does one step of the case.
    pub(crate) fn act(&mut self, action: &Value) {
        let number = |key: &str| action[key].as_u64().unwrap();
        match action["do"].as_str().unwrap() {
            "step" => self.wait(number("ticks").div_ceil(TICKS_PER_STEP)),
            "random" => {
                self.console("gamerule random_tick_speed 4096");
                let wait = action["wait"].as_u64().unwrap_or(RANDOM);
                self.wait(wait);
                self.console("gamerule random_tick_speed 0");
            }
            "break" => {
                let [x, y, z] = world(pos(&action["at"]));
                self.add(|s, step| s.at(step, PLAYER, Action::StartDig(x, y, z)));
            }
            "give" => {
                let item = action["item"].as_str().unwrap();
                self.console(&format!("give {PLAYER} {item}"));
            }
            "clear" => self.console(&format!("clear {PLAYER}")),
            "set" => {
                let [x, y, z] = world(pos(&action["at"]));
                let state = action["state"].as_str().unwrap();
                self.console(&format!("setblock {x} {y} {z} {state}"));
            }
            "time" => self.console(&format!("time set {}", number("at_time"))),
            "tp" => {
                let [x, y, z] = world(pos(&action["to"]));
                let [x, z] = [x, z].map(|v| f64::from(v) + 0.5);
                self.console(&format!("tp {PLAYER} {x} {y} {z}"));
            }
            "interact" => {
                let [x, y, z] = world(pos(&action["at"]));
                self.add(|s, step| s.at(step, PLAYER, Action::Use(x, y, z, Face::Up)));
            }
            "click" => {
                let slot = i16::try_from(number("slot")).unwrap();
                self.add(|s, step| s.at(step, PLAYER, Action::ClickMenu(slot)));
            }
            "type" => {
                let text = action["text"].as_str().unwrap().to_owned();
                self.add(|s, step| s.at(step, PLAYER, Action::TypeInMenu(text)));
            }
            "command" => self.console(action["run"].as_str().unwrap()),
            "close" => self.add(|s, step| s.at(step, PLAYER, Action::CloseMenu)),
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
