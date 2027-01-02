//! A case and its recording, moved to where one player reaches all of it.

use std::fs;
use std::path::Path;

use serde_json::Value;

pub(crate) type Pos = [i32; 3];

/// The height of the strip of stone that most cases stand on, in their files.
const CASE_FLOOR: i32 = 100;
/// Where it is in the arena: over the head of a player who stands on the floor under it.
const ARENA_FLOOR: i32 = 67;

pub(crate) struct Case {
    pub(crate) name: String,
    pub(crate) json: Value,
    pub(crate) recording: Value,
    /// Added to a position of the files. Whole chunks sideways, so that borders stay borders.
    offset: Pos,
}

impl Case {
    pub(crate) fn read(root: &Path, name: &str) -> Self {
        let read = |folder: &str| -> Value {
            let path = root.join(folder).join(format!("{name}.json"));
            let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
            serde_json::from_str(&text).unwrap()
        };
        let json = read("cases");
        let south = json["blocks"][0]["at"][2].as_i64().unwrap();
        let south = i32::try_from(south).unwrap();
        Self {
            name: name.to_owned(),
            recording: read("recordings"),
            offset: [0, ARENA_FLOOR - CASE_FLOOR, -south.div_euclid(16) * 16],
            json,
        }
    }

    /// The position in the arena of a position in the files.
    pub(crate) fn at(&self, value: &Value) -> Pos {
        std::array::from_fn(|i| i32::try_from(value[i].as_i64().unwrap()).unwrap() + self.offset[i])
    }

    pub(crate) fn list(&self, key: &str) -> &[Value] {
        self.json[key].as_array().unwrap()
    }

    pub(crate) fn ticks(&self) -> u64 {
        self.json["ticks"].as_u64().unwrap()
    }
}

/// `pos` moved `steps` blocks in the direction `toward`.
pub(crate) fn toward(pos: Pos, toward: &str, steps: i32) -> Pos {
    let [x, y, z] = pos;
    match toward {
        "west" => [x - steps, y, z],
        "north" => [x, y, z - steps],
        "south" => [x, y, z + steps],
        "up" => [x, y + steps, z],
        "down" => [x, y - steps, z],
        _ => [x + steps, y, z],
    }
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
