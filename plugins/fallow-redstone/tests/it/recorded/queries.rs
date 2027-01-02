//! What a watch holds, from what the player saw. A client is not told the signal at a position,
//! so the rules of the plugin say it from the blocks around.

use std::collections::BTreeMap;
use std::path::PathBuf;

use fallow_redstone::redstone::RedstoneLive;
use orewyn::chunks::BlockRegistry;
use orewyn::chunks::behaviour::{
    BlockLevel, BlockView, Effect, Flags, Moving, Pos as At, Pressing, Side, TorchToggles, TouchBox,
};
use orewyn::chunks::ticks::TickPriority;
use serde_json::Value;

use super::case::{Pos, toward};

/// The states that the player saw after one tick.
pub(crate) type Seen = BTreeMap<Pos, String>;

/// The positions that the signal at `at` and above it depend on: two blocks around each.
pub(crate) fn around(at: Pos) -> Vec<Pos> {
    let mut all = Vec::new();
    for x in -2_i32..=2 {
        for y in -2_i32..=3 {
            for z in -2_i32..=2 {
                if x.abs() + (y - y.clamp(0, 1)).abs() + z.abs() <= 2 {
                    all.push([at[0] + x, at[1] + y, at[2] + z]);
                }
            }
        }
    }
    all
}

pub(crate) struct Rules {
    live: RedstoneLive,
    blocks: BlockRegistry,
}

impl Rules {
    pub(crate) fn load() -> Self {
        let own = || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/vanilla");
        let data = std::env::var_os("OREWYN_DATA_DIR").map_or_else(own, PathBuf::from);
        let data = data.join("26.4.1");
        let (live, blocks) = fallow_redstone::vanilla(data.to_str().unwrap()).unwrap();
        Self { live, blocks }
    }

    /// What the watch `kind` at `at` holds.
    pub(crate) fn answer(&self, kind: &str, at: Pos, seen: &Seen) -> Value {
        match kind {
            "state" => seen[&at].clone().into(),
            // No piston moves without the core's rules, so a moving block is only told apart.
            "moving" => {
                let moving = seen[&at].starts_with("minecraft:moving_piston");
                moving.then(|| seen[&at].clone()).into()
            }
            "output" => output(seen, at),
            "signal" => {
                let mut level = Still { rules: self, seen };
                self.live.best_neighbor_signal(&mut level, at).into()
            }
            "quasi" => {
                let mut level = Still { rules: self, seen };
                self.live.has_quasi_signal(&mut level, at).into()
            }
            other => panic!("unknown watch {other}"),
        }
    }

    fn state_id(&self, text: &str) -> u32 {
        let (name, rest) = text.split_once('[').unwrap_or((text, ""));
        let pairs: Vec<(&str, &str)> = rest
            .trim_end_matches(']')
            .split(',')
            .filter_map(|pair| pair.split_once('='))
            .collect();
        self.blocks.state_id(name, &pairs).unwrap()
    }
}

/// The output of the comparator at `at`: the power of the dust in front of it. Without dust,
/// only that it gives none can be seen.
fn output(seen: &Seen, at: Pos) -> Value {
    let front = &seen[&toward(at, "east", 1)];
    if front.starts_with("minecraft:redstone_wire") {
        return power(front).into();
    }
    seen[&at].contains("powered=false").then_some(0).into()
}

fn power(dust: &str) -> u8 {
    let (_, power) = dust.split_once("power=").unwrap();
    let end = power.find([',', ']']).unwrap();
    power[..end].parse().unwrap()
}

/// The world as the player saw it, which only answers. What was not looked at is air.
struct Still<'a> {
    rules: &'a Rules,
    seen: &'a Seen,
}

impl BlockView for Still<'_> {
    fn state(&self, pos: At) -> Option<u32> {
        let at: orewyn::chunks::BlockPos = pos.into();
        let state = self.seen.get(&[at.x, at.y, at.z]);
        Some(state.map_or(0, |state| self.rules.state_id(state)))
    }
}

impl BlockLevel for Still<'_> {
    fn set(&mut self, _pos: At, _state: u32, _flags: Flags) {}
    fn update_neighbours(&mut self, _pos: At, _block: u32, _except: Option<Side>) {}
    fn notify(&mut self, _pos: At, _block: u32) {}
    fn shape_update(&mut self, _pos: At, _side: Side) {}
    fn schedule_tick(&mut self, _pos: At, _block: u32, _delay: u32, _priority: TickPriority) {}
    fn block_event(&mut self, _pos: At, _block: u32, _id: u8, _param: u8) {}
    fn destroy(&mut self, _pos: At) {}
    fn play(&mut self, _pos: At, _effect: Effect) {}
    fn has_tick(&self, _pos: At, _block: u32) -> bool {
        false
    }
    fn game_time(&self) -> u64 {
        0
    }
    fn torch_toggles(&mut self) -> &mut TorchToggles {
        unreachable!("a query toggles no torch")
    }
    fn comparator_output(&self, _pos: At) -> u8 {
        0
    }
    fn set_comparator_output(&mut self, _pos: At, _output: u8) {}
    fn entities_on(&self, _pos: At, _area: TouchBox, _kind: Pressing) -> u32 {
        0
    }
    fn height(&self) -> (i32, i32) {
        (-64, 319)
    }
    fn in_tick(&self) -> bool {
        false
    }
    fn will_tick(&self, _pos: At) -> bool {
        false
    }
    fn shaped(&mut self, _pos: At, state: u32) -> u32 {
        state
    }
    fn dried(&self, state: u32) -> u32 {
        state
    }
    fn dispense(&mut self, _pos: At) {}
    fn moving(&self, _pos: At) -> Option<Moving> {
        None
    }
    fn set_moving(&mut self, _pos: At, _moving: Moving) {}
    fn remove_moving(&mut self, _pos: At) {}
    fn push_entities(&mut self, _pos: At, _moving: &Moving, _progress: f32) {}
    fn drop_resources(&mut self, _pos: At, _state: u32) {}
    fn container_signal(&self, _pos: At) -> Option<u8> {
        None
    }
    fn openers(&self, _pos: At) -> u32 {
        0
    }
    fn playing(&self, _pos: At) -> bool {
        false
    }
}
