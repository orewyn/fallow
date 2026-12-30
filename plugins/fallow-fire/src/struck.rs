//! What a burning projectile does to the block that it hits: it primes TNT and lights a candle.

use orewyn::blocks::{Level, Strike, StrikeOutcome};
use orewyn::prelude::*;

/// Vanilla's `onProjectileHit` of TNT, candles and candle cakes. A block that claims
/// `projectile-hit` for another reason is left alone.
pub fn struck(
    ctx: &mut Ctx,
    level: &mut Level<'_>,
    at: BlockPos,
    strike: &Strike,
) -> StrikeOutcome {
    if !strike.burns {
        return StrikeOutcome::Nothing;
    }
    light(ctx, level, at, strike).unwrap_or_else(|e| {
        ctx.warn(format!(
            "could not light the block that a projectile hit: {e}"
        ));
        StrikeOutcome::Nothing
    })
}

fn light(
    ctx: &mut Ctx,
    level: &mut Level<'_>,
    at: BlockPos,
    strike: &Strike,
) -> Result<StrikeOutcome, Error> {
    let Some(state) = level.get(at) else {
        return Ok(StrikeOutcome::Nothing);
    };
    let name = ctx.block_state_name(state)?;
    let block = name.split('[').next().unwrap_or_default();
    if block == "minecraft:tnt" {
        return Ok(if strike.may_interact {
            StrikeOutcome::Prime
        } else {
            StrikeOutcome::Nothing
        });
    }
    let candle = block.ends_with("candle") || block.ends_with("candle_cake");
    if candle && name.contains("lit=false") && !name.contains("waterlogged=true") {
        let lit = ctx.block_state(&name.replace("lit=false", "lit=true"))?;
        level.set(at, lit)?;
    }
    Ok(StrikeOutcome::Nothing)
}
