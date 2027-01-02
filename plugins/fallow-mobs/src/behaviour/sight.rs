//! What a mob sees of those that it could go for, as vanilla does: a ray from its eyes to theirs
//! that the shapes of blocks stop, so it sees over a slab and not through a fence or a wall. A
//! mind asks for no rays, so the plugin traces those of a whole batch before the minds choose.
//! What a mob sees is added to what is near it, and the instance says whether it still sees whom
//! it goes for.

use alloc::format;
use alloc::vec::Vec;
use orewyn::chunks::Vec3;

use alloc::collections::BTreeMap;

use super::block_of;
use orewyn::chunks::mobs::{MobBatch, MobNear, MobSense, MobSenses, MobWorld};
use orewyn::rays::{Blocks, Ray, RayHit, Shape};

use super::body::distance_sq;
use super::guard::PLAYER;
use crate::kinds::Kind;
use crate::monsters::CUBE;

/// Marks an entry of what is near a mob as one that it sees.
const SEEN_MARK: &str = "seen:";
/// The ticks between two looks around.
const EVERY: u32 = 10;
/// How long a mob goes on for a target that it no longer sees.
pub(super) const MEMORY: u32 = 60;
/// The height of the eyes of a fox, the only prey.
///
/// `ponytail:` one height for all prey. Upgrade path: a table, with the next hunter.
const PREY_EYES: f64 = 0.4;
/// The rays of one trace, so that they cross no more blocks than a call may.
const AT_ONCE: usize = 512;

/// The looks around of the mobs of each world.
#[derive(Debug, Default)]
pub struct Sights {
    calls: BTreeMap<u32, u32>,
}

impl Sights {
    /// Adds to each mob of the batch that looks around now whom it sees. A plugin passes each
    /// batch of the world in the slot `world` through this before the minds choose, or its
    /// monsters and guards find nobody. `kind_of` names the kind of each type, as the minds are
    /// made of it: a kind that sees farther is traced farther. `trace` answers what each ray meets, as
    /// `host:rays/query` does; a world that cannot say hides nobody.
    pub fn tell(
        &mut self,
        world: u32,
        batch: &mut MobBatch,
        kind_of: impl Fn(&str) -> Option<Kind>,
        mut trace: impl FnMut(&[Ray]) -> Option<Vec<Option<RayHit>>>,
    ) {
        let calls = self.calls.entry(world).or_default();
        *calls = calls.wrapping_add(1);
        let mut asked: Vec<(usize, MobNear)> = Vec::new();
        let mut rays = Vec::new();
        for (index, mob) in batch.mobs.iter().enumerate() {
            let turn = u64::from(*calls).wrapping_add(mob.number);
            if !turn.is_multiple_of(u64::from(EVERY)) {
                continue;
            }
            for (other, eyes) in
                kind_of(&mob.kind).map_or_else(Vec::new, |kind| wanted(batch, mob, &kind))
            {
                let senses = batch.senses(mob);
                let Vec3 { x, y, z } = senses.feet;
                let from = [x, y + f64::from(senses.size[2]), z];
                let mut ray = Ray::new(from, [other.feet.x, eyes, other.feet.z]);
                ray.blocks = Some(Blocks {
                    shape: Shape::Collision,
                    ..Blocks::default()
                });
                rays.push(ray);
                asked.push((index, other));
            }
        }
        let hits = rays
            .chunks(AT_ONCE)
            .flat_map(|some| trace(some).unwrap_or_else(|| some.iter().map(|_| None).collect()));
        for ((index, other), hit) in asked.into_iter().zip(hits) {
            if let Some(mob) = batch.mobs.get_mut(index).filter(|_| hit.is_none()) {
                mob.near.push(other);
            }
        }
    }
}

/// Those that the mob could go for, each marked, with the height of its eyes.
fn wanted(batch: &MobBatch, mob: &MobSense, kind: &Kind) -> Vec<(MobNear, f64)> {
    let (range, hunts): (f64, &[&str]) = match *kind {
        Kind::Cube { .. } => (CUBE.follow_range, &[]),
        Kind::Walks(animal) => match (animal.hostile, animal.guards) {
            (Some(hostile), _) => (hostile.monster.follow_range, &[]),
            (_, Some(guard)) => (PLAYER, guard.hunts),
            _ => return Vec::new(),
        },
        _ => return Vec::new(),
    };
    // A monster with a target looks for no other.
    if hunts.is_empty() && mob.target.is_some() {
        return Vec::new();
    }
    let senses = batch.senses(mob);
    let marked = |kind: &str, id, feet| MobNear {
        id,
        kind: format!("{SEEN_MARK}{kind}"),
        feet,
        in_love: false,
    };
    let players = senses.players.iter();
    let players = players.filter(|p| distance_sq(senses.feet, p.feet) <= range * range);
    let prey = senses.near.iter();
    let prey = prey.filter(|m| hunts.contains(&&*m.kind));
    players
        .map(|p| (marked("player", p.id, p.feet), p.eye_y))
        .chain(prey.map(|m| (marked(&m.kind, m.id, m.feet), m.feet.y + PREY_EYES)))
        .collect()
}

/// The kind of an entry of what is near a mob that stands for a block that it runs from, at
/// the feet of the entry. A plugin adds it before the minds choose.
pub const SHUNNED_BLOCK: &str = "shunned:block";

/// Takes from what `mob` sees the players that it spares, so that it does not go for them on
/// sight. Who hurts it is still its target. Call it after [`Sights::tell`].
pub fn unsee_players(mob: &mut MobSense, spared: impl Fn(u128) -> bool) {
    let seen = |kind: &str| kind.strip_prefix(SEEN_MARK) == Some("player");
    mob.near.retain(|m| !(seen(&m.kind) && spared(m.id)));
}

/// The players and mobs of the type that `wants` names that the mob sees, in this tick.
pub(super) fn seen<'a>(
    senses: &MobSenses<'a>,
    wants: impl Fn(&str) -> bool + 'a,
) -> impl Iterator<Item = &'a MobNear> {
    let near = senses.near.iter();
    near.filter(move |m| m.kind.strip_prefix(SEEN_MARK).is_some_and(&wants))
}

/// The ticks that it goes on for its target, whose feet are at `at`: all of them again while
/// it sees it. `None` when it forgets it.
pub(super) fn remembered(senses: &MobSenses<'_>, at: Vec3, left: u32) -> Option<u32> {
    if senses.sees_target && senses.target == Some(at) {
        Some(MEMORY)
    } else {
        left.checked_sub(1)
    }
}

/// The blocks between two looks along a line of sight.
const SIGHT_STEP: f64 = 0.5;

/// Whether no solid block is between `from` and `to`.
///
/// `ponytail:` a block is solid as a whole, so it sees past no slab or fence. Upgrade path:
/// the traced rays of `Sights`, for golems too.
pub(super) fn sees(world: &dyn MobWorld, from: Vec3, to: Vec3) -> bool {
    let long = libm::sqrt(distance_sq(from, to));
    let mut walked = SIGHT_STEP;
    while walked < long {
        let part = walked / long;
        let off = to - from;
        let at = from + Vec3::new(off.x * part, off.y * part, off.z * part);
        if world.solid(block_of(at)) {
            return false;
        }
        walked += SIGHT_STEP;
    }
    true
}
