//! Shears carve a pumpkin, and its seeds drop.

use orewyn::blocks::{BlockUse, ItemCost};
use orewyn::prelude::*;

use crate::cake::play;

/// The count of `loot_table/carve/pumpkin.json`.
// ponytail: written here by hand. Upgrade path: roll the table, when a data pack changes it.
const SEEDS: u8 = 4;
/// The side numbers of [`BlockUse::face`]: north, south, west, east.
const SIDES: [&str; 4] = ["north", "south", "west", "east"];
/// The ticks before a player picks up what dropped.
const DELAY: u32 = 10;

/// What a click with `item` does to the pumpkin at `at`: shears carve its face towards the
/// clicked side, or back at the player from the top or bottom, and four seeds drop. Returns
/// what it costs the shears; `None` for any other block or item.
///
/// # Errors
///
/// When the host refuses a read or a change.
pub fn carve(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: BlockPos,
    used: &BlockUse,
    item: &str,
) -> Result<Option<ItemCost>, Error> {
    if item != "minecraft:shears" {
        return Ok(None);
    }
    let Some(state) = ctx.block(world, at)? else {
        return Ok(None);
    };
    if ctx.block_state_name(state)? != "minecraft:pumpkin" {
        return Ok(None);
    }
    let facing = match used.face.checked_sub(2) {
        Some(side) => SIDES[usize::from(side).min(3)],
        None => facing_back(ctx, used.player)?,
    };
    let carved = ctx.block_state("minecraft:carved_pumpkin")?;
    let carved = ctx.with_property(carved, "facing", facing)?;
    ctx.set_blocks(world, &[(at, carved)], true)?;
    play(ctx, world, at, "block.pumpkin.carve")?;
    if ctx.game_rule(world, "block_drops")? == "true" {
        spill(ctx, world, at, facing)?;
    }
    Ok(Some(ItemCost::Damage(1)))
}

/// The side that looks back at the player. A yaw of 0 looks south.
fn facing_back(ctx: &Ctx, player: PlayerHandle) -> Result<&'static str, Error> {
    let yaw = ctx.players()?.into_iter().find(|p| p.handle == player);
    Ok(against(yaw.map_or(0.0, |p| p.yaw)))
}

/// The side against the way that `yaw` looks.
fn against(yaw: f32) -> &'static str {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "0.5 to 8.5"
    )]
    let quarter = ((yaw % 360.0 + 360.0) / 90.0 + 0.5) as u32 % 4;
    ["north", "east", "south", "west"][quarter as usize]
}

/// The seeds, out of the carved face.
fn spill(ctx: &mut Ctx, world: WorldHandle, at: BlockPos, facing: &str) -> Result<(), Error> {
    let (x, z): (f64, f64) = match facing {
        "north" => (0.0, -1.0),
        "south" => (0.0, 1.0),
        "west" => (-1.0, 0.0),
        _ => (1.0, 0.0),
    };
    let from = [
        f64::from(at.x) + 0.5 + x * 0.65,
        f64::from(at.y) + 0.1,
        f64::from(at.z) + 0.5 + z * 0.65,
    ];
    let seeds = Item::new("minecraft:pumpkin_seeds").count(SEEDS);
    ctx.spawn_item(world, from, [x * 0.05, 0.05, z * 0.05], &seeds, DELAY)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_face_looks_back_at_the_player() {
        assert_eq!(against(0.0), "north");
        assert_eq!(against(90.0), "east");
        assert_eq!(against(-90.0), "west");
        assert_eq!(against(181.0), "south");
    }
}
