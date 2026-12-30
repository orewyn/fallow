//! How villagers take their beds and bells: a search for the points of interest near one,
//! then a claim of the nearest that nobody holds. One villager asks at a time.

use alloc::collections::BTreeMap;

use orewyn::Uuid;
use orewyn::chunks::mobs::MobSense;
use orewyn::mobs::block_of;
use orewyn::prelude::*;

use super::Villager;
use crate::behaviour::Bed;

/// How far a villager looks for a bed or a bell, as vanilla does.
const REACH: u32 = 48;
/// The ticks before a villager that found none looks again.
const AGAIN: u64 = 200;
/// The ticks after which an answer is given up.
const LOST: u64 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Point {
    Bed,
    Bell,
}

#[derive(Debug)]
struct Asking {
    ticket: Ticket,
    /// The number of the villager, its UUID and where it stood.
    number: u64,
    uuid: u128,
    from: BlockPos,
    world: WorldHandle,
    point: Point,
    since: u64,
    /// The point that it claims now, and the others, the nearest last.
    claimed: Option<BlockPos>,
    rest: Vec<BlockPos>,
}

#[derive(Debug, Default)]
pub(super) struct Claims {
    asking: Option<Asking>,
}

impl Claims {
    /// Searches for what `villager` lacks, when nobody else asks.
    pub(super) fn seek(
        &mut self,
        ctx: &mut Ctx,
        world: WorldHandle,
        mob: &MobSense,
        villager: &mut Villager,
        now: u64,
    ) -> Result<(), Error> {
        if self.asking.as_ref().is_some_and(|a| now < a.since + LOST) || now < villager.searches {
            return Ok(());
        }
        let (point, kind) = match (villager.mind.bed, villager.mind.bell) {
            (Some(_), Some(_)) => return Ok(()),
            // They take turns while it lacks both.
            (None, bell) if bell.is_some() || !villager.sought_bed => {
                (Point::Bed, "minecraft:home")
            }
            _ => (Point::Bell, "minecraft:meeting"),
        };
        villager.sought_bed = point == Point::Bed;
        villager.searches = now + AGAIN;
        let from = block_of(mob.feet);
        let ticket = ctx.find_points(world, from, REACH, kind)?;
        self.asking = Some(Asking {
            ticket,
            number: mob.number,
            uuid: mob.id,
            from,
            world,
            point,
            since: now,
            claimed: None,
            rest: Vec::new(),
        });
        Ok(())
    }

    /// Claims the next of the points that are left.
    fn claim(&mut self, ctx: &mut Ctx, mut asking: Asking) -> Result<(), Error> {
        let Some(at) = asking.rest.pop() else {
            return Ok(());
        };
        asking.ticket = ctx.claim_point(asking.world, Uuid(asking.uuid), at)?;
        asking.claimed = Some(at);
        self.asking = Some(asking);
        Ok(())
    }

    pub(super) fn found(
        &mut self,
        ctx: &mut Ctx,
        reply: &Answer<Vec<BlockPos>>,
    ) -> Result<(), Error> {
        let Some(mut asking) = self.asking.take_if(|a| a.ticket == reply.ticket) else {
            return Ok(());
        };
        asking.rest = reply.result.clone()?;
        let BlockPos { x, y, z } = asking.from;
        asking.rest.sort_by_key(|p| {
            let off = [p.x - x, p.y - y, p.z - z].map(i64::from);
            core::cmp::Reverse(off.iter().map(|v| v * v).sum::<i64>())
        });
        self.claim(ctx, asking)
    }

    pub(super) fn claimed(
        &mut self,
        ctx: &mut Ctx,
        reply: &Answer<bool>,
        villagers: &mut BTreeMap<u64, Villager>,
    ) -> Result<(), Error> {
        let Some(asking) = self.asking.take_if(|a| a.ticket == reply.ticket) else {
            return Ok(());
        };
        if !reply.result.clone()? {
            return self.claim(ctx, asking);
        }
        let Some((villager, at)) = villagers.get_mut(&asking.number).zip(asking.claimed) else {
            return Ok(());
        };
        let at = [at.x, at.y, at.z];
        match asking.point {
            Point::Bell => villager.mind.bell = Some(at.into()),
            // The next look at it finds which way it lies.
            Point::Bed => {
                villager.checks = 0;
                villager.mind.bed = Some(Bed {
                    head: at.into(),
                    facing: [1, 0],
                    free: false,
                });
            }
        }
        Ok(())
    }
}
