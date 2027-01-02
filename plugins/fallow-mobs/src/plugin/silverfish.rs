//! What silverfish do with infested blocks: one comes out of a block that a player breaks, a
//! hurt one wakes those in the blocks around it, and an idle one goes into stone.
//!
//! `ponytail:` only a player's break lets one out, not an explosion, as no hook says why a
//! block is gone. Upgrade path: a block hook of Orewyn for the drops of a destroyed block.

use alloc::collections::BTreeMap;
use alloc::format;

use orewyn::Uuid;
use orewyn::chunks::mobs::{MobBatch, MobSense};
use orewyn::chunks::ticks::TickRandom;
use orewyn::mobs::block_of;
use orewyn::prelude::*;

/// The blocks that a silverfish can hide in, each of which has an infested one.
const HOSTS: [&str; 7] = [
    "stone",
    "cobblestone",
    "stone_bricks",
    "mossy_stone_bricks",
    "cracked_stone_bricks",
    "chiseled_stone_bricks",
    "deepslate",
];
const INFESTED: &str = "minecraft:infested_";
/// The ticks from a hurt to the call, and how far it reaches to the side and up or down.
const CALL_AFTER: u32 = 20;
const SIDE: i32 = 10;
const HEIGHT: i32 = 5;
/// The ticks from a break to the silverfish, as the block goes after the event.
const BROKEN_AFTER: u32 = 2;
/// One idle tick in this many, a silverfish tries to hide.
const HIDES: u32 = 10;
/// Where it looks, as steps from the block that it is in.
const FACES: [[i32; 3]; 6] = [
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
    [-1, 0, 0],
    [1, 0, 0],
];
/// How far a hurt one can get before it calls.
const FLED: f64 = 16.0;

/// A silverfish that was hurt and calls soon.
struct Caller {
    world: String,
    at: Vec3,
    left: u32,
}

/// The silverfish that are about to come out or to call.
#[derive(Default)]
pub(super) struct Infested {
    /// The infested blocks that a player is about to break, with the ticks to wait.
    broken: Vec<(String, BlockPos, u32)>,
    calling: BTreeMap<u128, Caller>,
}

impl Infested {
    /// Notes a break that lets a silverfish out: not in creative, and not with silk touch,
    /// which drops the block.
    pub(super) fn breaking(
        &mut self,
        ctx: &mut Ctx,
        event: &PlayerBreakBlock,
    ) -> Result<(), Error> {
        if !event.drops.is_empty() || ctx.game_mode(event.player)? == GameMode::Creative {
            return Ok(());
        }
        let name = ctx.event_world().to_string();
        let world = ctx.world(&name)?;
        if infested_at(ctx, world, event.block)? && rule(ctx, world, "block_drops")? {
            self.broken.push((name, event.block, BROKEN_AFTER));
        }
        Ok(())
    }

    /// Starts the wait of one that something alive hurt.
    pub(super) fn hurt(&mut self, world: &str, event: &EntityDamage) {
        if event.entity.kind != "silverfish" || event.attacker.is_none() {
            return;
        }
        let world = world.to_string();
        let at = event.entity.position;
        self.calling.entry(event.entity.uuid.0).or_insert(Caller {
            world,
            at,
            left: CALL_AFTER,
        });
    }

    /// Lets out those of broken blocks, and wakes those that a hurt one calls.
    pub(super) fn tick(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        let mut gone = Vec::new();
        self.broken.retain_mut(|(world, at, left)| {
            *left -= 1;
            if *left == 0 {
                gone.push((world.clone(), *at));
            }
            *left > 0
        });
        for (world, at) in gone {
            let world = ctx.world(&world)?;
            // Another plugin can still have cancelled the break.
            if !infested_at(ctx, world, at)? {
                come_out(ctx, world, at)?;
            }
        }
        let mut due = Vec::new();
        self.calling.retain(|&id, caller| {
            caller.left -= 1;
            if caller.left == 0 {
                due.push((id, caller.world.clone(), caller.at));
            }
            caller.left > 0
        });
        for (id, world, at) in due {
            let world = ctx.world(&world)?;
            // A dead one calls nobody.
            let near = ctx.mobs_near(world, at, FLED)?;
            if let Some(mob) = near.iter().find(|m| m.uuid.0 == id) {
                wake(
                    ctx,
                    world,
                    block_of(mob.position),
                    TickRandom::new(&[u64_of(id)]),
                )?;
            }
        }
        Ok(())
    }
}

