//! What `/data` reads and changes: a block entity, an entity or a command storage.

use alloc::format;

use orewyn::blocks::BlockEntity;
use orewyn::chunks::tag::binary;
use orewyn::cmd::Entity;
use orewyn::nbt_data::{Compound, DataTarget, Tag};
use orewyn::prelude::*;

use crate::loaded::check_loaded;

/// One source or target of `/data`.
#[derive(Debug, Clone)]
pub enum DataSpot {
    /// The block entity at a block.
    Block(WorldHandle, BlockPos),
    /// An entity or an online player. Vanilla refuses to change a player.
    Entity(Entity),
    /// A command storage, by the ID that [`storage_id`] gives.
    Storage(String),
}

/// The ID of a command storage as vanilla writes it, with its namespace.
#[must_use]
pub fn storage_id(id: &str) -> String {
    if id.contains(':') {
        id.into()
    } else {
        format!("minecraft:{id}")
    }
}

impl DataSpot {
    /// Whether two spots are the same data.
    pub(super) fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Block(world, at), Self::Block(other_world, other_at)) => {
                world == other_world && at == other_at
            }
            (Self::Entity(one), Self::Entity(other)) => one.uuid == other.uuid,
            (Self::Storage(one), Self::Storage(other)) => one == other,
            _ => false,
        }
    }

    /// What `host:nbt` calls it; a block has calls of its own.
    pub(super) fn target(&self) -> Option<DataTarget<'_>> {
        match self {
            Self::Block(..) => None,
            Self::Entity(entity) => Some(DataTarget::Entity(&entity.uuid)),
            Self::Storage(id) => Some(DataTarget::Storage(id)),
        }
    }

    /// Refuses a change of a player.
    pub(super) fn check_change(&self) -> Result<(), Error> {
        match self {
            Self::Entity(entity) if entity.player.is_some() => {
                Err(Error::new("Unable to modify player data"))
            }
            _ => Ok(()),
        }
    }

    /// The message after a change.
    pub(super) fn modified(&self, ctx: &mut Ctx) -> Result<String, Error> {
        Ok(match self {
            Self::Block(_, BlockPos { x, y, z }) => {
                format!("Modified block data of {x}, {y}, {z}")
            }
            Self::Entity(entity) => format!("Modified entity data of {}", name(ctx, entity)?),
            Self::Storage(id) => format!("Modified storage {id}"),
        })
    }

    /// The message before the data that `get` shows.
    pub(super) fn query(&self, ctx: &mut Ctx) -> Result<String, Error> {
        Ok(match self {
            Self::Block(_, BlockPos { x, y, z }) => {
                format!("{x}, {y}, {z} has the following block data: ")
            }
            Self::Entity(entity) => {
                format!("{} has the following entity data: ", name(ctx, entity)?)
            }
            Self::Storage(id) => format!("Storage {id} has the following contents: "),
        })
    }

    /// The message of `get` with a scale.
    pub(super) fn scaled(
        &self,
        ctx: &mut Ctx,
        path: &str,
        scale: f64,
        value: i32,
    ) -> Result<String, Error> {
        let of = match self {
            Self::Block(_, BlockPos { x, y, z }) => format!("on block {x}, {y}, {z}"),
            Self::Entity(entity) => format!("on {}", name(ctx, entity)?),
            Self::Storage(id) => format!("in storage {id}"),
        };
        Ok(format!(
            "{path} {of} after scale factor of {scale:.2} is {value}"
        ))
    }
}

/// A player's name, or the type of a mob.
fn name(ctx: &mut Ctx, entity: &Entity) -> Result<String, Error> {
    match entity.player {
        Some(player) => ctx.player_name(player),
        None => Ok(entity.kind.clone()),
    }
}

/// The NBT of the block entity at a block, with its position, as vanilla shows it.
pub(super) fn read_block(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: BlockPos,
) -> Result<Compound, Error> {
    check_loaded(ctx, world, &[at.into()])?;
    let found = ctx.block_entities(world, &[[at.x >> 4, at.z >> 4]])?;
    let mut data = match found.into_iter().find(|e| e.at == at) {
        Some(entity) => {
            binary::read(&entity.nbt).map_err(|_| Error::new("The block entity does not read"))?
        }
        None => unwritten(ctx, world, at)?,
    };
    for (key, value) in [("x", at.x), ("y", at.y), ("z", at.z)] {
        data.insert(key.into(), Tag::Int(value));
    }
    Ok(data)
}

/// The data of a block entity that was never written: vanilla has one for every block of such
/// a type, with nothing in it but its type.
fn unwritten(ctx: &mut Ctx, world: WorldHandle, at: BlockPos) -> Result<Compound, Error> {
    let kind = match ctx.block(world, at)? {
        Some(state) => ctx.block_entity_type(state)?,
        None => None,
    };
    let kind = kind.ok_or_else(|| Error::new("The target block is not a block entity"))?;
    let mut data = Compound::default();
    data.insert("id".into(), Tag::String(kind));
    Ok(data)
}

/// Puts `data` on the block entity at a block, at the end of the tick.
pub(super) fn write_block(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: BlockPos,
    data: &Compound,
) -> Result<(), Error> {
    let mut data = data.clone();
    for key in ["x", "y", "z"] {
        data.remove(key);
    }
    let nbt = binary::write(&data);
    ctx.set_block_entities(world, &[BlockEntity { at, nbt }])
}
