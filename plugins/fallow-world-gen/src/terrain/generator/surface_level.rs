//! The preliminary surface level of a chunk, which its aquifer and its surface rules read.

use alloc::vec::Vec;

use super::super::aquifer::SurfaceLevels;
use super::super::{Bound, NoiseSettings};
use super::TerrainGenerator;
use crate::data::DataError;
use crate::density::compile_all;
use crate::state::RandomState;
use crate::volume::Volume;

/// The map of the samples that chunks share, if the router's `chunk_surface_level` is an
/// `upscale` of the aquifer's `surface_level`, as in the overworld. A world that blends
/// with old chunks has none: there the function reads the blender of the chunk being made.
pub(super) fn shared(
    state: &RandomState,
    settings: &NoiseSettings,
    blends: bool,
) -> Result<Option<SurfaceLevels>, DataError> {
    let aquifer = settings.aquifers.as_ref();
    let Some(level) = aquifer.and_then(|a| a.get("surface_level")) else {
        return Ok(None);
    };
    let chunk_level = &settings.router["chunk_surface_level"];
    let [chunk_level, level] = compile_all(state, [chunk_level, level])?;
    let shared = !blends && chunk_level.is_upscale_of(&level);
    Ok(shared.then(SurfaceLevels::default))
}

impl TerrainGenerator {
    /// `chunk_surface_level` over `volume`, interpolated from the kept samples where there
    /// are some.
    pub(super) fn chunk_surface_levels(&self, volume: &Volume) -> Vec<f32> {
        let kept = self.surface_levels.as_ref();
        let level = self.aquifer_config.as_ref().map(|c| &c.surface_level);
        kept.zip(level)
            .and_then(|(kept, level)| {
                self.chunk_surface_level
                    .sample_upscale(volume, &mut |cells| kept.sample(level, cells))
            })
            .unwrap_or_else(|| Bound::sample_volume(&self.chunk_surface_level, volume))
    }
}
