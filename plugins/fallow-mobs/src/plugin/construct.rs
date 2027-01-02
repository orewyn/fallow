//! Builds a golem when the head of its pattern is set, by a player or a dispenser.
//!
//! `ponytail:` only the iron golem's advancement of vanilla is given, not one of a data pack
//! with `summoned_entity`, as `ctx.summon` tells Orewyn nothing of it. Upgrade path: a summon
//! that counts for the advancements.

use fallow_nearby::hear;
use orewyn::blocks::Level;
use orewyn::nbt_data::{Compound, Tag};
use orewyn::prelude::*;

/// Setting the chest of a copper golem.
#[path = "construct/chest.rs"]
mod chest;
/// The rules of the copper chest.
#[path = "construct/copper.rs"]
mod copper;
/// The patterns of the golems.
#[path = "construct/pattern.rs"]
mod pattern;
#[cfg(test)]
#[path = "construct/tests.rs"]
mod tests;

use copper::copper_stage;
use pattern::{Built, Golem, Part, Pos, find};

/// The level event of a block that breaks.
const BREAK: i32 = 2001;

const fn at([x, y, z]: Pos) -> BlockPos {
    BlockPos::new(x, y, z)
}

/// The name of a state without its properties.
fn name_of(ctx: &Ctx, state: BlockState) -> Result<String, Error> {
    let name = ctx.block_state_name(state)?;
    Ok(name.split('[').next().unwrap_or_default().into())
}

fn part_of(ctx: &Ctx, state: BlockState) -> Result<Part, Error> {
    let name = name_of(ctx, state)?;
    Ok(match name.as_str() {
        "minecraft:carved_pumpkin" | "minecraft:jack_o_lantern" => Part::Head,
        "minecraft:snow_block" => Part::Snow,
        "minecraft:iron_block" => Part::Iron,
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air" => Part::Air,
        _ if ctx.block_tagged(&name, "minecraft:copper")? => Part::Copper,
        _ => Part::Other,
    })
}

/// Builds the golem that the head `head` at `pos` completes. A dispenser has not set the head
/// yet, so it is not read from the world. Returns whether the pattern took the head.
pub(super) fn built(
    ctx: &mut Ctx,
    level: &mut Level<'_>,
    pos: BlockPos,
    head: BlockState,
) -> Result<bool, Error> {
    let pos = [pos.x, pos.y, pos.z];
    let found = find(pos, |p| {
        let state = if p == pos {
            Some(head)
        } else {
            level.get(at(p))
        };
        state
            .and_then(|s| part_of(ctx, s).ok())
            .unwrap_or(Part::Other)
    });
    let Some(golem) = found else {
        return Ok(false);
    };
    // A player builds nothing out of blocks that they may not change.
    for &block in &golem.blocks {
        if !level.can_change(at(block))? {
            return Ok(true);
        }
    }
    wake(ctx, level, &golem, pos, head)?;
    Ok(true)
}

/// The blocks of the pattern go and the golem appears.
fn wake(
    ctx: &mut Ctx,
    level: &mut Level<'_>,
    golem: &Built,
    head_at: Pos,
    head: BlockState,
) -> Result<(), Error> {
    let air = ctx.block_state("minecraft:air")?;
    let copper = match golem.chest.and_then(|p| level.get(at(p))) {
        Some(block) => Some(name_of(ctx, block)?),
        None => None,
    };
    for &block in &golem.blocks {
        let there = level.get(at(block));
        let shown = if block == head_at { Some(head) } else { there };
        if let Some(state) = shown {
            level.effect(at(block), BREAK, state.0.cast_signed())?;
        }
        // A dispenser's head was never set, and the chest takes the place of the copper.
        if there != Some(air) && Some(block) != golem.chest {
            level.set(at(block), air)?;
        }
    }
    summon(ctx, level, golem, copper.as_deref())?;
    if let (Some(place), Some(copper)) = (golem.chest, copper) {
        chest::leave(ctx, level, place, &copper, head)?;
    }
    Ok(())
}

fn summon(
    ctx: &mut Ctx,
    level: &Level<'_>,
    golem: &Built,
    copper: Option<&str>,
) -> Result<(), Error> {
    let [x, y, z] = golem.feet.map(f64::from);
    let feet = Vec3::new(x + 0.5, y + 0.05, z + 0.5);
    let (kind, data) = match golem.golem {
        Golem::Snow => ("snow_golem", None),
        // It never turns on players.
        Golem::Iron => ("iron_golem", Some(("PlayerCreated", Tag::Byte(1)))),
        Golem::Copper => {
            let stage = copper_stage(copper.unwrap_or_default());
            (
                "copper_golem",
                Some(("weather_state", Tag::String(stage.into()))),
            )
        }
    };
    let data = data.map(|(key, value)| Compound::from([(key.into(), value)]));
    let world = level.world();
    ctx.summon(world, kind, feet, 0.0, data.as_ref())?;
    match golem.golem {
        Golem::Iron => advance(ctx, world, feet),
        Golem::Copper => {
            let sound = Sound::new("entity.copper_golem.spawn").category(SoundCategory::Neutral);
            hear(ctx, world, feet, &sound)
        }
        Golem::Snow => Ok(()),
    }
}

/// Gives vanilla's advancement to the players within 5 blocks of the new iron golem.
fn advance(ctx: &mut Ctx, world: WorldHandle, feet: Vec3) -> Result<(), Error> {
    let (side, height) = (0.7 + 5.0, 2.7);
    let near = ctx.players()?.into_iter().filter(|p| {
        let [dx, dy, dz] = [
            p.position.x - feet.x,
            p.position.y - feet.y,
            p.position.z - feet.z,
        ];
        p.world == world
            && dx.abs() < side + 0.3
            && dz.abs() < side + 0.3
            && dy < height + 5.0
            && dy > -5.0 - 1.8
    });
    for player in near {
        // Advancements are off with their part, which is no fault of the golem.
        let id = "minecraft:adventure/summon_iron_golem";
        let _ = ctx.grant_criterion(player.handle, id, "summoned_golem");
    }
    Ok(())
}
