//! Sets the copper chest that a copper golem leaves, and joins it to one beside it.

use orewyn::blocks::Level;
use orewyn::prelude::*;

use super::copper::{Chest, Side, join, property};
use super::pattern::Pos;
use super::{at, name_of};

/// A chest beside the new one that it joins: where it is, which side and its block.
struct Partner {
    at: BlockPos,
    side: Side,
    chest: Chest,
    waterlogged: String,
}

/// A single copper chest beside `place` that faces the same way, which the player of the call
/// may change.
fn partner(
    ctx: &Ctx,
    level: &mut Level<'_>,
    place: Pos,
    facing: &str,
) -> Result<Option<Partner>, Error> {
    for side in [Side::Clockwise, Side::CounterClockwise] {
        let step = side.step(facing);
        let beside = at(core::array::from_fn(|a| place[a] + step[a]));
        let Some(state) = level.get(beside) else {
            continue;
        };
        let name = name_of(ctx, state)?;
        if !ctx.block_tagged(&name, "minecraft:copper_chests")? {
            continue;
        }
        let full = ctx.block_state_name(state)?;
        if property(&full, "type") == "single"
            && property(&full, "facing") == facing
            && level.can_change(beside)?
        {
            return Ok(Some(Partner {
                at: beside,
                side,
                chest: Chest(name),
                waterlogged: property(&full, "waterlogged"),
            }));
        }
    }
    Ok(None)
}

/// The chest of the copper block `copper` at `place`, facing as the head did.
pub(super) fn leave(
    ctx: &mut Ctx,
    level: &mut Level<'_>,
    place: Pos,
    copper: &str,
    head: BlockState,
) -> Result<(), Error> {
    let facing = property(&ctx.block_state_name(head)?, "facing");
    let own = Chest::of(copper);
    let Some(partner) = partner(ctx, level, place, &facing)? else {
        let state = own.state(&facing, "single", "false");
        return level.set(at(place), ctx.block_state(&state)?);
    };
    let chest = join(&own, &partner.chest);
    let [mine, theirs] = partner.side.types();
    level.set(
        at(place),
        ctx.block_state(&chest.state(&facing, mine, "false"))?,
    )?;
    let theirs = chest.state(&facing, theirs, &partner.waterlogged);
    level.set(partner.at, ctx.block_state(&theirs)?)
}
