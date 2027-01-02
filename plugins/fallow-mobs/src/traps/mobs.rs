//! The mobs of skeleton traps: how they are summoned, found and mounted.

use alloc::format;

use orewyn::Uuid;
use orewyn::nbt_data::Tag;
use orewyn::prelude::*;

/// How far from where it was made a mob of a trap is looked for.
pub(super) const AROUND: f64 = 8.0;

/// The start of the tag of a horse that still waits; the game time at which it is gone
/// follows.
pub(super) const TRAP: &str = "fallow.trap.";
/// The tags of the horses and skeletons of a sprung trap, until they are paired.
pub(super) const MOUNT: &str = "fallow.trap_mount";
pub(super) const RIDER: &str = "fallow.trap_rider";
/// What vanilla arms the riders with.
pub(super) const ARMS: &str =
    r#"equipment:{head:{id:"minecraft:iron_helmet"},mainhand:{id:"minecraft:bow"}}"#;
/// A horse that still waits.
pub(super) struct Waiting {
    pub(super) uuid: Uuid,
    pub(super) at: Vec3,
    pub(super) due: u64,
}

/// The waiting horses within `radius` blocks of `center`.
pub(super) fn traps_near(
    ctx: &mut Ctx,
    world: WorldHandle,
    center: Vec3,
    radius: f64,
) -> Result<Vec<Waiting>, Error> {
    let mut found = Vec::new();
    for mob in ctx.mobs_near(world, center, radius)? {
        if mob.kind != "skeleton_horse" {
            continue;
        }
        let tags = ctx.tags_any(mob.uuid)?;
        let due = tags.iter().find_map(|t| t.strip_prefix(TRAP)?.parse().ok());
        if let Some(due) = due {
            found.push(Waiting {
                uuid: mob.uuid,
                at: mob.position,
                due,
            });
        }
    }
    Ok(found)
}

/// Summons a mob with the tag `tag` and the further SNBT `more`.
pub(super) fn summon(
    ctx: &mut Ctx,
    world: WorldHandle,
    kind: &str,
    at: Vec3,
    tag: &str,
    more: &str,
) -> Result<(), Error> {
    let snbt = format!(r#"{{Tags:["{tag}"],{more}}}"#);
    let Tag::Compound(data) = ctx.parse_snbt(&snbt)? else {
        return Err(Error::new("the data of a mob is a compound"));
    };
    ctx.summon(world, kind, at, 0.0, Some(&data))
}

/// Puts each skeleton of a sprung trap on one of its horses.
pub(super) fn mount(ctx: &mut Ctx, world: WorldHandle, at: Vec3) -> Result<(), Error> {
    let (mut horses, mut riders) = (Vec::new(), Vec::new());
    for mob in ctx.mobs_near(world, at, AROUND)? {
        let tags = ctx.tags_any(mob.uuid)?;
        if tags.iter().any(|t| t == MOUNT) {
            horses.push(mob.uuid);
        } else if tags.iter().any(|t| t == RIDER) {
            riders.push(mob.uuid);
        }
    }
    for (rider, horse) in riders.into_iter().zip(horses) {
        ctx.mount_any(rider, horse)?;
        ctx.remove_tag_any(rider, RIDER)?;
        ctx.remove_tag_any(horse, MOUNT)?;
    }
    Ok(())
}
