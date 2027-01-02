//! The turtle helmet: its wearer gets Water Breathing while their eyes are out of water, so
//! it runs down only below the surface.

use orewyn::prelude::*;

use crate::water;

/// Vanilla's 10 seconds.
const TICKS: i32 = 200;

/// One tick: gives Water Breathing to every player who wears a turtle helmet with their eyes
/// out of water. The effect shows its icon and no particles.
///
/// # Errors
///
/// A permission is missing: `host:players/read`, `host:inventory/read`,
/// `host:entities/any`, `host:blocks/read` or `host:players/change`.
pub fn turtle_helmets(ctx: &mut Ctx) -> Result<(), Error> {
    for player in ctx.players()? {
        // ponytail: reads the whole inventory of every player on every tick. Upgrade path:
        // an event of Orewyn for a change of worn equipment.
        // A stale handle: the player leaves in this tick.
        let Ok(items) = ctx.inventory(player.handle) else {
            continue;
        };
        let worn = items
            .iter()
            .any(|(at, item)| *at == slot::HEAD && item.id() == "minecraft:turtle_helmet");
        if !worn {
            continue;
        }
        let Some(up) = ctx.eye_height_any(player.uuid)? else {
            continue;
        };
        let mut eyes = player.position;
        eyes.y += f64::from(up);
        if !water::covers(ctx, player.world, eyes)? {
            ctx.add_effect(player.handle, "minecraft:water_breathing", 0, TICKS, false)?;
        }
    }
    Ok(())
}
