//! The generator behind `orewyn:world-gen/api`: bytes in, bytes out. A plugin hands the four
//! functions of the contract on to a [`Generators`], which picks the dimension of each chunk.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString as _};
use alloc::sync::Arc;
use alloc::vec::Vec;

use orewyn::chunks::codec::{decode_chunk, decode_neighbours, encode_chunk};
use orewyn::chunks::provider::{NeighbourRef, WorldCtx, WorldGenerator as _};
use orewyn::chunks::{BiomeRegistry, BlockRegistry, Chunk, Preset, Status, StatusPlan};

use crate::fs::{PathBuf, read_to_string};
use crate::provider::VanillaGenerator;
use crate::stem::Stem;

/// The dimension types that the generators fill, one on each line.
pub const DIMENSION_TYPES: &str = "minecraft:overworld\nminecraft:the_nether\nminecraft:the_end";

/// The vanilla generators of one instance, each made when its first chunk is asked for.
///
/// The contract has one provider in an instance, so one plugin fills all three dimensions. The
/// extent of a chunk says which one it is of.
#[derive(Default)]
pub struct Generators {
    /// The data folder: empty in a plugin, where paths are relative to it.
    root: PathBuf,
    /// The block states and biomes, by the IDs of the instance.
    registries: Option<(Arc<BlockRegistry>, BiomeRegistry)>,
    /// The generator of each stem, by its ID.
    made: BTreeMap<&'static str, VanillaGenerator>,
}

impl Generators {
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
    /// When the bytes cannot be decoded, no vanilla dimension has the extent of the chunk, or
    /// the step fails.
    pub fn generate(
        &mut self,
        seed: i64,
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
        let stem = Stem::ALL
            .into_iter()
            .find(|stem| stem.dimension == chunk.dimension)
            .ok_or("no vanilla dimension has the height of this world")?;
        let made = self
            .of(stem)?
            .generate(&world(seed), chunk, status, &near)?;
        Ok(encode_chunk(&made))
    }

    /// The generator of `stem`, made on first use.
    fn of(&mut self, stem: Stem) -> Result<&VanillaGenerator, String> {
        let (blocks, biomes) = match &self.registries {
            Some(known) => known,
            None => self.registries.insert(registries(&self.root)?),
        };
        let root = &self.root;
        Ok(self.made.entry(stem.id).or_insert_with(|| {
            VanillaGenerator::for_stem(stem, root.clone(), Arc::clone(blocks), biomes.clone())
        }))
    }
}

/// What the contract says of a world. It does not say whether the world has structures or
/// which preset it has, so it has them and is the normal one, as vanilla's default.
fn world(seed: i64) -> WorldCtx {
    WorldCtx {
        world: String::from("fallow:world"),
        seed,
        structures: true,
        preset: Preset::Normal,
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
    use orewyn::chunks::{ChunkPos, Dimension, Formats, Strategy};

    use super::*;

    /// The Nether and the End through the bytes of the contract: the height of the chunk
    /// picks the generator.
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
        for (dimension, rock) in [
            (Dimension::NETHER, "minecraft:netherrack"),
            (Dimension::END, "minecraft:end_stone"),
        ] {
            let empty = Chunk::empty(ChunkPos { x: 0, z: 0 }, dimension, formats, 0, 0);
            let bytes = generators
                .generate(1, &encode_chunk(&empty), Status::Features as u8, &[0; 4])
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
