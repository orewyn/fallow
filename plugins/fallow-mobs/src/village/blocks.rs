//! What a villager changes of the blocks: its doors and its bed.

use orewyn::chunks::mobs::MobBatch;
use orewyn::prelude::*;

use super::{CHECK, Villager};
use crate::behaviour::{Bed, DoorMove};

/// The bed whose head is at `head`, and whether someone lies in it.
fn bed_at(ctx: &mut Ctx, world: WorldHandle, head: [i32; 3]) -> Result<Option<(Bed, bool)>, Error> {
    let Some(state) = ctx.block(world, head)? else {
        return Ok(None);
    };
    let name = ctx.block_state_name(state)?;
    let Some((block, properties)) = name.split_once('[') else {
        return Ok(None);
    };
    if !block.ends_with("_bed") || !properties.contains("part=head") {
        return Ok(None);
    }
    let facing = [("north", [0, -1]), ("south", [0, 1]), ("west", [-1, 0])]
        .into_iter()
        .find(|(side, _)| properties.contains(&alloc::format!("facing={side}")))
        .map_or([1, 0], |(_, by)| by);
    let bed = Bed {
        head,
        facing,
        free: true,
    };
    Ok(Some((bed, properties.contains("occupied=true"))))
}

fn set_property(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: [i32; 3],
    property: &str,
    value: bool,
) -> Result<(), Error> {
    let Some(state) = ctx.block(world, at)? else {
        return Ok(());
    };
    let value = if value { "true" } else { "false" };
    let changed = ctx.with_property(state, property, value)?;
    if changed != state {
        ctx.set_blocks(world, &[(at, changed)], false)?;
    }
    Ok(())
}

impl Villager {
    /// Gives the mind its bed as it is now. A bed that is gone is forgotten.
    pub(super) fn look_at_bed(
        &mut self,
        ctx: &mut Ctx,
        world: WorldHandle,
        batch: &MobBatch,
        now: u64,
    ) -> Result<(), Error> {
        let Some(bed) = self.mind.bed else {
            return Ok(());
        };
        if now < self.checks {
            return Ok(());
        }
        self.checks = now + CHECK;
        let Some((found, occupied)) = bed_at(ctx, world, bed.head)? else {
            // The chunk of a bed far away may not be loaded.
            if ctx.block(world, bed.head)?.is_some() {
                (self.mind.bed, self.lies) = (None, false);
            }
            return Ok(());
        };
        // Its bed is its own: only a player who lies in it keeps it out.
        let head = found.head.map(f64::from);
        let player_there = batch.players.iter().any(|p| {
            let (dx, dz) = (p.feet[0] - head[0] - 0.5, p.feet[2] - head[2] - 0.5);
            dx * dx + dz * dz < 1.0 && (p.feet[1] - head[1]).abs() < 1.0
        });
        self.mind.bed = Some(Bed {
            free: self.lies || !occupied || !player_there,
            ..found
        });
        Ok(())
    }

    /// Marks its bed as taken or free.
    pub(super) fn occupy(
        &mut self,
        ctx: &mut Ctx,
        world: WorldHandle,
        lies: bool,
    ) -> Result<(), Error> {
        if let Some(bed) = self.mind.bed.filter(|_| self.lies != lies) {
            self.lies = lies;
            set_property(ctx, world, bed.head, "occupied", lies)?;
        }
        Ok(())
    }

    /// Does what the last tick of its mind did to its bed and its doors.
    pub(super) fn change_blocks(&mut self, ctx: &mut Ctx, world: WorldHandle) -> Result<(), Error> {
        let asleep = self.mind.asleep();
        self.occupy(ctx, world, asleep)?;
        let moves: Vec<DoorMove> = self.mind.door_moves().collect();
        for (n, door) in moves.iter().enumerate() {
            set_property(ctx, world, door.at, "open", door.open)?;
            // One sound for the two halves.
            if n % 2 == 0 {
                let what = if door.open { "open" } else { "close" };
                let [x, y, z] = door.at.map(|v| f64::from(v) + 0.5);
                let sound = Sound::new(&alloc::format!("minecraft:block.wooden_door.{what}"))
                    .category(SoundCategory::Block);
                fallow_nearby::hear(ctx, world, Vec3::new(x, y, z), &sound)?;
            }
        }
        Ok(())
    }
}
