//! A case and its recording, as their files hold them.

use std::collections::BTreeMap;

use serde_json::Value;

/// Where the origin of a case is in the world: on the floor of the arena. The recorder
/// plays the case at the same place.
pub(super) const ORIGIN: [i32; 3] = [0, 64, 0];

/// A position, relative to the origin of the case.
pub(super) type Pos = [i32; 3];

/// Block states by position.
pub(super) type Blocks = BTreeMap<Pos, String>;

/// What vanilla did in a step.
pub(super) enum Seen {
    /// The blocks that differ from the step before.
    Changes(Blocks),
    /// What the tries of a random tick changed.
    Outcomes(Vec<Blocks>),
}

pub(super) struct Case {
    pub(super) setup: Vec<(Pos, String)>,
    pub(super) steps: Vec<(Value, Seen)>,
    /// Every position that the recorder watched.
    pub(super) area: Vec<Pos>,
}

impl Case {
    pub(super) fn new(case: &Value, recording: &Value) -> Self {
        let setup = list(&case["blocks"])
            .iter()
            .map(|b| (pos(&b["at"]), b["state"].as_str().unwrap().to_owned()))
            .collect();
        let steps = list(&case["steps"]);
        let seen = list(&recording["steps"]);
        assert_eq!(steps.len(), seen.len(), "the case needs a new recording");
        let steps = steps
            .iter()
            .zip(seen)
            .map(|(step, seen)| {
                let seen = match seen.get("outcomes") {
                    Some(all) => Seen::Outcomes(list(all).iter().map(blocks).collect()),
                    None => Seen::Changes(blocks(seen)),
                };
                (step.clone(), seen)
            })
            .collect();
        let [low, high] = [0, 1].map(|i| pos(&recording["area"][i]));
        let area = (low[0]..=high[0])
            .flat_map(|x| (low[1]..=high[1]).map(move |y| (x, y)))
            .flat_map(|(x, y)| (low[2]..=high[2]).map(move |z| [x, y, z]))
            .collect();
        Self { setup, steps, area }
    }
}

pub(super) fn world(at: Pos) -> Pos {
    [0, 1, 2].map(|i| at[i] + ORIGIN[i])
}

pub(super) fn pos(value: &Value) -> Pos {
    [0, 1, 2].map(|i| i32::try_from(value[i].as_i64().unwrap()).unwrap())
}

fn list(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

fn blocks(value: &Value) -> Blocks {
    list(value)
        .iter()
        .map(|b| (pos(b), sorted(b[3].as_str().unwrap())))
        .collect()
}

/// A state with its properties in the order of their keys, so that both sides write it alike.
pub(super) fn sorted(state: &str) -> String {
    let Some((name, properties)) = state.split_once('[') else {
        return state.to_owned();
    };
    let mut properties: Vec<&str> = properties.trim_end_matches(']').split(',').collect();
    properties.sort_unstable();
    format!("{name}[{}]", properties.join(","))
}
