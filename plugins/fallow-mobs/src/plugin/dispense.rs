//! A dispenser that uses its item on a hive.

use fallow_mobs::hives::harvest_from_dispenser;
use orewyn::blocks::{Dispense, ItemCost, Level};
use orewyn::prelude::*;

/// Takes the honey of the hive at `at` for a dispenser, and says what that costs its item.
pub(super) fn dispensed(
    ctx: &mut Ctx,
    level: &mut Level<'_>,
    at: BlockPos,
    item: &str,
) -> Result<Option<Dispense>, Error> {
    let Some(state) = level.get(at) else {
        return Ok(None);
    };
    let Some(done) = harvest_from_dispenser(ctx, level.world(), at, state, item)? else {
        return Ok(None);
    };
    level.set(at, done.emptied)?;
    let cost = done
        .becomes
        .map_or(ItemCost::Damage(1), |item| ItemCost::Becomes(item.into()));
    Ok(Some(Dispense::Used(cost)))
}
