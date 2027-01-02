//! The skeleton trap of vanilla: a strike of a storm now and then leaves a skeleton horse,
//! which springs into four skeletons on four horses when a player comes close.
//!
//! `ponytail:` the helmets and bows of the skeletons are never enchanted and the horses are
//! not tamed. Upgrade path: the gear by the difficulty, and the taming that riding needs.

use alloc::collections::BTreeSet;
use alloc::format;

use orewyn::prelude::*;
use orewyn::world::host::worlds::read;

mod mobs;

pub(crate) use mobs::summon;
use mobs::{ARMS, AROUND, MOUNT, RIDER, TRAP, Waiting, mount, traps_near};

/// The ticks between two calls of [`Traps::tick`].
pub const TRAP_EVERY: u32 = 4;

/// How near a player springs a trap.
const NEAR: f64 = 10.0;
/// The ticks after which a trap that nobody came to is gone.
const LIFE: u64 = 18_000;
/// The horses that come besides the trap's own.
const COMPANY: usize = 3;

/// A place of a world, and the game time at which to look at it again.
#[derive(Debug)]
struct Place {
    world: String,
    at: Vec3,
    due: u64,
}

/// The skeleton traps of the worlds whose mobs the plugin runs. A plugin passes each strike
/// of a storm to [`Traps::strike`] before it comes down and to [`Traps::struck`] once it did,
/// and calls [`Traps::tick`] every [`TRAP_EVERY`] ticks.
#[derive(Debug, Default)]
pub struct Traps {
    /// The worlds whose mobs the plugin runs, by the slot and generation of their handles.
    run: BTreeSet<(u32, u32)>,
    /// The traps that wait, to remove those that nobody meets.
    waiting: Vec<Place>,
    /// The strikes that are about to leave a trap, until their bolts come down.
    coming: Vec<(String, BlockPos)>,
    /// The sprung traps whose skeletons are not yet on their horses.
    sprung: Vec<Place>,
}

impl Traps {
    /// Takes note that the plugin runs the mobs of the world of a handle of the contract.
    pub fn runs(&mut self, slot: u32, generation: u32) {
        self.run.insert((slot, generation));
    }

    /// A strike of a storm is about to hit the block `at` of the world `name`. Returns `true`
    /// if it leaves a trap, with vanilla's chance, and the caller then makes the bolt
    /// harmless. It only reads, so a handler can call it while it decides.
    ///
    /// # Errors
    ///
    /// When the host refuses a read.
    pub fn strike(&mut self, ctx: &mut Ctx, name: &str, at: BlockPos) -> Result<bool, Error> {
        // A strike that another plugin cancelled never came down.
        self.coming.retain(|(w, p)| w != name || *p != at);
        let world = ctx.world(name)?;
        if !self.runs_in(world) || ctx.game_rule(world, "spawn_mobs")? != "true" {
            return Ok(false);
        }
        let difficulty = ctx.local_difficulty(world, at)?;
        let below = BlockPos { y: at.y - 1, ..at };
        let on_rod = match ctx.block(world, below)? {
            Some(state) => ctx.block_state_name(state)?.contains("lightning_rod"),
            None => false,
        };
        let trap = !on_rod && leaves_trap(difficulty, ctx.random(0).below(ROLLS));
        if trap {
            self.coming.push((name.to_string(), at));
        }
        Ok(trap)
    }

    /// The bolt of a strike of a storm came down at `at` of the world `name`: leaves the
    /// trap horse, if [`Traps::strike`] said that it does.
    ///
    /// # Errors
    ///
    /// When the host refuses the horse.
    pub fn struck(&mut self, ctx: &mut Ctx, name: &str, at: BlockPos) -> Result<(), Error> {
        let Some(found) = self.coming.iter().position(|(w, p)| w == name && *p == at) else {
            return Ok(());
        };
        self.coming.swap_remove(found);
        let world = ctx.world(name)?;
        let floor = Vec3 {
            x: f64::from(at.x) + 0.5,
            y: f64::from(at.y),
            z: f64::from(at.z) + 0.5,
        };
        let due = ctx.game_time(world)? + LIFE;
        let tag = format!("{TRAP}{due}");
        summon(ctx, world, "skeleton_horse", floor, &tag, "")?;
        self.waiting.push(Place {
            world: name.to_string(),
            at: floor,
            due,
        });
        Ok(())
    }

