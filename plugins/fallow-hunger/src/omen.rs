//! The ominous bottle: Bad Omen at the level of the stack, and the bottle breaks. It feeds
//! nothing, so it is no [`Food`](crate::Food).

use orewyn::chunks::tag::Tag;
use orewyn::prelude::*;

/// The item that `[plugin.items]` of the manifest claims.
pub(crate) const BOTTLE: &str = "minecraft:ominous_bottle";
/// How long the omen lasts.
const TICKS: i32 = 120_000;

/// Gives the drinker the omen of `stack`, and lets those near hear the bottle break.
pub(crate) fn drink(ctx: &mut Ctx, player: PlayerHandle, stack: &Item) -> Result<(), Error> {
    // The level minus one. An item without the component is the first level.
    let amplifier = match stack.get("minecraft:ominous_bottle_amplifier") {
        Some(Tag::Int(level)) => u8::try_from((*level).clamp(0, 4)).unwrap_or_default(),
        _ => 0,
    };
    ctx.add_effect(player, "bad_omen", amplifier, TICKS, false)?;
    let Some(at) = fallow_nearby::feet(ctx, player) else {
        return Ok(());
    };
    let world = ctx.world_of(player)?;
    let sound = Sound::new("item.ominous_bottle.dispose").category(SoundCategory::Player);
    fallow_nearby::hear(ctx, world, at, &sound)
}
