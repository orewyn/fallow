//! What `/clone` writes, in an order that neither spills a container nor breaks a block
//! that hangs on another.
//!
//! Vanilla puts barriers first. Here what could spill or break, a block that is no full cube
//! or has a block entity, is first taken away without telling its neighbours. Then the rest
//! is written, full cubes first.

use alloc::collections::BTreeSet;

use orewyn::blocks::BlockEntity;
use orewyn::prelude::*;

use super::predicate::BlockPredicate;
use super::{CloneMode, CloneOptions, Kinds, Side};

/// A block to write.
type Change = ([i32; 3], BlockState);

/// What happens to one world.
#[derive(Default)]
struct Plan {
    /// Positions that are cleared first, quietly.
    fragile: BTreeSet<[i32; 3]>,
    /// The writes that follow.
    blocks: Vec<Change>,
}

impl Plan {
    /// The builds of this world, in order.
    fn builds(
        self,
        ctx: &mut Ctx,
        world: WorldHandle,
        entities: Vec<BlockEntity>,
        updates: bool,
    ) -> Result<Vec<Build>, Error> {
        let air = ctx.block_state("minecraft:air")?;
        let cleared = Build {
            world,
            blocks: self.fragile.into_iter().map(|at| (at, air)).collect(),
            entities: Vec::new(),
            updates: false,
        };
        let written = Build {
            world,
            blocks: self.blocks,
            entities,
            updates,
        };
        Ok(Vec::from([cleared, written]))
    }
}

/// One call of [`Ctx::build`].
struct Build {
    world: WorldHandle,
    blocks: Vec<Change>,
    entities: Vec<BlockEntity>,
    updates: bool,
}

/// More blocks than [`Ctx::build`] writes in one tick.
const OVER_A_TICK: usize = 16_385;

/// Queues the builds so that either all of them are written or nothing is.
///
/// `build` writes its first part at once when nothing waits, and the instance refuses a
/// plugin more than 32768 blocks in one tick. A later build that is refused like that is
/// lost, with the first one done. So the first is made to take more than one tick, by
/// writing its last block again, which changes nothing. The others then wait behind it,
/// where a refusal is tried again.
fn queue(ctx: &mut Ctx, mut builds: Vec<Build>) -> Result<(), Error> {
    builds.retain(|b| !b.blocks.is_empty());
    let several = builds.len() > 1;
    if let Some(first) = builds.first_mut()
        && several
        && let Some(&last) = first.blocks.last()
    {
        first
            .blocks
            .resize(first.blocks.len().max(OVER_A_TICK), last);
    }
    for b in builds {
        ctx.build(b.world, b.blocks, b.entities, b.updates)?;
    }
    Ok(())
}

/// Whether taking the block away could spill its contents or break it.
fn is_fragile(
    ctx: &mut Ctx,
    kinds: &mut Kinds,
    state: BlockState,
    has_entity: bool,
) -> Result<bool, Error> {
    let properties = &kinds.of(ctx, state)?.properties;
    Ok(has_entity || !(properties.air || properties.full_cube))
}

/// The blocks and block entities of the copy, and where each comes from.
#[derive(Default)]
struct Copy {
    full: Vec<Change>,
    with_data: Vec<Change>,
    others: Vec<Change>,
    entities: Vec<BlockEntity>,
    /// The indices into the source and target of what is copied.
    picked: Vec<usize>,
}

impl Copy {
    fn pick(
        ctx: &mut Ctx,
        kinds: &mut Kinds,
        source: &Side,
        target: &Side,
        filter: &BlockPredicate,
    ) -> Result<Self, Error> {
        let mut copy = Self::default();
        for (i, (&from, &state)) in source.positions.iter().zip(&source.states).enumerate() {
            let entity = source.entities.get(&from);
            let kind = kinds.of(ctx, state)?;
            if !filter.takes(ctx, kind, entity.map(Vec::as_slice))? {
                continue;
            }
            let Some(&at) = target.positions.get(i) else {
                continue;
            };
            let list = if let Some(nbt) = entity {
                copy.entities.push(BlockEntity {
                    at: at.into(),
                    nbt: nbt.clone(),
                });
                &mut copy.with_data
            } else if kind.properties.full_cube {
                &mut copy.full
            } else {
                &mut copy.others
            };
            list.push((at, state));
            copy.picked.push(i);
        }
        Ok(copy)
    }
}

/// Copies the blocks of `source` that `filter` takes to `target`, and says how many.
pub(super) fn copy(
    ctx: &mut Ctx,
    source: &Side,
    target: &Side,
    same_world: bool,
    filter: &BlockPredicate,
    options: CloneOptions<'_>,
) -> Result<usize, Error> {
    let mut kinds = Kinds::default();
    let copy = Copy::pick(ctx, &mut kinds, source, target, filter)?;
    let barrier = ctx.block_state("minecraft:barrier")?;
    let mut into = Plan::default();
    let mut out_of = Plan::default();
    let mut count = 0;
    for &i in &copy.picked {
        let (Some(&at), Some(&old)) = (target.positions.get(i), target.states.get(i)) else {
            continue;
        };
        if is_fragile(ctx, &mut kinds, old, target.entities.contains_key(&at))? {
            into.fragile.insert(at);
        }
        let (Some(&from), Some(&state)) = (source.positions.get(i), source.states.get(i)) else {
            continue;
        };
        // Vanilla's barriers make it count every block but a barrier itself.
        count += usize::from(state != barrier);
        if options.mode != CloneMode::Move {
            continue;
        }
        if is_fragile(ctx, &mut kinds, state, source.entities.contains_key(&from))? {
            out_of.fragile.insert(from);
        } else {
            out_of
                .blocks
                .push((from, ctx.block_state("minecraft:air")?));
        }
    }
    let ticks = super::ticks::copied(ctx, &mut kinds, source, target, &copy.picked)?;
    let written = copy
        .full
        .into_iter()
        .chain(copy.with_data)
        .chain(copy.others);
    let updates = !options.strict;
    let builds = if same_world {
        // One plan, so that the source is gone before its place is written.
        into.fragile.append(&mut out_of.fragile);
        into.blocks = out_of.blocks;
        into.blocks.extend(written);
        into.builds(ctx, target.world, copy.entities, updates)?
    } else {
        into.blocks.extend(written);
        let mut builds = into.builds(ctx, target.world, copy.entities, updates)?;
        builds.extend(out_of.builds(ctx, source.world, Vec::new(), updates)?);
        builds
    };
    queue(ctx, builds)?;
    // After the blocks, also those that still wait: a tick is for the block that is then there.
    if !ticks.is_empty() {
        ctx.schedule_ticks(target.world, ticks)?;
    }
    Ok(count)
}
