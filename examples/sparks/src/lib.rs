//! A plugin whose magma block throws sparks when it is used: what lies near it catches fire, as
//! it would near lava. It links the rules of `fallow:fire` as a library, so it works with or
//! without that plugin.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use fallow_fire::Fire;
use orewyn::blocks::ItemCost;
use orewyn::blocks::{BlockUse, Level};
use orewyn::prelude::*;

/// The plugin of the example.
#[orewyn::plugin]
#[derive(Default)]
struct Sparks {
    /// Keeps the vanilla data that it read, for the next use.
    fire: Fire,
}

#[orewyn::handlers]
impl Sparks {
    #[orewyn::tick]
    fn watch(&mut self, ctx: &mut Ctx) {
        self.fire.watch(ctx);
    }

    #[orewyn::use_block]
    #[allow(clippy::unnecessary_wraps, reason = "the signature of the handler")]
    fn throw(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        _used: BlockUse,
        _item: &str,
    ) -> Option<ItemCost> {
        self.fire.random_tick(ctx, level, at);
        Some(ItemCost::Keep)
    }
}
