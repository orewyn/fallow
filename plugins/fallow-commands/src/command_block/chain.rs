//! The chain behind a command block, and the conditions of its blocks.
//!
//! The instance answers a command after the call that asked for it. A chain is therefore sent
//! up to the first block whose condition depends on an answer that is still to come, and goes
//! on when that answer arrives, in the same tick.

use alloc::format;

use orewyn::events::CommandBlockMode;
use orewyn::nbt::{Compound, Tag};
use orewyn::prelude::*;

use super::block::{flag, key, set_flag};
use super::run::tell;
use super::{CommandBlockFace, CommandBlockState, CommandBlocks, Site};

/// A chain that goes on after the block at `at`.
#[derive(Debug)]
pub(super) struct Chain {
    pub(super) at: BlockPos,
    pub(super) facing: CommandBlockFace,
    pub(super) left: u32,
    pub(super) nested: u32,
}

/// The commands that a walk along a chain sent and has no answer for.
#[derive(Default)]
pub(super) struct Sent {
    last: Option<u32>,
    at: Vec<BlockPos>,
}

impl Sent {
    pub(super) fn add(&mut self, at: BlockPos, tag: Option<u32>) {
        if let Some(tag) = tag {
            self.last = Some(tag);
            self.at.push(at);
        }
    }
}

impl CommandBlocks {
    /// The name of the timer after which [`Self::resume`] goes on.
    pub const LATER: &'static str = "command-block-chains";

    /// Goes along a chain until its end, or until it has to wait.
    pub(super) fn walk(
        &mut self,
        site: &mut dyn Site,
        world: &str,
        mut chain: Chain,
        mut sent: Sent,
    ) -> Result<(), Error> {
        while chain.left > 0 {
            let at = chain.facing.from(chain.at);
            let Some(state) = site.state(at) else {
                return Ok(());
            };
            if state.mode != CommandBlockMode::Chain {
                return Ok(());
            }
            let mut data = self.kept.data(site, at);
            if flag(&data, key::POWERED) || flag(&data, key::AUTO) {
                if state.conditional
                    && sent.at.contains(&state.facing.behind(at))
                    && let Some(pending) = sent.last.and_then(|t| self.running.get_mut(&t))
                {
                    pending.then = Some(chain);
                    return Ok(());
                }
                if self.mark_condition(site, at, state, &mut data) {
                    if ran_this_tick(site, &data)? {
                        return Ok(());
                    }
                    let tag = self.execute(site, world, at, state, data)?;
                    sent.add(at, tag);
                } else if state.conditional {
                    self.fail(site, at, data)?;
                }
            }
            (chain.at, chain.facing) = (at, state.facing);
            chain.left -= 1;
        }
        site.ctx()
            .warn("a command block chain passed max_command_sequence_length");
        Ok(())
    }

    /// Keeps whether the block meets its condition now: a conditional one does when the
    /// command block behind it succeeded.
    pub(super) fn mark_condition(
        &self,
        site: &mut dyn Site,
        at: BlockPos,
        state: CommandBlockState,
        data: &mut Compound,
    ) -> bool {
        let behind = state.facing.behind(at);
        let met = !state.conditional
            || site.state(behind).is_some()
                && self
                    .kept
                    .data(site, behind)
                    .get(key::SUCCESS)
                    .and_then(Tag::int)
                    .is_some_and(|count| count > 0);
        set_flag(data, key::CONDITION, met);
        met
    }

    /// A conditional block whose condition is not met gives no signal.
    pub(super) fn fail(
        &mut self,
        site: &mut dyn Site,
        at: BlockPos,
        mut data: Compound,
    ) -> Result<(), Error> {
        data.insert(key::SUCCESS.into(), Tag::Int(0));
        tell(site, &mut data, at)?;
        self.kept.write(site, at, data)
    }

    /// The worlds with a chain that waits for the next tick.
    #[must_use]
    pub fn waiting_worlds(&self) -> Vec<String> {
        self.later.iter().map(|(world, _)| world.clone()).collect()
    }

    /// Goes on with the chains of `world` that waited for the next tick.
    ///
    /// # Errors
    ///
    /// When the instance refuses a read or a write.
    pub fn resume(&mut self, site: &mut dyn Site, world: &str) -> Result<(), Error> {
        let (now, rest): (Vec<_>, Vec<_>) = core::mem::take(&mut self.later)
            .into_iter()
            .partition(|(w, _)| w == world);
        self.later = rest;
        for (_, chain) in now {
            self.walk(site, world, chain, Sent::default())?;
        }
        Ok(())
    }
}

fn ran_this_tick(site: &mut dyn Site, data: &Compound) -> Result<bool, Error> {
    let once = data.get(key::UPDATE_LAST).and_then(Tag::int) != Some(0);
    let last = data.get(key::LAST).and_then(Tag::int);
    let world = site.world();
    let now = site.ctx().game_time(world)?.cast_signed();
    Ok(once && last == Some(now))
}

pub(super) fn max_length(site: &mut dyn Site) -> u32 {
    let world = site.world();
    let value = site.ctx().game_rule(world, "max_command_sequence_length");
    match value.map(|v| v.parse()) {
        Ok(Ok(length)) => length,
        other => {
            site.ctx().warn(format!(
                "max_command_sequence_length is not a length: {other:?}"
            ));
            0
        }
    }
}
