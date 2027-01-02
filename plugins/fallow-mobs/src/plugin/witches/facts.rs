//! What a witch asks of the instance and of its batch: whom it throws at, its bottles and
//! its sounds.

use orewyn::Uuid;
use orewyn::chunks::mobs::{MobBatch, MobSense};
use orewyn::nbt_data::{Compound, Tag};
use orewyn::prelude::*;

use fallow_mobs::witches::Victim;

/// A potion of the kind `potion` in the item `item`.
pub(super) fn bottle(item: &str, potion: &str) -> Item {
    let holds = Compound::from([("potion".into(), Tag::String(potion.into()))]);
    Item::new(item).component("minecraft:potion_contents", Tag::Compound(holds))
}

pub(super) fn victim(ctx: &mut Ctx, id: u128, far: f64) -> Result<Victim, Error> {
    let mut victim = Victim {
        far,
        health: 20.0,
        ..Victim::default()
    };
    let Some(player) = ctx.player_by_uuid(Uuid(id))? else {
        return Ok(victim);
    };
    victim.health = ctx.vitals(player.handle)?.health;
    let effects = ctx.effects(player.handle)?;
    let has = |name: &str| effects.iter().any(|e| e.name.ends_with(name));
    (victim.slowed, victim.poisoned) = (has("slowness"), has("poison"));
    victim.weakened = has("weakness");
    Ok(victim)
}

pub(super) fn under_water(
    ctx: &mut Ctx,
    world: WorldHandle,
    mob: &MobSense,
) -> Result<bool, Error> {
    let eyes = Vec3::new(mob.feet.x, mob.feet.y + 1.62, mob.feet.z);
    let Some(state) = ctx.block(world, orewyn::mobs::block_of(eyes))? else {
        return Ok(false);
    };
    Ok(ctx.block_state_name(state)?.starts_with("minecraft:water"))
}

/// Where the feet and the eyes of the target `id` are.
pub(super) fn place(batch: &MobBatch, mob: &MobSense, id: u128) -> Option<[Vec3; 2]> {
    let player = batch.players.iter().find(|p| p.id == id && !p.harmless);
    if let Some(p) = player {
        return Some([p.feet, Vec3::new(p.feet.x, p.eye_y, p.feet.z)]);
    }
    let near = mob.near.iter().find(|m| m.id == id)?;
    let eyes = Vec3::new(near.feet.x, near.feet.y + 1.62, near.feet.z);
    Some([near.feet, eyes])
}

pub(super) fn say(
    ctx: &mut Ctx,
    world: WorldHandle,
    mob: &MobSense,
    name: &str,
) -> Result<(), Error> {
    let at = Vec3::new(mob.feet.x, mob.feet.y, mob.feet.z);
    let sound = Sound::new(name).category(SoundCategory::Hostile);
    fallow_nearby::hear(ctx, world, at, &sound)
}