    /// Springs the traps that a player came to, removes those that are over and puts the
    /// skeletons of sprung ones on their horses.
    ///
    /// # Errors
    ///
    /// When the host refuses a call.
    pub fn tick(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        for place in core::mem::take(&mut self.sprung) {
            let world = ctx.world(&place.world)?;
            mount(ctx, world, place.at)?;
        }
        let mut seen = Vec::new();
        for player in ctx.players()? {
            if !self.runs_in(player.world) || ctx.game_mode(player.handle)? == GameMode::Spectator {
                continue;
            }
            let world = player.world;
            for horse in traps_near(ctx, world, player.position, NEAR)? {
                if !seen.contains(&horse.uuid) {
                    seen.push(horse.uuid);
                    self.meet(ctx, world, &horse)?;
                }
            }
        }
        self.expire(ctx)
    }

    fn runs_in(&self, world: WorldHandle) -> bool {
        let handle = world.to_wit();
        self.run.contains(&(handle.slot, handle.generation))
    }

    /// A player is near the waiting horse `horse`.
    fn meet(&mut self, ctx: &mut Ctx, world: WorldHandle, horse: &Waiting) -> Result<(), Error> {
        if ctx.game_time(world)? >= horse.due {
            return ctx.remove_any(horse.uuid);
        }
        ctx.remove_tag_any(horse.uuid, &format!("{TRAP}{}", horse.due))?;
        ctx.add_tag_any(horse.uuid, MOUNT)?;
        let at = horse.at;
        ctx.strike_lightning(world, at, true)?;
        for _ in 0..COMPANY {
            summon(ctx, world, "skeleton_horse", at, MOUNT, "")?;
        }
        for _ in 0..=COMPANY {
            summon(ctx, world, "skeleton", at, RIDER, ARMS)?;
        }
        self.sprung.push(Place {
            world: read::id(world.to_wit()).map_err(Error::from)?,
            at,
            due: 0,
        });
        Ok(())
    }

    /// Removes the horses that nobody came to in time. One whose chunk is not loaded now
    /// is removed when a player next meets it.
    fn expire(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        let mut kept = Vec::new();
        for place in core::mem::take(&mut self.waiting) {
            let world = ctx.world(&place.world)?;
            if ctx.game_time(world)? < place.due {
                kept.push(place);
                continue;
            }
            for horse in traps_near(ctx, world, place.at, AROUND)? {
                if horse.due <= place.due {
                    ctx.remove_any(horse.uuid)?;
                }
            }
        }
        self.waiting = kept;
        Ok(())
    }
}

/// The rolls that [`leaves_trap`] chooses from.
const ROLLS: u64 = 1_000_000;

/// Vanilla's chance of a trap: a hundredth of the local difficulty. `roll` is below
/// [`ROLLS`].
fn leaves_trap(difficulty: f32, roll: u64) -> bool {
    let roll = u32::try_from(roll).unwrap_or(u32::MAX);
    f64::from(roll) < f64::from(difficulty) * 10_000.0
}

#[cfg(test)]
mod tests {
    use super::leaves_trap;

    #[test]
    fn a_trap_comes_with_a_hundredth_of_the_local_difficulty() {
        assert!(leaves_trap(1.5, 14_999));
        assert!(!leaves_trap(1.5, 15_000));
        assert!(!leaves_trap(0.0, 0), "none on peaceful");
    }
}
