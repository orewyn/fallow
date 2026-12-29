//! An oxidized golem that is not waxed turns to a statue.

use alloc::format;
use alloc::vec;

use orewyn::chunks::mobs::MobSense;
use orewyn::nbt;
use orewyn::nbt_data::Tag;
use orewyn::prelude::*;

use super::golem::{Golem, id_seed, uuid};
use super::weather::Weather;

/// Vanilla's chance in one tick.
const CHANCE: f64 = 0.0058;
/// Keeps these draws apart from those of its age.
const SALT: u64 = 0x7374_6174;
const POSES: [&str; 4] = ["standing", "sitting", "running", "star"];
/// The facings, from the yaw of 0 on by quarter turns.
const FACINGS: [&str; 4] = ["south", "west", "north", "east"];

/// Turns `golem` to a statue where it stands, if its time has come and its hand is empty.
/// Says where it throws what it holds first.
pub(super) fn turn(
    golem: &Golem,
    ctx: &mut Ctx,
    world: WorldHandle,
    mob: &MobSense,
) -> Result<Option<[f64; 3]>, Error> {
    if !golem.weather.is_some_and(Weather::done) {
        return Ok(None);
    }
    let at = orewyn::mobs::block_of(mob.feet);
    let air = match ctx.block(world, at)? {
        Some(state) => ctx.block_state_name(state)? == "minecraft:air",
        None => false,
    };
    let mut random = ctx.random(id_seed(mob.id) ^ SALT);
    if !air || random.unit() >= CHANCE {
        return Ok(None);
    }
    if mob.held.is_some() {
        return Ok(Some(mob.feet));
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "below the number of poses"
    )]
    let pose = POSES[(random.unit() * POSES.len() as f64) as usize % POSES.len()];
    #[expect(clippy::cast_possible_truncation, reason = "a yaw")]
    let quarters = libm::floor(f64::from(mob.yaw) / 90.0 + 0.5) as i32;
    let facing = FACINGS[quarters.rem_euclid(4).unsigned_abs() as usize % FACINGS.len()];
    let state = ctx.block_state(&format!(
        "minecraft:oxidized_copper_golem_statue[copper_golem_pose={pose},facing={facing}]"
    ))?;
    ctx.set_blocks(world, &[(BlockPos::from(at), state)], true)?;
    if let Some(name) = golem.name.as_ref().and_then(written) {
        let id = nbt::Tag::String("minecraft:copper_golem_statue".into());
        let components = nbt::Tag::Compound(vec![("minecraft:custom_name".into(), name)]);
        let entity = nbt::Tag::Compound(vec![("id".into(), id), ("components".into(), components)]);
        crate::hives::write_entity(ctx, world, at, &entity)?;
    }
    Golem::hear(ctx, world, mob.feet, "entity.copper_golem_become_statue")?;
    ctx.remove_any(&uuid(mob.id))?;
    Ok(None)
}

/// A text component of saved data as block entity data is written.
fn written(tag: &Tag) -> Option<nbt::Tag> {
    Some(match tag {
        Tag::Byte(v) => nbt::Tag::Byte(*v),
        Tag::Int(v) => nbt::Tag::Int(*v),
        Tag::String(v) => nbt::Tag::String(v.clone()),
        Tag::List(v) => nbt::Tag::List(v.iter().map(written).collect::<Option<_>>()?),
        Tag::Compound(v) => nbt::Tag::Compound(
            v.iter()
                .map(|(k, v)| Some((k.clone(), written(v)?)))
                .collect::<Option<_>>()?,
        ),
        _ => return None,
    })
}