/// Puts the idle silverfish of `batch` into the stone beside them, now and then. `calls`
/// counts the batches.
pub(super) fn hide(
    ctx: &mut Ctx,
    world: WorldHandle,
    batch: &MobBatch,
    calls: u64,
) -> Result<(), Error> {
    let idle = |m: &&MobSense| m.kind == "silverfish" && m.target.is_none() && !m.attacked;
    let mut griefs = None;
    for mob in batch.mobs.iter().filter(idle) {
        let mut random = TickRandom::new(&[mob.seed, calls]);
        if random.next_below(HIDES) != 0 {
            continue;
        }
        if griefs.is_none() {
            griefs = Some(rule(ctx, world, "mob_griefing")?);
        }
        if griefs != Some(true) {
            return Ok(());
        }
        let face = FACES[random.next_below(6) as usize];
        let Vec3 { x, y, z } = mob.feet;
        let at = offset(block_of(Vec3 { x, y: y + 0.5, z }), face);
        let Some(state) = ctx.block(world, at)? else {
            continue;
        };
        let full = ctx.block_state_name(state)?;
        if let Some(infested) = infested_of(&full) {
            let infested = ctx.block_state(&infested)?;
            ctx.set_blocks(world, &[(at, infested)], true)?;
            ctx.remove_any(Uuid(mob.id))?;
        }
    }
    Ok(())
}

/// Breaks infested blocks around `at`, the nearest heights first, and stops after each with
/// half a chance. Without `mob_griefing` each turns into its host and nothing comes out.
fn wake(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: BlockPos,
    mut random: TickRandom,
) -> Result<(), Error> {
    let places: Vec<BlockPos> = around(HEIGHT)
        .flat_map(|y| around(SIDE).flat_map(move |x| around(SIDE).map(move |z| [x, y, z])))
        .map(|step| offset(at, step))
        .collect();
    let states = ctx.blocks(world, &places)?;
    let griefs = rule(ctx, world, "mob_griefing")?;
    let mut plain = BTreeMap::new();
    for (&place, state) in places.iter().zip(states) {
        let Some(state) = state else {
            continue;
        };
        let host = match plain.get(&state.0) {
            Some(host) => host,
            None => {
                let full = ctx.block_state_name(state)?;
                plain.entry(state.0).or_insert(host_of(&full))
            }
        };
        let Some(host) = host.clone() else {
            continue;
        };
        if griefs {
            let air = ctx.block_state("minecraft:air")?;
            ctx.set_blocks(world, &[(place, air)], true)?;
            come_out(ctx, world, place)?;
        } else {
            let host = ctx.block_state(&host)?;
            ctx.set_blocks(world, &[(place, host)], true)?;
        }
        if random.next_below(2) == 0 {
            break;
        }
    }
    Ok(())
}

fn come_out(ctx: &mut Ctx, world: WorldHandle, at: BlockPos) -> Result<(), Error> {
    let feet = [
        f64::from(at.x) + 0.5,
        f64::from(at.y),
        f64::from(at.z) + 0.5,
    ];
    ctx.summon(world, "silverfish", feet, 0.0, None)
}

fn infested_at(ctx: &mut Ctx, world: WorldHandle, at: BlockPos) -> Result<bool, Error> {
    let Some(state) = ctx.block(world, at)? else {
        return Ok(false);
    };
    Ok(host_of(&ctx.block_state_name(state)?).is_some())
}

fn rule(ctx: &mut Ctx, world: WorldHandle, name: &str) -> Result<bool, Error> {
    Ok(ctx.game_rule(world, name)? == "true")
}

/// The block that the infested state `full` hides as, with its properties.
fn host_of(full: &str) -> Option<String> {
    let host = full.strip_prefix(INFESTED)?;
    Some(format!("minecraft:{host}"))
}

/// The infested state of the state `full`, if a silverfish can hide in it.
fn infested_of(full: &str) -> Option<String> {
    let block = full.strip_prefix("minecraft:")?;
    let name = block.split('[').next()?;
    HOSTS.contains(&name).then(|| format!("{INFESTED}{block}"))
}

/// 0, 1, -1 and so on to `far` and `-far`.
fn around(far: i32) -> impl Iterator<Item = i32> {
    core::iter::once(0).chain((1..=far).flat_map(|n| [n, -n]))
}

fn offset(at: BlockPos, [x, y, z]: [i32; 3]) -> BlockPos {
    BlockPos {
        x: at.x + x,
        y: at.y + y,
        z: at.z + z,
    }
}

#[allow(
    clippy::cast_possible_truncation,
    reason = "a seed takes any bits of the ID"
)]
fn u64_of(id: u128) -> u64 {
    id as u64
}
