//! The block ticks that wait, such as that of a repeater on its way, copied as vanilla
//! copies them: those of blocks and none of fluids.

use alloc::collections::BTreeMap;

use orewyn::blocks::ScheduledTick;
use orewyn::prelude::*;

use super::{Kinds, Side};

/// The ticks of `source` at their places in `target`. `picked` are the indices of the copied
/// blocks, in order. Vanilla copies the tick of a block that the filter leaves too, and it
/// acts only if the block at its place is the one that it is for.
pub(super) fn copied(
    ctx: &mut Ctx,
    kinds: &mut Kinds,
    source: &Side,
    target: &Side,
    picked: &[usize],
) -> Result<Vec<ScheduledTick>, Error> {
    let waiting = ctx.scheduled_ticks(source.world, &source.chunks)?;
    let indices: BTreeMap<[i32; 3], usize> = source.positions.iter().copied().zip(0..).collect();
    let mut copied = Vec::new();
    for tick in waiting.into_iter().filter(|t| !t.fluid) {
        let Some(&i) = indices.get(&<[i32; 3]>::from(tick.at)) else {
            continue;
        };
        let (Some(&at), Some(&from), Some(&to)) = (
            target.positions.get(i),
            source.states.get(i),
            target.states.get(i),
        ) else {
            continue;
        };
        if picked.binary_search(&i).is_err() {
            // A block that stays gets the tick only if it is of the source's kind.
            let name = kinds.of(ctx, from)?.name.clone();
            if kinds.of(ctx, to)?.name != name {
                continue;
            }
        }
        copied.push(ScheduledTick {
            at: at.into(),
            ..tick
        });
    }
    Ok(copied)
}
