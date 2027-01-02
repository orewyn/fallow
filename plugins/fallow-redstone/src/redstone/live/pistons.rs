//! What the engine's pistons add to the running world.

use orewyn::chunks::behaviour::{BlockLevel, Pistons, Pos};

use super::RedstoneLive;

impl RedstoneLive {
    /// Pistons sound and clients play their block events.
    #[must_use]
    pub fn with_pistons(mut self, pistons: Option<Pistons>) -> Self {
        self.pistons = pistons;
        self
    }

    /// Whether the block event `id` of the piston at `pos` moves it, before it does.
    pub fn piston_moves(&self, level: &mut dyn BlockLevel, pos: Pos, id: u8) -> bool {
        self.engine.piston_moves(&self.host(level), pos.into(), id)
    }
}
