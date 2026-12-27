//! `/clone`, with vanilla's checks, order and messages.

mod options;
mod predicate;
mod write;

use alloc::collections::BTreeMap;
use alloc::collections::btree_map::Entry;
use alloc::format;

use orewyn::blocks::BlockEntity;
use orewyn::prelude::*;

use crate::blocks::{Area, check_size};

pub use options::{CloneFilter, CloneMode, CloneOptions};
use predicate::BlockPredicate;

/// The most positions that the instance reads in one call.
const READ: usize = 65_536;

/// What `/clone` copies, and where to.
#[derive(Debug, Clone, Copy)]
pub struct CloneRequest<'a> {
    /// The world of the box; the sender's when `None`.
    pub from: Option<&'a str>,
    /// The box to copy.
    pub source: Area,
    /// The world of the copy; the sender's when `None`.
    pub to: Option<&'a str>,
    /// The lowest corner of the copy.
    pub destination: [i32; 3],
    /// The words after the destination.
    pub options: CloneOptions<'a>,
}

/// What there is to know of a block state.
struct Kind {
    name: String,
    properties: BlockProperties,
}

/// The block states that were asked about.
#[derive(Default)]
struct Kinds(BTreeMap<u32, Kind>);

impl Kinds {
    fn of(&mut self, ctx: &mut Ctx, state: BlockState) -> Result<&Kind, Error> {
        Ok(match self.0.entry(state.0) {
            Entry::Occupied(known) => known.into_mut(),
            Entry::Vacant(free) => {
                let name = ctx.block_state_name(state)?;
                let properties = ctx.block_properties(state)?;
                free.insert(Kind { name, properties })
            }
        })
    }
}

/// A box in one world, as it is now.
struct Side {
    world: WorldHandle,
    positions: Vec<[i32; 3]>,
    states: Vec<BlockState>,
    /// The NBT of the block entities of the box's chunks.
    entities: BTreeMap<[i32; 3], Vec<u8>>,
}

impl Side {
    fn read(ctx: &mut Ctx, world: WorldHandle, area: Area) -> Result<Self, Error> {
        let positions = area.positions();
        let mut states = Vec::with_capacity(positions.len());
        for part in positions.chunks(READ) {
            for state in ctx.blocks(world, part)? {
                states.push(state.ok_or_else(not_loaded)?);
            }
        }
        let [low, high] = area.corners();
        let chunks: Vec<[i32; 2]> = (low[0] >> 4..=high[0] >> 4)
            .flat_map(|x| (low[2] >> 4..=high[2] >> 4).map(move |z| [x, z]))
            .collect();
        let entities = ctx
            .block_entities(world, &chunks)?
            .into_iter()
            .map(|BlockEntity { at, nbt }| (at.into(), nbt))
            .collect();
        Ok(Self {
            world,
            positions,
            states,
            entities,
        })
    }
}

fn not_loaded() -> Error {
    Error::new("That position is not loaded")
}

/// The world that `name` names, else the sender's.
fn world_of(ctx: &mut Ctx, name: &str) -> Result<WorldHandle, Error> {
    ctx.world(name)
        .map_err(|_| Error::from(format!("Unknown dimension '{name}'")))
}

/// Whether both corners of the box can be read.
fn check_loaded(ctx: &mut Ctx, world: WorldHandle, area: Area) -> Result<(), Error> {
    if ctx.blocks(world, &area.corners())?.contains(&None) {
        return Err(not_loaded());
    }
    Ok(())
}

/// `/clone` by a sender in the world `world`, and how many blocks it cloned. The blocks are
/// written with [`Ctx::build`], so a large box takes some ticks.
///
/// # Errors
///
/// When a world or the filter is unknown, the boxes overlap, are too large or not loaded,
/// or nothing is cloned, with vanilla's message.
pub fn clone_blocks(
    ctx: &mut Ctx,
    world: &str,
    request: CloneRequest<'_>,
) -> Result<(usize, Text), Error> {
    let from_name = request.from.unwrap_or(world);
    let to_name = request.to.unwrap_or(world);
    let from = world_of(ctx, from_name)?;
    let to = world_of(ctx, to_name)?;
    let source = request.source;
    let target = source.moved_to(request.destination);
    check_loaded(ctx, from, source)?;
    check_loaded(ctx, to, target)?;
    let same = from_name == to_name;
    let mode = request.options.mode;
    if mode == CloneMode::Normal && same && source.intersects(target) {
        return Err(Error::new(
            "The source and destination areas cannot overlap",
        ));
    }
    let rules = world_of(ctx, world)?;
    check_size(ctx, rules, source, "area")?;
    let filter = BlockPredicate::of(ctx, request.options.filter)?;
    let source = Side::read(ctx, from, source)?;
    let target = Side::read(ctx, to, target)?;
    let count = write::copy(ctx, &source, &target, same, &filter, request.options)?;
    if count == 0 {
        return Err(Error::new("No blocks were cloned"));
    }
    Ok((count, text!("Successfully cloned {count} block(s)")))
}
