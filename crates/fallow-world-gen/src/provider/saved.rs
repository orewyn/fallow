//! What a generated chunk saves beside its blocks: block entities, entities and structure data,
//! as vanilla's NBT. The instance runs the entities and writes the rest.

use crate::math::Float as _;
use crate::math::java;
use alloc::string::String;
use alloc::string::ToString as _;
use alloc::vec::Vec;

use orewyn::chunks::structures::{
    ChunkStructures, CodedPiece, JigsawPiece, PieceJunction, SavedPiece, StructureStart,
};
use orewyn::chunks::tag::binary;
use orewyn::chunks::{
    BlockEntity, BlockPos, Chunk, Compound, Tag, hanging_middle, hanging_rotation,
};
use serde_json::Value;

use crate::features::{ChunkData, StructureEntity};

/// Writes the block entities that features filled into `chunk`.
pub(super) fn block_entities(chunk: &mut Chunk, data: &ChunkData) {
    chunk.block_entities = data
        .block_entities()
        .map(|([x, y, z], data)| {
            let pos = BlockPos { x, y, z };
            let nbt = binary::write(data);
            (pos, BlockEntity { pos, nbt })
        })
        .collect();
}

/// Adds the entities that structures placed to `chunk`: chest minecarts, item frames, armour
/// stands, end crystals and the mobs of templates, which are persistent as in vanilla.
pub(super) fn entities(chunk: &mut Chunk, data: &ChunkData) -> Result<(), String> {
    for entity in data.entities() {
        let nbt = match *entity {
            StructureEntity::ChestCart {
                at,
                loot_table,
                seed,
            } => chest_cart(at, loot_table, seed),
            StructureEntity::ItemFrame {
                block,
                facing,
                item,
            } => item_frame(block, facing, item),
            // No hung entity has the face 6, so a stand in the block of a frame differs from it.
            StructureEntity::ArmorStand { block, ref nbt } => with_uuid(nbt, hung_uuid(block, 6)),
            StructureEntity::EndCrystal { block, yaw } => end_crystal(block, yaw),
            StructureEntity::Mob { ref nbt, .. } => mob(nbt),
        };
        chunk.add_entity(nbt).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Sets the `structures` of `chunk`; nothing when there is nothing to say.
pub(super) fn structures(chunk: &mut Chunk, data: &ChunkStructures) -> Result<(), String> {
    if data.starts.is_empty() && data.references.is_empty() {
        return Ok(());
    }
    let starts = data
        .starts
        .iter()
        .map(|start| (start.id.clone(), Tag::Compound(start_nbt(start))))
        .collect();
    let references = data
        .references
        .iter()
        .map(|(id, chunks)| {
            let packed = chunks.iter().map(|&(x, z)| packed(x, z)).collect();
            (id.clone(), Tag::LongArray(packed))
        })
        .collect();
    let structures = compound([
        ("starts", Tag::Compound(starts)),
        ("References", Tag::Compound(references)),
    ]);
    chunk
        .set_saved("structures", Tag::Compound(structures))
        .map_err(|e| e.to_string())
}

fn compound<const N: usize>(entries: [(&str, Tag); N]) -> Compound {
    entries.map(|(k, v)| (k.to_string(), v)).into()
}

/// `ChunkPos.pack`.
fn packed(x: i32, z: i32) -> i64 {
    i64::from(x.cast_unsigned()) | (i64::from(z) << 32)
}

fn start_nbt(start: &StructureStart) -> Compound {
    let pieces = start
        .pieces
        .iter()
        .map(|piece| {
            Tag::Compound(match piece {
                SavedPiece::Jigsaw(jigsaw) => jigsaw_nbt(jigsaw),
                SavedPiece::Coded(coded) => coded_nbt(coded),
            })
        })
        .collect();
    compound([
        ("ChunkX", Tag::Int(start.chunk.0)),
        ("ChunkZ", Tag::Int(start.chunk.1)),
        ("references", Tag::Int(0)),
        ("Children", Tag::List(pieces)),
    ])
}

fn jigsaw_nbt(piece: &JigsawPiece) -> Compound {
    let element = serde_json::from_str(&piece.element).unwrap_or(Value::Null);
    let junctions = piece.junctions.iter().map(junction_nbt).collect();
    let [x, y, z] = piece.position;
    compound([
        ("id", Tag::String("minecraft:jigsaw".into())),
        ("BB", Tag::IntArray(piece.bounding_box.to_vec())),
        ("O", Tag::Int(-1)),
        ("GD", Tag::Int(0)),
        ("PosX", Tag::Int(x)),
        ("PosY", Tag::Int(y)),
        ("PosZ", Tag::Int(z)),
        ("rotation", Tag::String(piece.rotation.into())),
        ("ground_level_delta", Tag::Int(piece.ground_level_delta)),
        ("pool_element", json_nbt(&element)),
        ("junctions", Tag::List(junctions)),
    ])
}

fn coded_nbt(piece: &CodedPiece) -> Compound {
    let mut out = piece.data.clone();
    out.extend(compound([
        ("id", Tag::String(piece.id.into())),
        ("BB", Tag::IntArray(piece.bounding_box.to_vec())),
        ("O", Tag::Int(piece.orientation)),
        ("GD", Tag::Int(piece.depth)),
    ]));
    out
}

fn junction_nbt(junction: &PieceJunction) -> Tag {
    let [x, ground_y, z] = junction.source;
    let projection = if junction.rigid {
        "rigid"
    } else {
        "terrain_matching"
    };
    Tag::Compound(compound([
        ("source_x", Tag::Int(x)),
        ("source_ground_y", Tag::Int(ground_y)),
        ("source_z", Tag::Int(z)),
        ("delta_y", Tag::Int(junction.delta_y)),
        ("dest_proj", Tag::String(projection.into())),
    ]))
}

/// A pool element's JSON as NBT: it holds objects, lists, strings and whole numbers.
fn json_nbt(value: &Value) -> Tag {
    match value {
        Value::Object(map) => {
            Tag::Compound(map.iter().map(|(k, v)| (k.clone(), json_nbt(v))).collect())
        }
        Value::Array(items) => Tag::List(items.iter().map(json_nbt).collect()),
        Value::String(s) => Tag::String(s.clone()),
        Value::Bool(b) => Tag::Byte(i8::from(*b)),
        Value::Number(n) => n
            .as_i64()
            .and_then(|v| i32::try_from(v).ok())
            .map_or_else(|| Tag::Double(n.as_f64().unwrap_or_default()), Tag::Int),
        Value::Null => Tag::Compound(Compound::new()),
    }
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

fn with_uuid(nbt: &Compound, uuid: [u8; 16]) -> Compound {
    let parts = uuid.as_chunks::<4>().0.iter();
    let ints = parts.map(|part| i32::from_be_bytes(*part)).collect();
    let mut nbt = nbt.clone();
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
    let mut nbt = with_uuid(nbt, hung_uuid([at(0), at(1), at(2)], 7));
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
        hanging_middle(block, facing, [1, 1]),
    );
    nbt.insert("Rotation".into(), rotation(hanging_rotation(facing)));
    nbt.insert("block_pos".into(), Tag::IntArray(block.to_vec()));
    nbt.insert("Facing".into(), Tag::Byte(facing.cast_signed()));
    nbt.insert("Item".into(), Tag::Compound(stack));
    with_uuid(&nbt, hung_uuid(block, facing))
}

fn end_crystal(block: [i32; 3], yaw: f32) -> Compound {
    let [x, y, z] = block.map(f64::from);
    let mut nbt = entity("minecraft:end_crystal", [x + 0.5, y, z + 0.5]);
    nbt.insert("Rotation".into(), rotation([yaw, 0.0]));
    nbt.insert("ShowBottom".into(), Tag::Byte(1));
    // No hung entity, stand or mob has the face 8.
    with_uuid(&nbt, hung_uuid(block, 8))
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
