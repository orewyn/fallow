//! Whom a piglin spares, for the gold that they wear, and whom it goes for of itself.

use orewyn::chunks::mobs::{MobPlayer, MobSense};
use orewyn::prelude::*;

use super::{HOGLIN, NEAR, RESTS, State, near};

/// The items that a piglin leaves alone a player who wears one of.
const SAFE_ARMOR: &str = "piglin_safe_armor";

/// Whether `player` wears gold that keeps piglins calm.
fn wears_gold(ctx: &Ctx, player: PlayerHandle, safe: &[String]) -> Result<bool, Error> {
    let armor = [slot::HEAD, slot::CHEST, slot::LEGS, slot::FEET];
    Ok(ctx
        .inventory(player)?
        .iter()
        .any(|(at, item)| armor.contains(at) && safe.iter().any(|id| id == item.id())))
}

/// The players who wear gold.
pub(super) fn golden(ctx: &Ctx) -> Result<Vec<u128>, Error> {
    let safe = ctx.item_tag(SAFE_ARMOR)?;
    let mut golden = Vec::new();
    for player in ctx.players()? {
        // A stale handle: the player leaves in this tick.
        if wears_gold(ctx, player.handle, &safe).unwrap_or(false) {
            golden.push(player.uuid.0);
        }
    }
    Ok(golden)
}

/// A calm one goes for who took gold near it, as if they had hit it.
pub(super) fn anger(mob: &mut MobSense, offences: &[(u128, Vec3)], players: &[MobPlayer]) {
    let offended = offences.iter().find(|&&(id, at)| {
        near(mob.feet, at, NEAR) && players.iter().any(|p| p.id == id && !p.harmless)
    });
    if mob.hurt_by.is_none() && mob.target.is_none() {
        mob.hurt_by = offended.map(|&(id, _)| id);
    }
}

/// A piglin with nothing to do hunts a hoglin near it, and then rests.
pub(super) fn hunt(mob: &mut MobSense, state: &mut State) {
    if state.rests > 0 || mob.hurt_by.is_some() || mob.target.is_some() {
        return;
    }
    let prey = mob
        .near
        .iter()
        .find(|m| m.kind == HOGLIN && near(mob.feet, m.feet, NEAR));
    mob.hurt_by = prey.map(|m| m.id);
    if mob.hurt_by.is_some() {
        state.rests = RESTS;
    }
}
