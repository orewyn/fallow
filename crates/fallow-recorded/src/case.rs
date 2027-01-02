//! A case and its recording, as their files hold them.

use std::collections::BTreeMap;

use serde_json::Value;

/// Where the origin of a case is in the world: on the floor of the arena. The recorder
/// plays the case at the same place.
pub(crate) const ORIGIN: [i32; 3] = [0, 64, 0];

/// A position, relative to the origin of the case.
pub(crate) type Pos = [i32; 3];

/// Block states by position.
pub(crate) type Blocks = BTreeMap<Pos, String>;

/// What vanilla did in a step.
pub(crate) enum Seen {
    /// The blocks that differ from the step before.
    Changes(Blocks),
    /// What the tries of a random tick changed.
    Outcomes(Vec<Blocks>),
    /// Whether an entity of the step's selector was there.
    Answer(bool),
}

pub(crate) struct Case {
    pub(crate) setup: Vec<(Pos, String)>,
    pub(crate) steps: Vec<(Value, Seen)>,
    /// Every position that the recorder watched.
    pub(crate) area: Vec<Pos>,
    pub(crate) recording: Value,
    /// The containers whose items the recorder read after each step.
    pub(crate) containers: Vec<Pos>,
    /// The parts of vanilla survival that the instance runs without.
    pub(crate) without: Vec<String>,
    /// The other plugins of the repository that the instance runs.
    pub(crate) siblings: Vec<String>,
    /// The plugin that runs the mobs of a case with mobs.
    pub(crate) mobs: Option<String>,
    /// The player of a case that only a player can play: its `gamemode` and `levels`.
    pub(crate) player: Option<Value>,
    /// The properties of the player's screen to compare. The others are random.
    pub(crate) data: Vec<i64>,
    /// The effects to look for at the end of the case.
    pub(crate) effects: Vec<String>,
}

impl Case {
    pub(crate) fn new(case: &Value, recording: &Value) -> Self {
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
                let seen = match (seen.get("outcomes"), seen.get("answer")) {
                    (Some(all), _) => Seen::Outcomes(list(all).iter().map(blocks).collect()),
                    (None, Some(met)) => Seen::Answer(met.as_bool().unwrap()),
                    (None, None) => Seen::Changes(blocks(seen)),
                };
                (step.clone(), seen)
            })
            .collect();
        let [low, high] = [0, 1].map(|i| pos(&recording["area"][i]));
        let area = (low[0]..=high[0])
            .flat_map(|x| (low[1]..=high[1]).map(move |y| (x, y)))
            .flat_map(|(x, y)| (low[2]..=high[2]).map(move |z| [x, y, z]))
            .filter(|at| {
                let ignored = case["ignore"].as_array().into_iter().flatten();
                !ignored.map(pos).any(|ignored| ignored == *at)
            })
            .collect();
        let optional = |key: &str| case[key].as_array().into_iter().flatten();
        let text = |value: &Value| value.as_str().unwrap().to_owned();
        Self {
            setup,
            steps,
            area,
            recording: recording.clone(),
            containers: optional("containers").map(pos).collect(),
            without: optional("without").map(text).collect(),
            siblings: optional("siblings").map(text).collect(),
            mobs: case["mobs"].as_str().map(ToOwned::to_owned),
            player: case.get("player").cloned(),
            data: optional("data").filter_map(Value::as_i64).collect(),
            effects: optional("effects").map(text).collect(),
        }
    }
}

pub(crate) fn world(at: Pos) -> Pos {
    [0, 1, 2].map(|i| at[i] + ORIGIN[i])
}

pub(crate) fn pos(value: &Value) -> Pos {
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
pub(crate) fn sorted(state: &str) -> String {
    let Some((name, properties)) = state.split_once('[') else {
        return state.to_owned();
    };
    let mut properties: Vec<&str> = properties.trim_end_matches(']').split(',').collect();
    properties.sort_unstable();
    format!("{name}[{}]", properties.join(","))
}
