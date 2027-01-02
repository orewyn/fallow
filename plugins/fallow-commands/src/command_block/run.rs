//! When a command block runs, and what its command gives.

use alloc::collections::BTreeMap;

use orewyn::cmd::Ran;
use orewyn::events::{CommandBlockMode, CommandHeard, CommandSource};
use orewyn::nbt::{Compound, Tag};
use orewyn::prelude::*;

use super::block::{command, flag, key, set_flag};
use super::chain::{Chain, Sent, max_length};
use super::kept::Kept;
use super::{CommandBlockState, Site};

/// How many answers a chain waits for inside one another before it goes on in the next tick.
// ponytail: the instance runs commands at most 32 deep, and an answer counts as one.
// Upgrade path: Orewyn gives an answer without nesting it.
const NESTED: u32 = 30;
/// The most commands whose answer is awaited. One that the instance refused has none.
const AWAITED: usize = 65_536;

/// A command that runs.
#[derive(Debug)]
pub(super) struct Pending {
    world: String,
    at: BlockPos,
    /// The chain that waits for this answer.
    pub(super) then: Option<Chain>,
}

/// The commands of command blocks that run, and the chains that wait for them.
#[derive(Debug, Default)]
pub struct CommandBlocks {
    next: u32,
    pub(super) running: BTreeMap<u32, Pending>,
    /// Chains that go on in the next tick, with their world.
    pub(super) later: Vec<(String, Chain)>,
    pub(super) kept: Kept,
}

impl CommandBlocks {
    /// The scheduled tick of a command block, with the ID of its world.
    ///
    /// # Errors
    ///
    /// When the instance refuses a read or a write.
    pub fn tick(&mut self, site: &mut dyn Site, world: &str, at: BlockPos) -> Result<(), Error> {
        let Some(state) = site.state(at) else {
            return Ok(());
        };
        let mut data = self.kept.data(site, at);
        if flag(&data, key::QUIET) {
            set_flag(&mut data, key::QUIET, false);
            return self.kept.write(site, at, data);
        }
        set_flag(&mut data, key::DUE, false);
        let met = flag(&data, key::CONDITION);
        match state.mode {
            CommandBlockMode::Chain => return self.kept.write(site, at, data),
            CommandBlockMode::Repeating => {
                self.mark_condition(site, at, state, &mut data);
                if flag(&data, key::POWERED) || flag(&data, key::AUTO) {
                    set_flag(&mut data, key::DUE, true);
                    site.schedule(at)?;
                }
            }
            CommandBlockMode::Impulse => {}
        }
        if !met {
            if state.conditional {
                return self.fail(site, at, data);
            }
            return self.kept.write(site, at, data);
        }
        let mut sent = Sent::default();
        let tag = self.execute(site, world, at, state, data)?;
        sent.add(at, tag);
        let chain = Chain {
            at,
            facing: state.facing,
            left: max_length(site),
            nested: 0,
        };
        self.walk(site, world, chain, sent)
    }

    /// Runs the command of one block, and returns the tag of its answer.
    pub(super) fn execute(
        &mut self,
        site: &mut dyn Site,
        world: &str,
        at: BlockPos,
        state: CommandBlockState,
        mut data: Compound,
    ) -> Result<Option<u32>, Error> {
        let now = site.world();
        let now = site.ctx().game_time(now)?;
        data.insert(key::LAST.into(), Tag::Long(now.cast_signed()));
        data.remove(key::OUTPUT);
        let line = command(&data).to_owned();
        let works = rule(site, "command_blocks_work");
        let easter = line.eq_ignore_ascii_case("Searge");
        if easter {
            data.insert(key::OUTPUT.into(), Tag::String("#itzlipofutzli".into()));
        }
        data.insert(key::SUCCESS.into(), Tag::Int(easter.into()));
        tell(site, &mut data, at)?;
        self.kept.write(site, at, data)?;
        if easter || !works || line.is_empty() {
            return Ok(None);
        }
        self.next = self.next.wrapping_add(1).max(1);
        let tag = self.next;
        let heard = if rule(site, "command_block_output") {
            CommandHeard::All
        } else {
            CommandHeard::Nothing
        };
        let centre = [at.x, at.y, at.z].map(|v| f64::from(v) + 0.5);
        let source = CommandSource {
            position: centre.into(),
            rotation: [state.facing.yaw(), 0.0].into(),
            heard,
            ..CommandSource::server(world)
        };
        site.ctx().run_command(&source, &line, tag)?;
        if self.running.len() >= AWAITED {
            self.running.pop_first();
        }
        let pending = Pending {
            world: world.into(),
            at,
            then: None,
        };
        self.running.insert(tag, pending);
        Ok(Some(tag))
    }

    /// The ID of the world of the command with this tag, if it is one of these.
    #[must_use]
    pub fn world_of(&self, tag: u32) -> Option<&str> {
        self.running.get(&tag).map(|p| p.world.as_str())
    }

    /// Keeps what a command gave, and goes on with the chain that waited for it.
    ///
    /// # Errors
    ///
    /// When the instance refuses a read or a write.
    pub fn ran(&mut self, site: &mut dyn Site, ran: &Ran) -> Result<(), Error> {
        let Some(pending) = self.running.remove(&ran.tag) else {
            return Ok(());
        };
        let at = pending.at;
        if site.state(at).is_some() {
            let mut data = self.kept.data(site, at);
            // A command that forks counts as one success.
            data.insert(key::SUCCESS.into(), Tag::Int(ran.success().into()));
            if flag(&data, key::TRACK) && !ran.output.is_empty() {
                data.insert(key::OUTPUT.into(), Tag::String(ran.output.clone()));
            }
            tell(site, &mut data, at)?;
            self.kept.write(site, at, data)?;
        }
        let Some(mut chain) = pending.then else {
            return Ok(());
        };
        chain.nested += 1;
        if chain.nested < NESTED {
            return self.walk(site, &pending.world, chain, Sent::default());
        }
        chain.nested = 0;
        self.later.push((pending.world, chain));
        site.ctx().after(Self::LATER, 1)
    }
}

/// Schedules the tick that tells the comparators of the block, and that does only that
/// where no run is on its way.
pub(super) fn tell(site: &mut dyn Site, data: &mut Compound, at: BlockPos) -> Result<(), Error> {
    if !flag(data, key::DUE) {
        set_flag(data, key::QUIET, true);
    }
    site.schedule(at)
}

/// Whether the game rule `name` of the blocks' world is on.
pub(super) fn rule(site: &mut dyn Site, name: &str) -> bool {
    let world = site.world();
    site.ctx()
        .game_rule(world, name)
        .is_ok_and(|value| value == "true")
}
