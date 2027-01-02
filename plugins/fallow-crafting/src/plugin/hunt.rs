//! The hunt of a conduit with a full frame: it holds its target in its block entity, from
//! which clients draw the ring, and hurts it at each look.

use fallow_crafting::{
    CONDUIT_HUNT_FRAME, conduit_finds, conduit_hunts, conduit_keeps, conduit_wets,
};
use orewyn::Uuid;
use orewyn::blocks::Level;
use orewyn::mobs::block_of;
use orewyn::nbt::{self, Tag};
use orewyn::prelude::*;

/// The key of the block entity that names the target.
const TARGET: &str = "Target";
/// The magic damage of each look.
const DAMAGE: f32 = 4.0;
/// Covers the box in which a conduit finds a mob.
const RADIUS: f64 = 16.0;

/// One look of the conduit at `at` with `frame` blocks, every two seconds.
pub(super) fn hunt(
    ctx: &mut Ctx,
    level: &mut Level<'_>,
    at: BlockPos,
    frame: u8,
) -> Result<(), Error> {
    let Some(saved) = level.block_entity(at)? else {
        return Ok(());
    };
    let mut saved = nbt::read_unnamed(&saved).map_err(|e| Error::new(e.to_string()))?;
    let held = saved.get(TARGET).and_then(uuid_of);
    let found = if frame < CONDUIT_HUNT_FRAME {
        None
    } else {
        target(ctx, level, at, held)?
    };
    if let Some((uuid, feet)) = found {
        let sound = Sound::new("block.conduit.attack.target").category(SoundCategory::Block);
        ctx.play_sound_at(level.world(), &sound, feet)?;
        ctx.damage_any(uuid, "minecraft:magic", DAMAGE)?;
    }
    let found = found.map(|(uuid, _)| uuid);
    if found == held {
        return Ok(());
    }
    match found {
        Some(uuid) => saved.insert(TARGET.into(), tag_of(uuid)),
        None => saved.remove(TARGET),
    };
    level.set_block_entity(at, &nbt::write_unnamed(&saved))
}

/// The mob that the conduit hurts now, and where it is. A target that is gone is dropped,
/// and the next look picks another.
fn target(
    ctx: &Ctx,
    level: &mut Level<'_>,
    at: BlockPos,
    held: Option<Uuid>,
) -> Result<Option<(Uuid, Vec3)>, Error> {
    let world = level.world();
    let middle = [at.x, at.y, at.z].map(|v| f64::from(v) + 0.5);
    let mobs = ctx.mobs_near(world, middle, RADIUS)?;
    if let Some(held) = held {
        let mob = mobs
            .iter()
            .find(|m| m.uuid == held && conduit_keeps(at, block_of(m.position)));
        return Ok(mob.map(|m| (m.uuid, m.position)));
    }
    let mut prey = Vec::new();
    for mob in mobs.iter().filter(|m| conduit_hunts(&m.kind)) {
        let feet = block_of(mob.position);
        if conduit_finds(at, feet) && wet(ctx, level, feet)? {
            prey.push((mob.uuid, mob.position));
        }
    }
    let pick = level.random(at).below(prey.len() as u64);
    Ok(prey.get(usize::try_from(pick).unwrap_or(0)).copied())
}

/// Whether the block at `feet` is water, or rain falls on it.
fn wet(ctx: &Ctx, level: &mut Level<'_>, feet: BlockPos) -> Result<bool, Error> {
    if let Some(state) = level.get(feet)
        && conduit_wets(&ctx.block_state_name(state)?)
    {
        return Ok(true);
    }
    Ok(ctx.rains_at(level.world(), &[feet])?.contains(&true))
}

/// A UUID as vanilla saves it: four ints, the highest first.
fn tag_of(Uuid(uuid): Uuid) -> Tag {
    let bytes = uuid.to_be_bytes();
    let (parts, _) = bytes.as_chunks::<4>();
    Tag::IntArray(parts.iter().map(|part| i32::from_be_bytes(*part)).collect())
}

fn uuid_of(tag: &Tag) -> Option<Uuid> {
    let Tag::IntArray(parts) = tag else {
        return None;
    };
    let parts: [i32; 4] = parts.as_slice().try_into().ok()?;
    let join = |uuid: u128, part: i32| (uuid << 32) | u128::from(part.cast_unsigned());
    Some(Uuid(parts.into_iter().fold(0, join)))
}
