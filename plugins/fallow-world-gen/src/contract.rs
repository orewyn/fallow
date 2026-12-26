//! The generator behind `orewyn:world-gen`: bytes in, bytes out. A plugin hands the functions
//! of its contracts on to a [`Generators`], which picks the dimension of each world.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString as _};
use alloc::sync::Arc;
use alloc::vec::Vec;

use orewyn::chunks::codec::{decode_chunk, decode_neighbours, decode_world, encode_chunk};
use orewyn::chunks::provider::{NeighbourRef, WorldCtx, WorldGenerator as _};
use orewyn::chunks::{BiomeRegistry, BlockRegistry, Chunk, Status, StatusPlan};

use crate::cache::Cache;
use crate::fs::{PathBuf, read_to_string};
use crate::provider::VanillaGenerator;
use crate::stem::Stem;

mod searches;

/// The dimension types that the generators fill, one on each line.
pub const DIMENSION_TYPES: &str = "minecraft:overworld\nminecraft:the_nether\nminecraft:the_end";

/// The vanilla generators of one instance, each made when its first chunk is asked for.
///
/// The contract has one provider in an instance, so one plugin fills all three dimensions. The
/// dimension type of a world says which one it is.
#[derive(Default)]
pub struct Generators {
    /// The data folder: empty in a plugin, where paths are relative to it.
    root: PathBuf,
    /// The block states and biomes, by the IDs of the instance.
    registries: Option<(Arc<BlockRegistry>, BiomeRegistry)>,
    /// The generator of each stem, by its ID.
    made: BTreeMap<&'static str, VanillaGenerator>,
    /// The cache that the copies of the plugin share.
    cache: Option<Arc<dyn Cache>>,
}

impl Generators {
    /// Generators that share what they make with the other copies through `cache`.
    #[must_use]
    pub fn sharing(cache: Arc<dyn Cache>) -> Self {
        Self {
            cache: Some(cache),
            ..Self::default()
        }
    }

    /// The plan of the steps, as `StatusPlan::encode` writes it. It is the one of every
    /// stem, and reads no data: the kernel asks for it under the deadline of a tick.
    #[must_use]
    pub fn statuses() -> Vec<u8> {
        StatusPlan::single(Status::Features).encode()
    }

    /// Takes `chunk`, at the status before, to `status`, as
    /// [`WorldGenerator::generate`](orewyn::chunks::provider::WorldGenerator::generate) does.
    ///
    /// # Errors
    /// When the bytes cannot be decoded, the world has no vanilla dimension type, or the step
    /// fails.
    pub fn generate(
        &mut self,
        about: &[u8],
        chunk: &[u8],
        status: u8,
        neighbours: &[u8],
    ) -> Result<Vec<u8>, String> {
        let status = Status::from_u8(status).ok_or("unknown status")?;
        let chunk = decode_chunk(chunk).map_err(|e| e.to_string())?;
        let near = decode_neighbours(neighbours).map_err(|e| e.to_string())?;
        let near: Vec<(i8, i8, Chunk)> = near
            .iter()
            .map(|n| {
                Ok((
                    n.dx,
                    n.dz,
                    decode_chunk(&n.chunk).map_err(|e| e.to_string())?,
                ))
            })
            .collect::<Result<_, String>>()?;
        let near: Vec<NeighbourRef<'_>> = near
            .iter()
            .map(|(dx, dz, chunk)| NeighbourRef {
                dx: *dx,
                dz: *dz,
                chunk,
            })
            .collect();
        let (world, made) = self.asked(about)?;
        let made = made.generate(&world, chunk, status, &near)?;
        Ok(encode_chunk(&made))
    }

    /// The world that `about` names, and the generator of its dimension, made on first use.
    fn asked(&mut self, about: &[u8]) -> Result<(WorldCtx, &VanillaGenerator), String> {
        let world = decode_world(about).map_err(|e| e.to_string())?;
        let stem = Stem::ALL
            .into_iter()
            .find(|stem| stem.dimension_type == world.dimension)
            .ok_or_else(|| format!("no vanilla dimension is a `{}`", world.dimension))?;
        let (blocks, biomes) = match &self.registries {
            Some(known) => known,
            None => self.registries.insert(registries(&self.root)?),
        };
        let root = &self.root;
        let cache = &self.cache;
        let made = self.made.entry(stem.id).or_insert_with(|| {
            let made =
                VanillaGenerator::for_stem(stem, root.clone(), Arc::clone(blocks), biomes.clone());
            match cache {
                Some(cache) => made.sharing(Arc::clone(cache)),
                None => made,
            }
        });
        Ok((world, made))
    }
}

/// The registries that the instance built from the same files, so the IDs are the same.
fn registries(root: &PathBuf) -> Result<(Arc<BlockRegistry>, BiomeRegistry), String> {
    let report = read_to_string(root.join("reports/blocks.json"))?;
    let blocks = BlockRegistry::from_report(&report).map_err(|e| e.to_string())?;
    let network = read_to_string(root.join("network.json"))?;
    let network: serde_json::Value = serde_json::from_str(&network).map_err(|e| e.to_string())?;
    let biomes = network["registries"]["minecraft:worldgen/biome"]
        .as_array()
        .ok_or("network.json has no biome registry")?
        .iter()
        .filter_map(|name| name.as_str().map(String::from))
        .collect();
    Ok((Arc::new(blocks), BiomeRegistry::new(biomes)))
}

#[cfg(test)]
mod tests {
    use orewyn::chunks::codec::encode_world;
    use orewyn::chunks::{ChunkPos, Dimension, DimensionType, Formats, Preset, Strategy};

    use super::*;

    /// The Nether and the End through the bytes of the contract: the dimension type of the
    /// world picks the generator.
    #[test]
    fn a_chunk_of_the_nether_and_of_the_end_has_its_rock() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/vanilla/26.4.1");
        if read_to_string(root.join("network.json")).is_err() {
            eprintln!("skipped: no data/vanilla (run `cargo xtask extract-data`)");
            return;
        }
        let mut generators = Generators {
            root,
            ..Generators::default()
        };
        let (blocks, biomes) = registries(&generators.root).unwrap();
        let formats = Formats {
            blocks: Strategy::Blocks {
                global_bits: blocks.global_bits(),
            },
            biomes: Strategy::Biomes {
                global_bits: biomes.global_bits(),
            },
        };
        for (dimension, dimension_type, rock) in [
            (
                Dimension::NETHER,
                DimensionType::THE_NETHER,
                "minecraft:netherrack",
            ),
            (
                Dimension::END,
                DimensionType::THE_END,
                "minecraft:end_stone",
            ),
        ] {
            let about = encode_world(&WorldCtx {
                world: String::from("test:world"),
                seed: 1,
                structures: true,
                dimension: String::from(dimension_type),
                preset: Preset::Normal,
            });
            let empty = Chunk::empty(ChunkPos { x: 0, z: 0 }, dimension, formats, 0, 0);
            let bytes = generators
                .generate(
                    &about,
                    &encode_chunk(&empty),
                    Status::Features as u8,
                    &[0; 4],
                )
                .unwrap();
            let chunk = decode_chunk(&bytes).unwrap();
            let rock = blocks.state_id(rock, &[]).unwrap();
            let heights = dimension.min_y..dimension.min_y + dimension.height;
            let found = heights
                .into_iter()
                .any(|y| (0..16).any(|x| chunk.block(x, y, 0) == Some(rock)));
            assert!(found, "no {rock} in {dimension:?}");
        }
    }
}
