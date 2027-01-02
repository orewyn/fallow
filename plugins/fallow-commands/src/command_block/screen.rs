//! What placing, powering and the screen do to a command block.

use orewyn::events::{CommandBlockMode, CommandHolder};
use orewyn::nbt::{Compound, Tag};
use orewyn::prelude::*;

use super::block::{command, flag, key, set_flag};
use super::run::rule;
use super::{CommandBlockState, CommandBlocks, Site};

/// A block entity with what vanilla gives a new one.
fn complete(data: &mut Compound, track: bool, auto: bool) {
    let defaults = [
        ("id", Tag::String("minecraft:command_block".into())),
        (key::COMMAND, Tag::String(String::new())),
        (key::SUCCESS, Tag::Int(0)),
        (key::TRACK, Tag::Byte(track.into())),
        (key::AUTO, Tag::Byte(auto.into())),
        (key::POWERED, Tag::Byte(0)),
        (key::CONDITION, Tag::Byte(0)),
        (key::UPDATE_LAST, Tag::Byte(1)),
    ];
    for (name, value) in defaults {
        data.entry(name.into()).or_insert(value);
    }
}

impl CommandBlocks {
    /// Marks the condition and schedules the tick that runs the block.
    fn trigger(
        &self,
        site: &mut dyn Site,
        at: BlockPos,
        state: CommandBlockState,
        data: &mut Compound,
    ) -> Result<(), Error> {
        self.mark_condition(site, at, state, data);
        set_flag(data, key::DUE, true);
        set_flag(data, key::QUIET, false);
        site.schedule(at)
    }

    /// A command block was set at `at`, by a player or not. A chain block that a player
    /// places is always active, and one that comes with `auto` runs by itself, as vanilla's.
    ///
    /// # Errors
    ///
    /// When the instance refuses a read or a write.
    pub fn placed(
        &mut self,
        site: &mut dyn Site,
        at: BlockPos,
        powered: bool,
        by_hand: bool,
    ) -> Result<(), Error> {
        let Some(state) = site.state(at) else {
            return Ok(());
        };
        let mut data = self.kept.data(site, at);
        if by_hand && !data.contains_key(key::COMMAND) {
            let track = rule(site, "send_command_feedback");
            complete(&mut data, track, state.mode == CommandBlockMode::Chain);
            self.kept.write(site, at, data.clone())?;
        }
        let idle = !flag(&data, key::DUE) && !flag(&data, key::POWERED);
        if idle && flag(&data, key::AUTO) && state.mode != CommandBlockMode::Chain {
            self.trigger(site, at, state, &mut data)?;
            self.kept.write(site, at, data)?;
        }
        self.powered(site, at, powered)
    }

    /// A command block was set at `at`, or a signal next to it changed: `powered` is whether
    /// it has one now. A block that gains a signal runs, unless it runs by itself or is a
    /// chain.
    ///
    /// # Errors
    ///
    /// When the instance refuses a read or a write.
    pub fn powered(
        &mut self,
        site: &mut dyn Site,
        at: BlockPos,
        powered: bool,
    ) -> Result<(), Error> {
        let Some(state) = site.state(at) else {
            return Ok(());
        };
        let mut data = self.kept.data(site, at);
        let new = !data.contains_key(key::COMMAND);
        if new {
            complete(&mut data, true, false);
        }
        if flag(&data, key::POWERED) == powered {
            return if new {
                self.kept.write(site, at, data)
            } else {
                Ok(())
            };
        }
        set_flag(&mut data, key::POWERED, powered);
        if powered && !flag(&data, key::AUTO) && state.mode != CommandBlockMode::Chain {
            self.trigger(site, at, state, &mut data)?;
        }
        self.kept.write(site, at, data)
    }

    /// Keeps what an operator set on the screen of a command block, and returns the command.
    /// The block of another mode takes the place of the old one, with its facing.
    ///
    /// # Errors
    ///
    /// When the instance refuses a read or a write.
    pub fn set(
        &mut self,
        site: &mut dyn Site,
        holder: CommandHolder,
        line: &str,
        track: bool,
    ) -> Result<Option<String>, Error> {
        let CommandHolder::Block {
            pos,
            mode,
            conditional,
            always_active,
        } = holder
        else {
            return Ok(None);
        };
        let Some(old) = site.state(pos) else {
            return Ok(None);
        };
        let state = CommandBlockState {
            mode,
            conditional,
            ..old
        };
        if state != old {
            let world = site.world();
            let block = site.ctx().block_state(&state.name())?;
            site.ctx().set_blocks(world, &[(pos, block)], false)?;
        }
        let mut data = self.kept.data(site, pos);
        complete(&mut data, track, false);
        data.insert(key::COMMAND.into(), Tag::String(line.into()));
        set_flag(&mut data, key::TRACK, track);
        if !track {
            data.remove(key::OUTPUT);
        }
        let turned_on = always_active && !flag(&data, key::AUTO);
        set_flag(&mut data, key::AUTO, always_active);
        let idle = !flag(&data, key::POWERED) && mode != CommandBlockMode::Chain;
        let repeats = mode == CommandBlockMode::Repeating
            && old.mode != mode
            && (always_active || flag(&data, key::POWERED));
        if turned_on && idle || repeats {
            self.trigger(site, pos, state, &mut data)?;
        }
        let said = Some(command(&data).to_owned()).filter(|c| !c.is_empty());
        self.kept.write(site, pos, data)?;
        Ok(said)
    }
}
