//! Cakes and candle cakes: a click eats a slice, and a candle stands on a whole cake.

use alloc::format;

use orewyn::blocks::{BlockUse, ItemCost, Level};
use orewyn::prelude::*;

const CAKE: &str = "minecraft:cake";
/// The last bite of a cake; the next one takes the block.
const BITES: u8 = 6;
/// What one slice feeds, and the saturation that comes with it.
const NUTRITION: u32 = 2;
const SATURATION: f32 = 0.4;
const FULL: u32 = 20;

/// What a click with `item` (empty for an empty hand) does to the cake or candle cake at `at`:
/// a candle goes on a whole cake, or a hungry player eats a slice, which is counted as
/// `eat_cake_slice`, and a candle cake drops its candle. Returns what it costs the hand.
/// `None` when the block is no cake or the click is for something else, such as lighting.
///
/// # Errors
///
/// When the host refuses a read or a change.
pub fn use_cake(
    ctx: &mut Ctx,
    level: &mut Level<'_>,
    at: BlockPos,
    used: &BlockUse,
    item: &str,
) -> Result<Option<ItemCost>, Error> {
    let world = level.world();
    let Some(state) = ctx.block(world, at)? else {
        return Ok(None);
    };
    let block = crate::block_name(ctx, state)?;
    let candle_cake = block.ends_with("candle_cake");
    if block != CAKE && !candle_cake {
        return Ok(None);
    }
    let bites = if candle_cake { 0 } else { bites(ctx, state)? };
    if !candle_cake
        && bites == 0
        && let Some(with) = with_candle(ctx, item)
    {
        ctx.set_blocks(world, &[(at, with)], true)?;
        play(ctx, world, at, "block.cake.add_candle")?;
        return Ok(Some(ItemCost::UseOne));
    }
    let lit = candle_cake && ctx.with_property(state, "lit", "true")? == state;
    // Flint and steel and a fire charge light the candle, and a hand on it pinches it out.
    let for_the_flame = candle_cake
        && (matches!(item, "minecraft:flint_and_steel" | "minecraft:fire_charge")
            || (item.is_empty() && lit && used.cursor[1] > 0.5));
    // A cake in the off hand's click was already asked of the main hand.
    if for_the_flame || used.hand != Hand::Main || !feed(ctx, used.player)? {
        return Ok(None);
    }
    if candle_cake {
        level.drop_resources(at, state)?;
    }
    let left = if candle_cake {
        let whole = ctx.block_state(CAKE)?;
        ctx.with_property(whole, "bites", "1")?
    } else if bites < BITES {
        ctx.with_property(state, "bites", &format!("{}", bites + 1))?
    } else {
        ctx.block_state("minecraft:air")?
    };
    ctx.set_blocks(world, &[(at, left)], true)?;
    Ok(Some(ItemCost::Keep))
}

/// The bites that are gone from the cake of `state`.
fn bites(ctx: &Ctx, state: BlockState) -> Result<u8, Error> {
    for bites in 0..BITES {
        if ctx.with_property(state, "bites", &format!("{bites}"))? == state {
            return Ok(bites);
        }
    }
    Ok(BITES)
}

/// The candle cake that `item` turns a whole cake into; `None` for any other item.
fn with_candle(ctx: &Ctx, item: &str) -> Option<BlockState> {
    if item != "minecraft:candle" && !item.ends_with("_candle") {
        return None;
    }
    ctx.block_state(&format!("{item}_cake")).ok()
}

/// Feeds the player a slice and counts it, when the player may eat one.
// ponytail: a slice's food is written here, as `fallow-hunger` keeps it for its own part.
// Upgrade path: a host call that feeds a player a food.
fn feed(ctx: &mut Ctx, player: PlayerHandle) -> Result<bool, Error> {
    let vitals = ctx.vitals(player)?;
    if vitals.food >= FULL && ctx.game_mode(player)? != GameMode::Creative {
        return Ok(false);
    }
    let food = (vitals.food + NUTRITION).min(FULL);
    ctx.set_food(player, food)?;
    #[expect(clippy::cast_precision_loss, reason = "at most 20")]
    let cap = food as f32;
    ctx.set_saturation(player, (vitals.saturation + SATURATION).min(cap))?;
    ctx.add_statistic(player, StatKind::Custom, "minecraft:eat_cake_slice", 1)?;
    Ok(true)
}

/// A block sound that everyone near hears.
pub(crate) fn play(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: BlockPos,
    sound: &str,
) -> Result<(), Error> {
    let centre = [at.x, at.y, at.z].map(|v| f64::from(v) + 0.5);
    ctx.play_sound_at(
        world,
        &Sound::new(sound).category(SoundCategory::Block),
        centre,
    )
}
