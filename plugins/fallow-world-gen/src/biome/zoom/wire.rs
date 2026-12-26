//! [`ChunkBiomes`] as bytes.

use alloc::sync::Arc;
use alloc::vec::Vec;

use super::ChunkBiomes;
use crate::wire::{Reader, Writer};

impl ChunkBiomes {
    /// Writes what the table is made from: the biomes are named once each.
    pub(crate) fn write(&self, to: &mut Writer) {
        let names = self.distinct();
        to.list(names.iter(), |to, name| to.str(name));
        to.pos(self.min_quart);
        to.len(self.y_size);
        to.i64(self.zoom_seed);
        to.i32(self.min_y);
        to.i32(self.max_y);
        to.list(self.noise.iter(), |to, biome| {
            let at = names.iter().position(|name| name == biome);
            to.len(at.unwrap_or_default());
        });
    }

    /// Reads what [`Self::write`] wrote.
    pub(crate) fn read(from: &mut Reader<'_>) -> Option<Self> {
        let names: Vec<Arc<str>> = from.list(|from| from.str().map(Arc::from))?;
        let min_quart = from.pos()?;
        let y_size = from.len()?;
        let zoom_seed = from.i64()?;
        let heights = (from.i32()?, from.i32()?);
        let noise: Vec<Arc<str>> = from.list(|from| names.get(from.len()?).map(Arc::clone))?;
        (noise.len() == 36 * y_size).then(|| Self::of(min_quart, y_size, noise, zoom_seed, heights))
    }
}
