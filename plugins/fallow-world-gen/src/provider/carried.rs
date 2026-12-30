//! What an unfinished chunk carries in its opaque part, as NBT that storage keeps.

use alloc::string::{String, ToString as _};
use alloc::vec::Vec;

use orewyn::chunks::{Chunk, Compound, Tag};

use crate::features::ChunkData;
use orewyn::nbt;

/// The key of [`ChunkData::carried`]; the finishing step removes it.
const KEY: &str = "fallow:worldgen";

fn opaque(chunk: &Chunk) -> Result<Compound, String> {
    if chunk.opaque.is_empty() {
        return Ok(Compound::new());
    }
    nbt::read_unnamed(&chunk.opaque).map_err(|e| e.to_string())
}

/// What `chunk` carries; `None` for a chunk that another generator or version made.
pub(super) fn carried(chunk: &Chunk) -> Result<Option<Vec<u8>>, String> {
    Ok(match opaque(chunk)?.remove(KEY) {
        Some(Tag::ByteArray(bytes)) => Some(bytes.into_iter().map(i8::cast_unsigned).collect()),
        _ => None,
    })
}

/// Stores what the next steps need of `data` in `chunk`.
pub(super) fn keep(chunk: &mut Chunk, data: &ChunkData) -> Result<(), String> {
    let mut saved = opaque(chunk)?;
    let bytes = data.carried().into_iter().map(u8::cast_signed).collect();
    saved.insert(KEY.into(), Tag::ByteArray(bytes));
    chunk.opaque = nbt::write_unnamed(&saved).into();
    Ok(())
}
