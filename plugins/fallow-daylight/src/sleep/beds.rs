//! A click on a bed or on a respawn anchor.

use orewyn::blocks::Level;
use orewyn::prelude::*;

use super::{Sleep, monsters, report, say};

/// The most charges an anchor holds.
const FULL: u8 = 4;

/// The value of a property in a name such as `minecraft:red_bed[facing=north,part=foot]`.
fn property<'a>(name: &'a str, key: &str) -> Option<&'a str> {
    let inside = name.split_once('[')?.1.trim_end_matches(']');
    inside
        .split(',')
        .filter_map(|pair| pair.split_once('='))
        .find_map(|(k, v)| (k == key).then_some(v))
}

fn step(facing: &str) -> (i32, i32) {
    match facing {
        "north" => (0, -1),
        "south" => (0, 1),
        "west" => (-1, 0),
        _ => (1, 0),
    }
}

/// Whether it is dark enough to sleep.
pub(super) fn dark(ctx: &Ctx, world: WorldHandle) -> Result<bool, Error> {
    let time = ctx.world_time(world)? % 24_000;
    Ok(match ctx.weather(world)? {
        Weather::Thunder => true,
        Weather::Rain => (12_010..=23_991).contains(&time),
        _ => (12_542..=23_459).contains(&time),
    })
}

fn explode(ctx: &mut Ctx, level: &mut Level<'_>, blocks: &[BlockPos]) -> Result<(), Error> {
    let air = ctx.block_state("minecraft:air")?;
    for &at in blocks {
        level.set(at, air)?;
    }
    let Some(at) = blocks.first() else {
        return Ok(());
    };
    let centre = [at.x, at.y, at.z].map(|v| f64::from(v) + 0.5);
    let blast = Explosion {
        power: 5.0,
        fire: true,
        breaks_blocks: true,
    };
    ctx.explode(level.world(), centre, blast)
}

impl Sleep {
    /// A click on a block. Returns whether it is a bed or an anchor that did something.
    pub fn use_block(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        player: PlayerHandle,
        item: &str,
    ) -> bool {
        let Some(state) = level.get(at) else {
            return false;
        };
        let Ok(name) = ctx.block_state_name(state) else {
            return false;
        };
        let done = if name.starts_with("minecraft:respawn_anchor") {
            self.anchor(ctx, level, at, player, (&name, item))
        } else if name.split('[').next().is_some_and(|n| n.ends_with("_bed")) {
            self.bed(ctx, level, at, player, &name).map(|()| true)
        } else {
            return false;
        };
        done.unwrap_or_else(|e| {
            report(ctx, Err(e));
            true
        })
    }

    fn bed(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        clicked: BlockPos,
        player: PlayerHandle,
        name: &str,
    ) -> Result<(), Error> {
        let facing = property(name, "facing").unwrap_or("north");
        let (dx, dz) = step(facing);
        let mut head = clicked;
        if property(name, "part") == Some("foot") {
            head = BlockPos::new(head.x + dx, head.y, head.z + dz);
        }
        let foot = BlockPos::new(head.x - dx, head.y, head.z - dz);
        let world = level.world();
        let dimension = ctx.dimension(world)?;
        if dimension == "minecraft:the_nether" || dimension == "minecraft:the_end" {
            return explode(ctx, level, &[head, foot]);
        }
        if property(name, "occupied") == Some("true") {
            say(ctx, player, "block.minecraft.bed.occupied");
            return Ok(());
        }
        for half in [head, foot] {
            let above = level.get(BlockPos::new(half.x, half.y + 1, half.z));
            let Some(above) = above else { continue };
            let block = ctx.block_properties(above)?;
            if block.full_cube && block.solid {
                say(ctx, player, "block.minecraft.bed.obstructed");
                return Ok(());
            }
        }
        if !name.starts_with("minecraft:straw_bed") {
            self.point(ctx, player, world, head)?;
        }
        if !dark(ctx, world)? {
            say(ctx, player, "block.minecraft.bed.no_sleep");
        } else if ctx.game_mode(player)? != GameMode::Creative && monsters::near(ctx, world, head)?
        {
            say(ctx, player, "block.minecraft.bed.not_safe");
        } else {
            ctx.sleep(player, head)?;
        }
        Ok(())
    }

    fn anchor(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        player: PlayerHandle,
        (name, item): (&str, &str),
    ) -> Result<bool, Error> {
        let charges: u8 = property(name, "charges")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        if item == "minecraft:glowstone" && charges < FULL {
            let next = format!("minecraft:respawn_anchor[charges={}]", charges + 1);
            let next = ctx.block_state(&next)?;
            level.set(at, next)?;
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

    /// Keeps a respawn point, and says so when it is another than before.
    fn point(
        &mut self,
        ctx: &mut Ctx,
        player: PlayerHandle,
        world: WorldHandle,
        block: BlockPos,
    ) -> Result<(), Error> {
        let old = ctx.respawn_point(player)?;
        let here = self.players.get(&player);
        if old.is_some_and(|p| p.block == block && Some(&p.world) == here) {
            return Ok(());
        }
        // The player wakes up facing as they did here, level, as with orewyn's beds.
        let facing = Rotation::new(ctx.rotation(player)?.yaw, 0.0);
        ctx.set_respawn_point(player, world, block, facing, false)?;
        if ctx.dimension(world)? == "minecraft:the_nether" {
            // Only an anchor sets a point there.
            self.anchor_sound(ctx, player, block, "set_spawn")?;
        }
        // In the chat, as vanilla says it, and not above the hotbar.
        ctx.tell_styled(player, &Text::translate("block.minecraft.set_spawn", []))
    }

    /// The sound `block.respawn_anchor.<what>` for the players of the clicker's world.
    fn anchor_sound(
        &self,
        ctx: &mut Ctx,
        clicker: PlayerHandle,
        at: BlockPos,
        what: &str,
    ) -> Result<(), Error> {
        let sound = Sound::new(&format!("minecraft:block.respawn_anchor.{what}"))
            .category(SoundCategory::Block)
            .seed(ctx.tick().cast_signed());
        let centre = [at.x, at.y, at.z].map(|v| f64::from(v) + 0.5);
        let here = self.players.get(&clicker);
        for (&player, world) in &self.players {
            if Some(world) == here {
                ctx.play_sound(player, &sound, centre)?;
            }
        }
        Ok(())
    }
}
