//! The blocks that silverfish hide in, come out of and break.

use alloc::collections::BTreeMap;
use alloc::collections::btree_map::Entry;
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
/// How far a call reaches to the side, and up or down.
const SIDE: i32 = 10;
const HEIGHT: i32 = 5;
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
/// Puts the idle silverfish of `batch` into the stone beside them, now and then. `calls`
/// counts the batches.
pub(in super::super) fn hide(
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
pub(super) fn wake(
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
        if let Entry::Vacant(unknown) = plain.entry(state.0) {
            unknown.insert(host_of(&ctx.block_state_name(state)?));
        }
        let host = plain.get(&state.0).cloned().flatten();
        let Some(host) = host else {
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

pub(super) fn come_out(ctx: &mut Ctx, world: WorldHandle, at: BlockPos) -> Result<(), Error> {
    let feet = [
        f64::from(at.x) + 0.5,
        f64::from(at.y),
        f64::from(at.z) + 0.5,
    ];
    ctx.summon(world, "silverfish", feet, 0.0, None)
}

/// The block that the infested state `full` hides as, with its properties.
pub(super) fn host_of(full: &str) -> Option<String> {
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

pub(super) fn rule(ctx: &mut Ctx, world: WorldHandle, name: &str) -> Result<bool, Error> {
    Ok(ctx.game_rule(world, name)? == "true")
}
