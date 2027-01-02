//! The scheduled ticks that still wait, as far as the plugin can tell.

use alloc::collections::BTreeMap;

use orewyn::chunks::behaviour::Pos;

/// Orewyn says nothing of a tick that it dropped because the block changed before it was due,
/// so a tick counts only for its block and only until it is due, as in vanilla.
#[derive(Default)]
pub(crate) struct Waiting(BTreeMap<Pos, (u32, u64)>);

impl Waiting {
    /// Whether a tick of `block` at `pos` is due after the game time `now`.
    pub(crate) fn has(&self, pos: Pos, block: u32, now: u64) -> bool {
        let tick = self.0.get(&pos);
        tick.is_some_and(|&(of, due)| of == block && due > now)
    }

    /// Records a tick. One that already waits stays as it is, as in Orewyn's queue.
    pub(crate) fn add(&mut self, pos: Pos, block: u32, now: u64, delay: u32) {
        if !self.has(pos, block, now) {
            self.0
                .insert(pos, (block, now.saturating_add(u64::from(delay))));
        }
    }

    /// The tick at `pos` ran.
    pub(crate) fn ran(&mut self, pos: Pos) {
        self.0.remove(&pos);
    }
}
