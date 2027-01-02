//! What leaves the mob, once it is known what it has.

use alloc::format;

use fallow_nearby::{hear, hear_but};
use orewyn::Uuid;
use orewyn::chunks::Vec3 as Feet;
use orewyn::chunks::mobs::MobSense;
use orewyn::nbt_data::{Compound, DataTarget, Tag};
use orewyn::prelude::*;

use super::{Asked, BUCKET, Deed, SHEARS, WATER_BUCKET, caught};
use crate::porters::load;
use crate::tool::{self, Tool};

/// The durability of a brush, and what one scute costs it.
const BRUSH: (u32, u32) = (64, 16);
/// The keys that the data of a bucket keeps under their own names.
const KEPT: [&str; 7] = [
    "NoAI",
    "Silent",
    "NoGravity",
    "Glowing",
    "Invulnerable",
    "Health",
    "HuntingCooldown",
];

/// The player who clicked, and the hand that holds the item.
pub(super) fn clicker(ctx: &mut Ctx, id: u128, item: &str) -> Result<Option<Tool>, Error> {
    let Some(player) = ctx.player_by_uuid(Uuid(id))? else {
        return Ok(None);
    };
    for hand in [Hand::Main, Hand::Off] {
        let tool = Tool::of(ctx, player.handle, hand)?;
        if tool.held(ctx)?.is_some_and(|held| held.is(item)) {
            return Ok(Some(tool));
        }
    }
    Ok(None)
}

fn say(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: Vec3,
    name: &str,
    category: SoundCategory,
    volume: f32,
) -> Result<(), Error> {
    let sound = Sound::new(name).category(category).volume(volume);
    hear(ctx, world, at, &sound)
}

/// Drops the item `up` blocks above the feet of a mob.
fn drop_off(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: Vec3,
    up: f64,
    item: &Item,
) -> Result<(), Error> {
    let at = Vec3::new(at.x, at.y + up, at.z);
    ctx.spawn_item(world, at, Vec3::new(0.0, 0.2, 0.0), item, 10)?;
    Ok(())
}

/// Hurts the parrot past any health, by the player who gave it the cookie, as vanilla does.
pub(super) fn poison(ctx: &mut Ctx, mob: &MobSense) -> Result<(), Error> {
    let by = Uuid(mob.clicked.as_ref().map_or(0, |c| c.player));
    ctx.damage_any_by(Uuid(mob.id), "minecraft:player_attack", 1024.0, by, None)
}

pub(super) fn brush(
    ctx: &mut Ctx,
    world: WorldHandle,
    feet: Feet,
    hand: Tool,
) -> Result<(), Error> {
    let at = Vec3::new(feet.x, feet.y, feet.z);
    drop_off(ctx, world, at, 0.0, &Item::new("armadillo_scute"))?;
    let neutral = SoundCategory::Neutral;
    say(ctx, world, at, "entity.armadillo.brush", neutral, 1.0)?;
    hand.wear(ctx, BRUSH.0, BRUSH.1)
}

/// Takes the item of a gear slot off a mob. The equipment of the SDK names neither the body
/// nor the saddle.
fn bare(ctx: &mut Ctx, mob: u128, path: &str) -> Result<(), Error> {
    ctx.remove_data(DataTarget::Entity(Uuid(mob)), path)
}

/// The item that the mob wears in `slot`.
fn worn(data: &Compound, slot: &str) -> Option<Item> {
    match data.get("equipment") {
        Some(Tag::Compound(all)) => all.get(slot).and_then(load::item),
        _ => None,
    }
}

fn flag(data: &Compound, key: &str) -> bool {
    matches!(data.get(key), Some(Tag::Byte(v)) if *v != 0)
}

pub(super) fn read(ctx: &mut Ctx, asked: &Asked, data: &Compound) -> Result<(), Error> {
    let (world, at, hand) = (asked.world, asked.feet, asked.hand);
    let holds = match asked.deed {
        Deed::Bleat => None,
        Deed::Scoop => Some(BUCKET),
        Deed::Catch(_) => Some(WATER_BUCKET),
        Deed::Poppy | Deed::Block => Some(SHEARS),
    };
    // The player may have changed hands since the click.
    if let Some(item) = holds
        && !hand.held(ctx)?.is_some_and(|held| held.is(item))
    {
        return Ok(());
    }
    match asked.deed {
        Deed::Catch(kind) => caught::catch(ctx, asked, kind, data),
        Deed::Bleat => {
            let voice = if flag(data, "IsScreamingGoat") {
                "screaming."
            } else {
                ""
            };
            let name = format!("entity.goat.{voice}milk");
            let sound = Sound::new(&name).category(SoundCategory::Neutral);
            hear_but(ctx, world, at, &sound, Some(hand.player))
        }
        Deed::Poppy => {
            let Some(poppy) = worn(data, "saddle").filter(|i| i.is("minecraft:poppy")) else {
                return Ok(());
            };
            bare(ctx, asked.mob, "equipment.saddle")?;
            drop_off(ctx, world, at, 1.5, &poppy)?;
            let player = SoundCategory::Player;
            say(ctx, world, at, "entity.copper_golem.shear", player, 1.0)?;
            hand.wear(ctx, tool::SHEARS, 1)
        }
        Deed::Block => {
            let Some(block) = worn(data, "body") else {
                return Ok(());
            };
            bare(ctx, asked.mob, "equipment.body")?;
            // The top of a grown cube, which holds a block.
            drop_off(ctx, world, at, 0.98, &block)?;
            let neutral = SoundCategory::Neutral;
            say(ctx, world, at, "entity.sulfur_cube.eject", neutral, 0.8)?;
            hand.wear(ctx, tool::SHEARS, 1)
        }
        Deed::Scoop => {
            let neutral = SoundCategory::Neutral;
            say(ctx, world, at, "item.bucket.fill_sulfur_cube", neutral, 1.0)?;
            ctx.remove_any(Uuid(asked.mob))?;
            hand.fill(ctx, BUCKET, bucket_of(data))
        }
    }
}

/// The bucket with the cube of `data` in it, with its name, block and age.
fn bucket_of(data: &Compound) -> Item {
    let mut kept: Compound = KEPT
        .iter()
        .filter_map(|&key| Some((key.into(), data.get(key)?.clone())))
        .collect();
    let age = match data.get("Age") {
        Some(Tag::Int(age)) => *age,
        _ => 0,
    };
    kept.insert("age".into(), Tag::Int(age));
    let locked = data.get("AgeLocked").cloned().unwrap_or(Tag::Byte(0));
    kept.insert("age_locked".into(), locked);
    let mut bucket = Item::new("sulfur_cube_bucket")
        .component("minecraft:bucket_entity_data", Tag::Compound(kept));
    if let Some(Tag::Compound(all)) = data.get("equipment")
        && let Some(block) = all.get("body")
    {
        bucket = bucket.component("minecraft:sulfur_cube_content", block.clone());
    }
    if let Some(name) = data.get("CustomName") {
        bucket = bucket.component("minecraft:custom_name", name.clone());
    }
    bucket
}
