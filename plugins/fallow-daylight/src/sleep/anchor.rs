//! A respawn anchor: the click of a player and the glowstone of a dispenser.

use orewyn::blocks::{Dispense, ItemCost, Level};
use orewyn::prelude::*;

use super::beds::{explode, property};
use super::{Sleep, report};

/// The most charges an anchor holds.
const FULL: u8 = 4;

/// The charges of the anchor of this name.
fn charges(name: &str) -> u8 {
    property(name, "charges")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
}

/// Puts one more charge into the anchor at `at`.
fn charge(ctx: &Ctx, level: &mut Level<'_>, at: BlockPos, charges: u8) -> Result<(), Error> {
    let next = format!("minecraft:respawn_anchor[charges={}]", charges + 1);
    level.set(at, ctx.block_state(&next)?)
}

/// The sound `block.respawn_anchor.<what>`.
fn anchor_sound(ctx: &Ctx, what: &str) -> Sound {
    Sound::new(&format!("minecraft:block.respawn_anchor.{what}"))
        .category(SoundCategory::Block)
        .seed(ctx.tick().cast_signed())
}

pub(super) fn centre(at: BlockPos) -> [f64; 3] {
    [at.x, at.y, at.z].map(|v| f64::from(v) + 0.5)
}

/// Charges the anchor at `at` with the glowstone of a dispenser. A full one refuses it.
/// `None` where there is no anchor.
fn charged(ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> Result<Option<Dispense>, Error> {
    let Some(state) = level.get(at) else {
        return Ok(None);
    };
    let name = ctx.block_state_name(state)?;
    if !name.starts_with("minecraft:respawn_anchor") {
        return Ok(None);
    }
    let charges = charges(&name);
    if charges >= FULL {
        return Ok(Some(Dispense::Refused));
    }
    charge(ctx, level, at, charges)?;
    let sound = anchor_sound(ctx, "charge");
    ctx.play_sound_at(level.world(), &sound, centre(at))?;
    Ok(Some(Dispense::Used(ItemCost::UseOne)))
}

impl Sleep {
    /// A dispenser gives out `item` at the block at `at`: glowstone charges an anchor, and
    /// stays in the dispenser at a full one. `None` leaves the dispenser to go on as for any
    /// block.
    pub fn dispensed(
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        item: &str,
    ) -> Option<Dispense> {
        if item != "minecraft:glowstone" {
            return None;
        }
        charged(ctx, level, at).unwrap_or_else(|e| {
            report(ctx, Err(e));
            None
        })
    }

    pub(super) fn anchor(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        player: PlayerHandle,
        (name, item): (&str, &str),
    ) -> Result<bool, Error> {
        let charges = charges(name);
        if item == "minecraft:glowstone" && charges < FULL {
            charge(ctx, level, at, charges)?;
            self.anchor_sound(ctx, player, at, "charge")?;
            if ctx.game_mode(player)? != GameMode::Creative {
                ctx.take_items(player, item, 1)?;
            }
        } else if charges == 0 {
            return Ok(false);
        } else if ctx.dimension(level.world())? == "minecraft:the_nether" {
            self.point(ctx, player, level.world(), at)?;
        } else {
            explode(ctx, level, &[at])?;
        }
        Ok(true)
    }

    /// The sound `block.respawn_anchor.<what>` for the players of the clicker's world.
    pub(super) fn anchor_sound(
        &self,
        ctx: &mut Ctx,
        clicker: PlayerHandle,
        at: BlockPos,
        what: &str,
    ) -> Result<(), Error> {
        let sound = anchor_sound(ctx, what);
        let centre = centre(at);
        let here = self.players.get(&clicker);
        for (&player, world) in &self.players {
            if Some(world) == here {
                ctx.play_sound(player, &sound, centre)?;
            }
        }
        Ok(())
    }
}
