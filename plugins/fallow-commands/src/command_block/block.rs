//! What a command block's state and block entity say.

use alloc::format;

use orewyn::events::CommandBlockMode;
use orewyn::nbt::{Compound, Tag};
use orewyn::prelude::*;

/// The way a command block points.
// closed: a block has six sides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandBlockFace {
    /// -y.
    Down,
    /// +y.
    Up,
    /// -z.
    North,
    /// +z.
    South,
    /// -x.
    West,
    /// +x.
    East,
}

impl CommandBlockFace {
    fn named(name: &str) -> Option<Self> {
        Some(match name {
            "down" => Self::Down,
            "up" => Self::Up,
            "north" => Self::North,
            "south" => Self::South,
            "west" => Self::West,
            "east" => Self::East,
            _ => return None,
        })
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Down => "down",
            Self::Up => "up",
            Self::North => "north",
            Self::South => "south",
            Self::West => "west",
            Self::East => "east",
        }
    }

    /// The block this way of `at`.
    #[must_use]
    pub const fn from(self, at: BlockPos) -> BlockPos {
        let BlockPos { x, y, z } = at;
        let (x, y, z) = match self {
            Self::Down => (x, y - 1, z),
            Self::Up => (x, y + 1, z),
            Self::North => (x, y, z - 1),
            Self::South => (x, y, z + 1),
            Self::West => (x - 1, y, z),
            Self::East => (x + 1, y, z),
        };
        BlockPos { x, y, z }
    }

    /// The block the other way of `at`.
    #[must_use]
    pub const fn behind(self, at: BlockPos) -> BlockPos {
        match self {
            Self::Down => Self::Up,
            Self::Up => Self::Down,
            Self::North => Self::South,
            Self::South => Self::North,
            Self::West => Self::East,
            Self::East => Self::West,
        }
        .from(at)
    }

    /// The yaw that a command of the block looks along, as vanilla gives it.
    pub(crate) const fn yaw(self) -> f32 {
        match self {
            Self::South => 0.0,
            Self::West => 90.0,
            Self::North => 180.0,
            Self::East | Self::Down | Self::Up => -90.0,
        }
    }
}

/// A command block as its state says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandBlockState {
    /// Impulse, chain or repeating.
    pub mode: CommandBlockMode,
    /// Where its chain goes on.
    pub facing: CommandBlockFace,
    /// Whether it runs only after the block behind it succeeded.
    pub conditional: bool,
}

impl CommandBlockState {
    /// The state of a name such as `minecraft:command_block[conditional=false,facing=up]`.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        let (block, properties) = name.split_once('[').unwrap_or((name, ""));
        let mode = match block {
            "minecraft:command_block" => CommandBlockMode::Impulse,
            "minecraft:chain_command_block" => CommandBlockMode::Chain,
            "minecraft:repeating_command_block" => CommandBlockMode::Repeating,
            _ => return None,
        };
        let mut state = Self {
            mode,
            facing: CommandBlockFace::North,
            conditional: false,
        };
        for pair in properties.trim_end_matches(']').split(',') {
            match pair.split_once('=') {
                Some(("facing", v)) => state.facing = CommandBlockFace::named(v)?,
                Some(("conditional", v)) => state.conditional = v == "true",
                _ => {}
            }
        }
        Some(state)
    }

    /// The name of the state.
    #[must_use]
    pub fn name(self) -> String {
        let block = match self.mode {
            CommandBlockMode::Impulse => "command_block",
            CommandBlockMode::Chain => "chain_command_block",
            CommandBlockMode::Repeating => "repeating_command_block",
        };
        let (conditional, facing) = (self.conditional, self.facing.name());
        format!("minecraft:{block}[conditional={conditional},facing={facing}]")
    }
}

/// The keys of the block entity. Those of `fallow:` say why a tick was scheduled.
pub(super) mod key {
    pub const COMMAND: &str = "Command";
    pub const SUCCESS: &str = "SuccessCount";
    pub const TRACK: &str = "TrackOutput";
    pub const OUTPUT: &str = "LastOutput";
    pub const AUTO: &str = "auto";
    pub const POWERED: &str = "powered";
    pub const CONDITION: &str = "conditionMet";
    pub const UPDATE_LAST: &str = "UpdateLastExecution";
    pub const LAST: &str = "LastExecution";
    /// A tick that runs the block is on its way.
    pub const DUE: &str = "fallow:due";
    /// The tick that is on its way only tells the comparators.
    pub const QUIET: &str = "fallow:quiet";
}

pub(super) fn flag(data: &Compound, key: &str) -> bool {
    data.get(key).and_then(Tag::int).is_some_and(|v| v != 0)
}

pub(super) fn set_flag(data: &mut Compound, key: &str, on: bool) {
    data.insert(key.into(), Tag::Byte(on.into()));
}

pub(super) fn command(data: &Compound) -> &str {
    match data.get(key::COMMAND) {
        Some(Tag::String(command)) => command,
        _ => "",
    }
}
