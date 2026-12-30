//! What a generated chunk saves beside its blocks: block entities, entities and structure data,
//! as vanilla's NBT. The instance runs the entities and writes the rest.

use crate::math::Float as _;
use crate::math::java;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::string::ToString as _;
use alloc::vec::Vec;

use orewyn::chunks::provider::ENTITIES_KEY;
use orewyn::chunks::{
    BlockEntity, BlockPos, Chunk, Compound, Tag, hanging_middle, hanging_rotation,
};

use crate::features::{ChunkData, StructureEntity};
use orewyn::nbt;

mod structures;
pub(super) use structures::structures;

/// Writes the block entities that features filled into `chunk`.
pub(super) fn block_entities(chunk: &mut Chunk, data: &ChunkData) {
    chunk.block_entities = data
        .block_entities()
        .map(|([x, y, z], data)| {
            let pos = BlockPos { x, y, z };
            let nbt = nbt::write_unnamed(data);
            (pos, BlockEntity { pos, nbt })
        })
        .collect::<BTreeMap<_, _>>()
        .into();
}

/// Adds the entities that structures placed to `chunk`: chest minecarts, item frames, armour
/// stands, end crystals and the mobs of templates, which are persistent as in vanilla.
pub(super) fn entities(chunk: &mut Chunk, data: &ChunkData) -> Result<(), String> {
    if data.entities().is_empty() {
        return Ok(());
    }
    // `Chunk::add_entity` reads and writes all saved data each time, so add them all at once.
    let mut saved = if chunk.opaque.is_empty() {
        Compound::new()
    } else {
        nbt::read_unnamed(&chunk.opaque).map_err(|e| e.to_string())?
    };
    let mut list = match saved.remove(ENTITIES_KEY) {
        Some(Tag::List(list)) => list,
        _ => Vec::new(),
    };
    list.extend(data.entities().iter().map(|e| Tag::Compound(entity_nbt(e))));
    saved.insert(ENTITIES_KEY.into(), Tag::List(list));
    chunk.opaque = nbt::write_unnamed(&saved).into();
    Ok(())
}

fn entity_nbt(placed: &StructureEntity) -> Compound {
    match placed {
        StructureEntity::ChestCart {
            at,
            loot_table,
            seed,
        } => chest_cart(*at, loot_table, *seed),
        StructureEntity::ItemFrame {
            block,
            facing,
            item,
        } => item_frame(*block, *facing, item),
        // No hung entity has the face 6, so a stand in the block of a frame differs from it.
        StructureEntity::ArmorStand { block, nbt } => with_uuid(nbt.clone(), hung_uuid(*block, 6)),
        StructureEntity::EndCrystal { block, yaw } => end_crystal(*block, *yaw),
        StructureEntity::Mob { nbt, .. } => mob(nbt),
    }
}

fn compound<const N: usize>(entries: [(&str, Tag); N]) -> Compound {
    entries.map(|(k, v)| (k.to_string(), v)).into()
}

/// The keys that every entity here has.
fn entity(id: &str, position: [f64; 3]) -> Compound {
    compound([
        ("id", Tag::String(id.into())),
        ("Pos", Tag::List(position.map(Tag::Double).into())),
    ])
}

fn rotation([yaw, pitch]: [f32; 2]) -> Tag {
    Tag::List(Vec::from([Tag::Float(yaw), Tag::Float(pitch)]))
}

fn with_uuid(mut nbt: Compound, uuid: [u8; 16]) -> Compound {
    let parts = uuid.as_chunks::<4>().0.iter();
    let ints = parts.map(|part| i32::from_be_bytes(*part)).collect();
    nbt.insert("UUID".into(), Tag::IntArray(ints));
    nbt
}

fn mob(nbt: &Compound) -> Compound {
    // Two mobs of a template may share a block, so the exact place fixes the UUID. No hung
    // entity or stand has the face 7.
    let at = |i: usize| match nbt.get("Pos") {
        Some(Tag::List(at)) => match at.get(i) {
            Some(Tag::Double(v)) => java::d2i((v * 32.0).floor()),
            _ => 0,
        },
        _ => 0,
    };
    let mut nbt = with_uuid(nbt.clone(), hung_uuid([at(0), at(1), at(2)], 7));
    nbt.insert("PersistenceRequired".into(), Tag::Byte(1));
    nbt
}

/// Where vanilla spawns it: at the middle of the block of its rail.
fn chest_cart(at: [i32; 3], loot_table: &str, seed: i64) -> Compound {
    let mut nbt = entity("minecraft:chest_minecart", at.map(|v| f64::from(v) + 0.5));
    nbt.insert("LootTable".into(), Tag::String(loot_table.into()));
    nbt.insert("LootTableSeed".into(), Tag::Long(seed));
    nbt
}

fn item_frame(block: [i32; 3], facing: u8, item: &str) -> Compound {
    let stack = compound([("id", Tag::String(item.into())), ("count", Tag::Int(1))]);
    let mut nbt = entity(
        "minecraft:item_frame",
        <[f64; 3]>::from(hanging_middle(block.into(), facing, [1, 1])),
    );
    nbt.insert("Rotation".into(), rotation(hanging_rotation(facing).into()));
    nbt.insert("block_pos".into(), Tag::IntArray(block.to_vec()));
    nbt.insert("Facing".into(), Tag::Byte(facing.cast_signed()));
    nbt.insert("Item".into(), Tag::Compound(stack));
    with_uuid(nbt, hung_uuid(block, facing))
}

fn end_crystal(block: [i32; 3], yaw: f32) -> Compound {
    let [x, y, z] = block.map(f64::from);
    let mut nbt = entity("minecraft:end_crystal", [x + 0.5, y, z + 0.5]);
    nbt.insert("Rotation".into(), rotation([yaw, 0.0]));
    nbt.insert("ShowBottom".into(), Tag::Byte(1));
    // No hung entity, stand or mob has the face 8.
    with_uuid(nbt, hung_uuid(block, 8))
}

/// A UUID of version 4 form that the place of a hung entity fixes, so that a chunk that is
/// generated again holds the same entity and nothing draws from the structure's random.
fn hung_uuid([x, y, z]: [i32; 3], facing: u8) -> [u8; 16] {
    let mut out = [0; 16];
    let parts = [x, y, z, i32::from(facing)];
    for (to, part) in out.as_chunks_mut::<4>().0.iter_mut().zip(parts) {
        *to = part.to_be_bytes();
    }
    out[6] = 0x40;
    out[8] = 0x80;
    out
}
