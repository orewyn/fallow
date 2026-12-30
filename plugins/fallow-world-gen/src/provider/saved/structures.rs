//! The `structures` of a chunk, as vanilla writes it.

use alloc::string::String;
use alloc::string::ToString as _;

use orewyn::chunks::structures::{
    ChunkStructures, CodedPiece, JigsawPiece, PieceJunction, SavedPiece, StructureStart,
};
use orewyn::chunks::{Chunk, Compound, Tag};
use serde_json::Value;

use super::compound;

/// Sets the `structures` of `chunk`; nothing when there is nothing to say.
pub(in crate::provider) fn structures(
    chunk: &mut Chunk,
    data: &ChunkStructures,
) -> Result<(), String> {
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
            let packed = chunks.iter().map(|at| packed(at.x, at.z)).collect();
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

/// A chunk position packed into one integer.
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
        ("ChunkX", Tag::Int(start.chunk.x)),
        ("ChunkZ", Tag::Int(start.chunk.z)),
        ("references", Tag::Int(0)),
        ("Children", Tag::List(pieces)),
    ])
}

fn jigsaw_nbt(piece: &JigsawPiece) -> Compound {
    let element = serde_json::from_str(&piece.element).unwrap_or(Value::Null);
    let junctions = piece.junctions.iter().map(junction_nbt).collect();
    let [x, y, z] = <[i32; 3]>::from(piece.position);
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
        ("pool_element", json_nbt(element)),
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
    let [x, ground_y, z] = <[i32; 3]>::from(junction.source);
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
fn json_nbt(value: Value) -> Tag {
    match value {
        Value::Object(map) => {
            Tag::Compound(map.into_iter().map(|(k, v)| (k, json_nbt(v))).collect())
        }
        Value::Array(items) => Tag::List(items.into_iter().map(json_nbt).collect()),
        Value::String(s) => Tag::String(s),
        Value::Bool(b) => Tag::Byte(i8::from(b)),
        Value::Number(n) => n
            .as_i64()
            .and_then(|v| i32::try_from(v).ok())
            .map_or_else(|| Tag::Double(n.as_f64().unwrap_or_default()), Tag::Int),
        Value::Null => Tag::Compound(Compound::new()),
    }
}
