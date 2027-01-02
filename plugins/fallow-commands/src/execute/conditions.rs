//! Whether what `execute if` names is so, once its words are resolved.

use alloc::format;

use orewyn::cmd::Arg;
use orewyn::events::CommandSource;
use orewyn::prelude::*;

use super::chain::{Op, Step};
use super::place::block;
use crate::biomes::{biome_of, tagged};
use crate::blocks::namespaced;
use crate::clone::{BlockPredicate, CloneFilter, Kinds};
use crate::loaded::not_loaded;

/// The most blocks that `if blocks` compares, vanilla's `max_block_modifications`.
const MAX_BLOCKS: i64 = 32_768;
/// The blocks of one read.
const READ: usize = 4_096;

/// Whether the condition holds before `unless`, and what it counts.
pub(super) struct Held {
    pub yes: bool,
    pub count: Option<i64>,
}

fn plain(yes: bool) -> Held {
    Held { yes, count: None }
}

/// The block that the value at `at` of an answer names.
fn pos(values: &[Arg], at: usize) -> Result<[i32; 3], Error> {
    match values.get(at) {
        Some(Arg::Position(p)) => Ok(block(*p)),
        _ => Err(Error::new("Expected a block position")),
    }
}

pub(super) fn holds(
    ctx: &mut Ctx,
    source: &CommandSource,
    step: &Step,
    values: &[Arg],
) -> Result<Held, Error> {
    match step.op {
        Op::Entity => {
            let found = match values.first() {
                Some(Arg::Entities(found)) => found.len(),
                _ => 0,
            };
            let count = i64::try_from(found).unwrap_or(i64::MAX);
            Ok(Held {
                yes: count > 0,
                count: Some(count),
            })
        }
        Op::Function => Ok(plain(matches!(values.first(), Some(Arg::Bool(true))))),
        Op::Dimension => {
            let world = ctx.world(&source.world)?;
            Ok(plain(ctx.dimension(world)? == namespaced(step.arg(0))))
        }
        Op::Loaded => {
            let world = ctx.world(&source.world)?;
            let states = ctx.blocks(world, &[pos(values, 0)?])?;
            Ok(plain(states.first().is_some_and(Option::is_some)))
        }
        Op::Block => is_block(ctx, source, step, pos(values, 0)?),
        Op::Biome => is_biome(ctx, source, step.arg(1), pos(values, 0)?),
        Op::Blocks => {
            let corners = [pos(values, 0)?, pos(values, 1)?, pos(values, 2)?];
            let same = same_blocks(ctx, source, corners, step.arg(3) == "masked")?;
            Ok(Held {
                yes: same.is_some(),
                count: same,
            })
        }
        _ => Err(Error::new("Not a condition")),
    }
}

fn is_block(
    ctx: &mut Ctx,
    source: &CommandSource,
    step: &Step,
    at: [i32; 3],
) -> Result<Held, Error> {
    let world = ctx.world(&source.world)?;
    let wanted = BlockPredicate::of(ctx, CloneFilter::Matching(step.arg(1)))?;
    let Some(state) = ctx.blocks(world, &[at])?.first().copied().flatten() else {
        return Ok(plain(false));
    };
    let entities = ctx.block_entities(world, &[[at[0] >> 4, at[2] >> 4]])?;
    let entity = entities.iter().find(|e| <[i32; 3]>::from(e.at) == at);
    let mut kinds = Kinds::default();
    let kind = kinds.of(ctx, state)?;
    let entity = entity.map(|e| e.nbt.as_slice());
    Ok(plain(wanted.takes(ctx, kind, entity)?))
}

fn is_biome(
    ctx: &mut Ctx,
    source: &CommandSource,
    wanted: &str,
    at: [i32; 3],
) -> Result<Held, Error> {
    let wanted = match wanted.strip_prefix('#') {
        Some(tag) => tagged(ctx, tag)?,
        None => Vec::from([biome_of(ctx, wanted)?]),
    };
    let world = ctx.world(&source.world)?;
    let here = ctx.biomes(world, &[at])?.first().copied().flatten();
    Ok(plain(here.is_some_and(|b| wanted.contains(&b))))
}

/// How many blocks of the box of the first two corners are the same at the third, or `None`
/// if one differs.
// ponytail: the data of block entities is not compared, as the built-in command does not
// either. Upgrade path: compare their tags as vanilla does.
fn same_blocks(
    ctx: &mut Ctx,
    source: &CommandSource,
    [a, b, to]: [[i32; 3]; 3],
    masked: bool,
) -> Result<Option<i64>, Error> {
    let low = [0, 1, 2].map(|i| a[i].min(b[i]));
    let high = [0, 1, 2].map(|i| a[i].max(b[i]));
    let volume: i64 = (0..3)
        .map(|i| i64::from(high[i]) - i64::from(low[i]) + 1)
        .product();
    if volume > MAX_BLOCKS {
        return Err(Error::from(format!(
            "Too many blocks in the specified area (maximum {MAX_BLOCKS}, specified {volume})"
        )));
    }
    let mut here = Vec::new();
    for x in low[0]..=high[0] {
        for y in low[1]..=high[1] {
            here.extend((low[2]..=high[2]).map(|z| [x, y, z]));
        }
    }
    let there: Vec<[i32; 3]> = here
        .iter()
        .map(|at| [0, 1, 2].map(|i| to[i].wrapping_add(at[i].wrapping_sub(low[i]))))
        .collect();
    let world = ctx.world(&source.world)?;
    let mut kinds = Kinds::default();
    let mut compared = 0;
    for (here, there) in here.chunks(READ).zip(there.chunks(READ)) {
        let read = ctx.blocks(world, here)?;
        let other = ctx.blocks(world, there)?;
        for (state, other) in read.into_iter().zip(other) {
            let (Some(state), Some(other)) = (state, other) else {
                return Err(not_loaded());
            };
            if masked && kinds.of(ctx, state)?.is_air() {
                continue;
            }
            if state != other {
                return Ok(None);
            }
            compared += 1;
        }
    }
    Ok(Some(compared))
}
