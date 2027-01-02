//! Changes whose hooks run before they return, as in vanilla.

use orewyn::blocks::{Level, React, Reaction};
use orewyn::chunks::behaviour::Pos;
use orewyn::prelude::*;

use super::{DEPTH, Ground};
use crate::rules::{Engine, Memory};

/// The plugin while one of its changes is made.
struct Inside<'a> {
    ctx: &'a mut Ctx,
    engine: &'a Engine,
    memory: &'a mut Memory,
    depth: u32,
    /// Where a piston moves the block away.
    moved: Option<Pos>,
}

impl React for Inside<'_> {
    fn react(&mut self, level: &mut Level<'_>, reaction: Reaction) {
        let engine = self.engine;
        let mut ground = Ground::new(self.ctx, level, engine, self.memory);
        ground.depth = self.depth;
        match reaction {
            Reaction::NeighbourChanged { at, source } => ground.told(at.into(), source.0),
            Reaction::ShapeChanged { at, side } => ground.reshape(at.into(), side),
            // Only an event of a player says that a block was placed by hand.
            Reaction::Placed { at, old } => ground.placed(engine, at.into(), old.0, false),
            Reaction::Removed { at, old } => {
                let moved = self.moved == Some(at.into());
                ground.gone(at.into(), old.0, moved);
            }
            _ => {}
        }
        ground.drain();
    }
}

impl Ground<'_, '_> {
    /// Makes one change, which moves away the block at `moved`, if any. Past [`DEPTH`] its hooks wait for the next call, so the stack of the
    /// plugin holds.
    pub(super) fn in_order(
        &mut self,
        moved: Option<Pos>,
        change: impl FnOnce(&mut Level<'_>) -> Result<(), Error>,
    ) {
        let level = self.level.get_mut();
        let done = if self.depth < DEPTH {
            let mut inside = Inside {
                ctx: self.ctx,
                engine: self.engine,
                memory: self.memory,
                depth: self.depth + 1,
                moved,
            };
            level.in_order(&mut inside, change)
        } else {
            change(level)
        };
        self.report(done);
    }
}
