//! A piece's frame with what it writes into, so that a room reads as its list of blocks.

use super::{BoxSpec, Ctx, Frame, Pos, Site, State};
use alloc::vec::Vec;

/// The writers of [`Frame`] for one chunk, by block name.
pub struct Brush<'f, 'c, 'a> {
    /// The frame of the piece.
    pub frame: &'f Frame,
    /// What it places into.
    pub ctx: &'c mut Ctx<'a>,
    /// The chunk being decorated.
    pub site: &'c Site,
}

impl Brush<'_, '_, '_> {
    /// The default state of a block with `properties` set.
    #[must_use]
    pub fn state(&self, name: &str, properties: &[(&str, &str)]) -> State {
        let registry = &self.ctx.region.shared.registry;
        let start = registry.default_state(name).unwrap_or_default();
        properties
            .iter()
            .fold(start, |s, (key, value)| registry.with(s, key, value))
    }

    /// [`Self::state`] with each of `sides` joined, as fences and iron bars are.
    #[must_use]
    pub(crate) fn joined(&self, name: &str, sides: &[&str]) -> State {
        let on: Vec<_> = sides.iter().map(|side| (*side, "true")).collect();
        self.state(name, &on)
    }

    /// Places one block.
    pub fn set(&mut self, state: State, at: Pos) {
        self.frame.place(self.ctx, self.site, state, at);
    }

    /// A box with one state for edge and inside.
    pub fn fill(&mut self, state: State, min: Pos, max: Pos) {
        let spec = BoxSpec(min, max);
        self.frame
            .fill_box(self.ctx, self.site, spec, (state, state), false);
    }

    /// [`Self::fill`] with cave air.
    pub fn hollow(&mut self, min: Pos, max: Pos) {
        let air = self.state("minecraft:cave_air", &[]);
        self.fill(air, min, max);
    }
}
