//! A plugin whose gold block jumps away from a hand that uses it, as a dragon egg does. It links
//! the rules of `fallow:block-uses` as a library, so it works with or without that plugin.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use orewyn::blocks::{BlockUse, ItemCost, Level};
use orewyn::prelude::*;

/// The plugin of the example.
#[orewyn::plugin]
#[derive(Default)]
struct RestlessGold;

#[orewyn::handlers]
impl RestlessGold {
    #[orewyn::use_block]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn flee(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        _used: BlockUse,
        _item: &str,
    ) -> Option<ItemCost> {
        let took = {
            fallow_block_uses::jump(ctx, level.world(), at).unwrap_or_else(|e| {
                ctx.warn(format!("could not move the gold: {e}"));
                false
            })
        };
        took.then_some(ItemCost::Keep)
    }
}
