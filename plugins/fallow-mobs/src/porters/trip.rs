//! The errands of one that carries: which chest it goes to, what it does there and how long it
//! rests.

use orewyn::Uuid;
use orewyn::chunks::mobs::MobSense;
use orewyn::nbt_data::DataTarget;
use orewyn::prelude::*;

use super::chest::{self, Want};
use super::golem::Golem;
use super::load;
use crate::behaviour::reaches;

/// The ticks at a chest.
const OPEN: u64 = 60;
/// The tick at a chest of its sound.
const SOUND: u64 = 9;
/// The ticks to reach a chest before it gives up.
const STUCK: u64 = 600;
/// The ticks of rest when no chest is left to try.
const REST: u64 = 140;
/// The most chests of one errand.
const MOST_SEEN: usize = 10;

/// What a golem does at a chest, as the client shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Act {
    Takes,
    FindsNothing,
    Puts,
    FindsNoRoom,
}

impl Act {
    /// The state that the client shows.
    pub(super) const fn state(self) -> &'static str {
        match self {
            Self::Takes => "getting_item",
            Self::FindsNothing => "getting_no_item",
            Self::Puts => "dropping_item",
            Self::FindsNoRoom => "dropping_no_item",
        }
    }

    const fn sound(self) -> &'static str {
        match self {
            Self::Takes => "entity.copper_golem.no_item_get",
            Self::FindsNothing => "entity.copper_golem.no_item_no_get",
            Self::Puts => "entity.copper_golem.item_drop",
            Self::FindsNoRoom => "entity.copper_golem.item_no_drop",
        }
    }
}

/// Where an errand stands.
#[derive(Debug, Clone, Copy)]
pub(super) enum Trip {
    Rest { until: u64 },
    Go { at: [i32; 3], until: u64 },
    Open { at: [i32; 3], since: u64, act: Act },
}

/// The bottom centre of a block.
pub(super) fn centre([x, y, z]: [i32; 3]) -> [f64; 3] {
    [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5]
}

/// Where the errand of `golem` leads it, after it has done what is due in this tick.
pub(super) fn step(
    golem: &mut Golem,
    ctx: &mut Ctx,
    world: WorldHandle,
    now: u64,
    mob: &MobSense,
) -> Result<Option<[f64; 3]>, Error> {
    let want = match mob.held {
        Some(_) => Want::Store,
        None => Want::Source,
    };
    if mob.hurt {
        golem.trip = Trip::Rest { until: now };
    }
    match golem.trip {
        Trip::Rest { until } if now >= until && !mob.hurt => {
            choose(golem, ctx, world, now, mob, want)?;
        }
        Trip::Go { at, .. } if reaches(mob.feet, centre(at)) => {
            open(golem, ctx, world, now, mob, at)?;
        }
        Trip::Go { until, .. } if now >= until => golem.trip = Trip::Rest { until: now },
        Trip::Open { at, since, act } => {
            if now == since + SOUND {
                Golem::hear(ctx, world, mob.feet, act.sound())?;
            }
            if now >= since + OPEN {
                golem.trip = Trip::Rest { until: now };
                if chest::is_at(ctx, world, at, want)? {
                    exchange(golem, ctx, world, mob, at)?;
                }
            }
        }
        _ => {}
    }
    Ok(match golem.trip {
        Trip::Go { at, .. } | Trip::Open { at, .. } => Some(centre(at)),
        Trip::Rest { .. } => None,
    })
}

fn choose(
    golem: &mut Golem,
    ctx: &mut Ctx,
    world: WorldHandle,
    now: u64,
    mob: &MobSense,
    want: Want,
) -> Result<(), Error> {
    let from = <[i32; 3]>::from(orewyn::mobs::block_of(mob.feet));
    let found = if golem.seen.len() < MOST_SEEN {
        chest::nearest(ctx, world, from, want, &golem.seen)?
    } else {
        None
    };
    golem.trip = if let Some(at) = found {
        golem.seen.push(at);
        Trip::Go {
            at,
            until: now + STUCK,
        }
    } else {
        golem.seen = Vec::new();
        Trip::Rest { until: now + REST }
    };
    Ok(())
}

fn open(
    golem: &mut Golem,
    ctx: &mut Ctx,
    world: WorldHandle,
    now: u64,
    mob: &MobSense,
    at: [i32; 3],
) -> Result<(), Error> {
    let chest = ctx.container(world, at.into())?;
    let act = match &mob.held {
        None if chest.slots.is_empty() => Act::FindsNothing,
        None => Act::Takes,
        Some(held) if load::welcomes(&chest, &held.item) => Act::Puts,
        Some(_) => Act::FindsNoRoom,
    };
    golem.hand = None;
    if act == Act::Puts {
        // Only its saved data holds all of the item that it carries.
        let id = Uuid(mob.id);
        let ticket = ctx.fetch_data(DataTarget::Entity(id), "equipment.mainhand")?;
        golem.asked_hand = Some(ticket);
    }
    golem.trip = Trip::Open {
        at,
        since: now,
        act,
    };
    Ok(())
}

/// Moves the items between the chest at `at` and the hand.
fn exchange(
    golem: &mut Golem,
    ctx: &mut Ctx,
    world: WorldHandle,
    mob: &MobSense,
    at: [i32; 3],
) -> Result<(), Error> {
    let chest = ctx.container(world, at.into())?;
    if mob.held.is_none() {
        let Some((slot, rest, taken)) = load::take(&chest) else {
            return Ok(());
        };
        ctx.set_container(world, at.into(), &[(slot, rest)])?;
        golem.seen = Vec::new();
        return Golem::hold(ctx, mob.id, Some(taken));
    }
    let Some(hand) = golem.hand.take() else {
        return Ok(());
    };
    if !load::welcomes(&chest, hand.id()) {
        return Ok(());
    }
    let stack = ctx.item_properties(hand.id())?.max_stack.max(1);
    let (changed, left) = load::put(&chest, &hand, stack);
    if changed.is_empty() {
        return Ok(());
    }
    ctx.set_container(world, at.into(), &changed)?;
    if left.is_none() {
        golem.seen = Vec::new();
    }
    Golem::hold(ctx, mob.id, left)
}
