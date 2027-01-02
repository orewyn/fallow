//! The copper chest that is left of a copper golem's block, and how it joins another. Nothing
//! here asks the instance.

use alloc::format;
use alloc::string::{String, ToString};

/// The ways a chest can face, each the one to the right of the one before it.
const FACINGS: [&str; 4] = ["north", "east", "south", "west"];
/// The names of the weathering stages after the first, from the least weathered.
const STAGES: [&str; 3] = ["exposed", "weathered", "oxidized"];

/// How far the copper block or chest with this name has weathered, as `weather_state` has it.
pub(crate) fn copper_stage(name: &str) -> &'static str {
    let found = STAGES.iter().find(|s| name.contains(*s));
    found.copied().unwrap_or("unaffected")
}

/// A way to the side of a chest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Side {
    /// To the right of the way it faces.
    Clockwise,
    CounterClockwise,
}

impl Side {
    /// The step from a chest that faces `facing` to the block on this side of it.
    pub(crate) fn step(self, facing: &str) -> [i32; 3] {
        let facing = FACINGS.iter().position(|f| *f == facing).unwrap_or(0);
        let turn = match self {
            Self::Clockwise => 1,
            Self::CounterClockwise => 3,
        };
        match FACINGS[(facing + turn) % 4] {
            "north" => [0, 0, -1],
            "east" => [1, 0, 0],
            "south" => [0, 0, 1],
            _ => [-1, 0, 0],
        }
    }

    /// The `type` of a chest whose partner is on this side, and that of the partner.
    pub(crate) const fn types(self) -> [&'static str; 2] {
        match self {
            Self::Clockwise => ["left", "right"],
            Self::CounterClockwise => ["right", "left"],
        }
    }
}

/// A copper chest: the name of its block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Chest(pub String);

impl Chest {
    /// The chest of the copper block with this name.
    pub(crate) fn of(block: &str) -> Self {
        let name = block.strip_suffix("_block").unwrap_or(block);
        Self(format!("{name}_chest"))
    }

    fn waxed(&self) -> bool {
        self.0.contains("waxed_")
    }

    fn age(&self) -> usize {
        let stage = copper_stage(&self.0);
        STAGES.iter().position(|s| *s == stage).map_or(0, |i| i + 1)
    }

    fn unwaxed(&self) -> Self {
        Self(self.0.replacen("waxed_", "", 1))
    }

    /// The whole state of this chest.
    pub(crate) fn state(&self, facing: &str, kind: &str, waterlogged: &str) -> String {
        let name = &self.0;
        format!("{name}[facing={facing},type={kind},waterlogged={waterlogged}]")
    }
}

/// The block that two joined chests both become: the less weathered one, and without wax when
/// only one of them has it.
pub(crate) fn join(a: &Chest, b: &Chest) -> Chest {
    let [a, b] = if a.waxed() == b.waxed() {
        [a.clone(), b.clone()]
    } else {
        [a.unwaxed(), b.unwaxed()]
    };
    if a.age() <= b.age() { a } else { b }
}

/// The value of the property `key` in the name of a state.
pub(crate) fn property(state: &str, key: &str) -> String {
    let all = state.split_once('[').map_or("", |(_, p)| p);
    let mut pairs = all.trim_end_matches(']').split(',');
    let found = pairs.find_map(|pair| pair.split_once('=').filter(|(k, _)| *k == key));
    found.map_or_else(String::new, |(_, value)| value.to_string())
}
