//! The parrots on the shoulders of their owners, as vanilla does: one lands when it touches
//! its owner, and a jump or a fall, water, powder snow, sleep, flight, spectator mode or a
//! hit shakes it off.
//!
//! `ponytail:` after a reload or a restart it finds who carries one within a second, and a
//! fall is told by how far the feet sink, as a plugin reads no fall distance.

use alloc::collections::BTreeMap;
use alloc::collections::btree_map::Entry;

use fallow_nearby::feet;
use orewyn::Uuid;
use orewyn::chunks::mobs::{MobBatch, MobSense};
use orewyn::entities::Shoulder;
use orewyn::prelude::*;

use super::foxes::people;

/// The ticks that a parrot stays on before anything shakes it off.
const STAYS: u64 = 20;
/// The ticks before another lands on a player who was just left.
const RESTS: u64 = 100;
/// The blocks that the feet sink that shake a parrot off.
const FALL: f64 = 0.5;
/// The ticks between two looks for players who carry one that it does not know of.
const LOOKS: u64 = 20;
/// The width and height of a standing player.
const PLAYER: (f64, f64) = (0.6, 1.8);
const SIDES: [Shoulder; 2] = [Shoulder::Left, Shoulder::Right];

struct Rider {
    since: u64,
    /// Where its feet were at the last tick, and how far they have sunk without a break.
    y: f64,
    fallen: f64,
}

/// What the plugin knows of who carries a parrot, by the UUID of each player.
#[derive(Default)]
pub(crate) struct Shoulders {
    riders: BTreeMap<u128, Rider>,
    /// The tick from which each may be landed on again.
    rests: BTreeMap<u128, u64>,
    /// Who was hit since the last tick.
    hurt: Vec<PlayerHandle>,
}

/// Whether the box of the mob meets that of a player whose feet are at `player`.
fn touches(mob: &MobSense, player: Vec3) -> bool {
    let [width, height, _] = mob.size.map(f64::from);
    let near = f64::midpoint(width, PLAYER.0);
    (mob.feet.x - player.x).abs() < near
        && (mob.feet.z - player.z).abs() < near
        && mob.feet.y < player.y + PLAYER.1
        && mob.feet.y + height > player.y
}

/// Whether the player is where no parrot stays: in the air of their own, asleep, in water or
/// powder snow, or a spectator.
fn unfit(ctx: &mut Ctx, player: PlayerHandle, at: Vec3) -> Result<bool, Error> {
    if ctx.game_mode(player)? == GameMode::Spectator
        || ctx.abilities(player)?.flying
        || ctx.bed(player)?.is_some()
    {
        return Ok(true);
    }
    let world = ctx.world_of(player)?;
    let Some(state) = ctx.block(world, orewyn::mobs::block_of(at))? else {
        return Ok(false);
    };
    let name = ctx.block_state_name(state)?;
    Ok(["minecraft:water", "minecraft:powder_snow"]
        .iter()
        .any(|block| name.split('[').next() == Some(block))
        || name.contains("waterlogged=true"))
}

impl Shoulders {
    /// A hit shakes the parrot off at the next tick.
    pub(super) fn hit(&mut self, player: PlayerHandle) {
        self.hurt.push(player);
    }

    /// Puts each tamed parrot of `batch` that touches its owner onto a free shoulder.
    pub(super) fn land(
        &mut self,
        ctx: &mut Ctx,
        world: WorldHandle,
        batch: &MobBatch,
    ) -> Result<(), Error> {
        let wants = |m: &&MobSense| {
            m.kind == "parrot" && m.tamed && !m.sitting && m.leash.is_none() && m.riders.is_empty()
        };
        for mob in batch.mobs.iter().filter(wants) {
            let owner = |p: &&orewyn::chunks::mobs::MobPlayer| mob.owner == Some(p.feet);
            let Some(owner) = batch.players.iter().find(owner) else {
                continue;
            };
            let resting = self.rests.get(&owner.id).is_some_and(|&t| ctx.tick() < t);
            if resting || !touches(mob, owner.feet) {
                continue;
            }
            let Some(player) = ctx.player_by_uuid(Uuid(owner.id))? else {
                continue;
            };
            if unfit(ctx, player.handle, owner.feet)? {
                continue;
            }
            let mut free = None;
            for side in SIDES {
                if free.is_none() && ctx.shoulder(player.handle, side)?.is_none() {
                    free = Some(side);
                }
            }
            if let Some(side) = free {
                ctx.move_to_shoulder(world, Uuid(mob.id), player.handle, side)?;
                let now = ctx.tick();
                let y = owner.feet.y;
                let rider = self.riders.entry(owner.id).or_insert(Rider {
                    since: now,
                    y,
                    fallen: 0.0,
                });
                rider.since = now;
                // One each time: the shoulders are read as the last tick left them.
                self.rests.insert(owner.id, now + 1);
            }
        }
        Ok(())
    }

    /// Takes off the parrots of the players who shake them off.
    pub(super) fn tick(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        let now = ctx.tick();
        let hurt = core::mem::take(&mut self.hurt);
        self.rests.retain(|_, until| now < *until);
        if self.riders.is_empty() && !now.is_multiple_of(LOOKS) {
            return Ok(());
        }
        let people = people(ctx);
        self.riders
            .retain(|uuid, _| people.iter().any(|(_, known)| known == uuid));
        for (player, uuid) in people {
            let Some(at) = feet(ctx, player) else {
                continue;
            };
            if let Entry::Vacant(unknown) = self.riders.entry(uuid) {
                if now.is_multiple_of(LOOKS) && carries(ctx, player)? {
                    unknown.insert(Rider {
                        since: now,
                        y: at.y,
                        fallen: 0.0,
                    });
                }
                continue;
            }
            let shaken = hurt.contains(&player) || unfit(ctx, player, at)?;
            let Some(rider) = self.riders.get_mut(&uuid) else {
                continue;
            };
            let sunk = rider.y - at.y;
            rider.fallen = if sunk > 0.0 { rider.fallen + sunk } else { 0.0 };
            rider.y = at.y;
            if (shaken || rider.fallen > FALL) && now > rider.since + STAYS {
                let world = ctx.world_of(player)?;
                for side in SIDES {
                    // As vanilla, which puts it back this far above the feet.
                    let to = Vec3::new(at.x, at.y + 0.7, at.z);
                    ctx.take_off_shoulder(world, player, side, to)?;
                }
                self.riders.remove(&uuid);
                self.rests.insert(uuid, now + RESTS);
            }
        }
        Ok(())
    }
}

/// Whether anything sits on a shoulder of the player.
fn carries(ctx: &mut Ctx, player: PlayerHandle) -> Result<bool, Error> {
    Ok(ctx.shoulder(player, Shoulder::Left)?.is_some()
        || ctx.shoulder(player, Shoulder::Right)?.is_some())
}
