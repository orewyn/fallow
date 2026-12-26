//! What the rules read of the ticking block, over the public SDK.

use alloc::collections::BTreeMap;
use alloc::format;

use orewyn::blocks::Level;
use orewyn::prelude::*;

/// The names of the states that were asked for, so each costs one call to the host.
pub(crate) type Names = BTreeMap<u32, String>;

/// The block that ticks and the blocks around it.
pub(crate) struct Cx<'a, 'l> {
    pub ctx: &'a mut Ctx,
    pub level: &'a mut Level<'l>,
    pub names: &'a mut Names,
    pub pos: BlockPos,
}

impl Cx<'_, '_> {
    /// The block and its properties, such as `minecraft:cut_copper_slab[type=top,...]`.
    pub fn text(&mut self, at: BlockPos) -> Option<&str> {
        let state = self.level.get(at)?;
        if !self.names.contains_key(&state.0) {
            let name = self.ctx.block_state_name(state).ok()?;
            self.names.insert(state.0, name);
        }
        self.names.get(&state.0).map(String::as_str)
    }

    /// The name of the block at `at`; air where nothing is loaded.
    pub fn name(&mut self, at: BlockPos) -> &str {
        let text = self.text(at).unwrap_or("minecraft:air");
        text.split('[').next().unwrap_or(text)
    }

    /// The state of `block` with the properties of the block at `at`.
    pub fn like(&mut self, at: BlockPos, block: &str) -> Option<BlockState> {
        let text = self.text(at)?;
        let properties = text.find('[').and_then(|i| text.get(i..)).unwrap_or("");
        let other = format!("{block}{properties}");
        self.ctx.block_state(&other).ok()
    }
}
