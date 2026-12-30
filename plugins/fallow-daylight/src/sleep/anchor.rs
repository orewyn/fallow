//! A respawn anchor: the click of a player and the glowstone of a dispenser.

use orewyn::blocks::{DispenseCost, Level};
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

/// Charges the anchor at `at` if it is one that takes a charge.
fn charged(ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> Result<bool, Error> {
    let Some(state) = level.get(at) else {
        return Ok(false);
    };
    let name = ctx.block_state_name(state)?;
    let charges = charges(&name);
    if !name.starts_with("minecraft:respawn_anchor") || charges >= FULL {
        return Ok(false);
    }
    charge(ctx, level, at, charges)?;
    let sound = anchor_sound(ctx, "charge");
    ctx.play_sound_at(level.world(), &sound, centre(at))?;
    Ok(true)
}

impl Sleep {
    /// A dispenser gives out `item` at the block at `at`: glowstone charges an anchor. `None`
    /// leaves the dispenser to go on as for any block.
    pub fn dispensed(
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        item: &str,
    ) -> Option<DispenseCost> {
        if item != "minecraft:glowstone" {
            return None;
        }
        let charged = charged(ctx, level, at).unwrap_or_else(|e| {
            report(ctx, Err(e));
            false
        });
        charged.then_some(DispenseCost::UseOne)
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
