//! What burns melts the powder snow that puts it out.

use orewyn::blocks::Level;
use orewyn::prelude::*;

/// Vanilla's melting of the powder snow that put a burning player, mob or arrow out: the snow
/// goes without drops, if who burnt `may_interact` with it.
pub fn doused(ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, may_interact: bool) {
    if !may_interact {
        return;
    }
    let melted = ctx
        .block_state("minecraft:air")
        .and_then(|air| level.set(at, air));
    if let Err(e) = melted {
        ctx.warn(format!("could not melt the powder snow: {e}"));
    }
}
