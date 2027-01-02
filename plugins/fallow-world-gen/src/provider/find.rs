//! The searches of `/locate`: for the nearest structure and the closest biome.

use alloc::borrow::ToOwned as _;
use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::string::ToString as _;
use alloc::vec::Vec;

use orewyn::chunks::BlockPos;
use orewyn::chunks::provider::{Found, WorldCtx};

use super::VanillaGenerator;
use crate::features::library_of;
use crate::spawn::spiral;
use crate::structure::{biome_tag, registry_tag};
use crate::terrain::TerrainGenerator;

/// The search radius of `/locate structure`, in placement cells.
const CELLS: i32 = 100;
/// The search radius of `/locate biome` in blocks, and the steps between its samples.
const REACH: i32 = 6400;
const STEP: i32 = 32;
const HEIGHT_STEP: i32 = 64;

impl VanillaGenerator {
    pub(super) fn find_structure(
        &self,
        world: &WorldCtx,
        name: &str,
        from: [i32; 3],
    ) -> Result<Option<Found>, String> {
        let catalog = self.catalog()?;
        let ids: Vec<String> = if name.starts_with('#') {
            registry_tag(&catalog.root, "structure", name)
                .map_err(|_| format!("there is no structure tag `{name}`"))?
                .into_iter()
                .collect()
        } else if catalog.structure(name).is_some() {
            vec![name.to_owned()]
        } else {
            return Err(format!("there is no structure `{name}`"));
        };
        if !world.structures {
            return Ok(None);
        }
        let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        self.with_local(world.seed, world.structures, |local| {
            let structures = local.structures.as_ref().ok_or("no structures")?;
            let found = structures
                .nearest_of(local.world.borrow().terrain(), &ids, from, CELLS)
                .map_err(|e| format!("{}: {e}", self.stem.id))?;
            Ok(found.map(|(id, at)| Found {
                id: id.to_owned(),
                at: at.into(),
            }))
        })?
    }

    pub(super) fn find_biome(
        &self,
        world: &WorldCtx,
        name: &str,
        from: [i32; 3],
    ) -> Result<Option<Found>, String> {
        let wanted: BTreeSet<String> = if name.starts_with('#') {
            let library = library_of(&self.dir).map_err(|e| e.to_string())?;
            biome_tag(&library.shared.biomes, name)
                .map_err(|_| format!("there is no biome tag `{name}`"))?
                .clone()
        } else if self
            .dir
            .join("data/minecraft/worldgen/biome")
            .join(format!("{}.json", name.trim_start_matches("minecraft:")))
            .is_file()
        {
            BTreeSet::from([name.to_owned()])
        } else {
            return Err(format!("there is no biome `{name}`"));
        };
        self.with_terrain(world.seed, |terrain| closest(terrain, &wanted, from))
    }
}

/// The first sample, going outwards in a square spiral and then up and down from the height
/// of the sender, whose biome is wanted.
fn closest(
    terrain: &TerrainGenerator,
    wanted: &BTreeSet<String>,
    [x, y, z]: [i32; 3],
) -> Option<Found> {
    if !terrain.possible_biomes().iter().any(|b| wanted.contains(b)) {
        return None;
    }
    let dimension = terrain.stem().dimension;
    let low = dimension.min_y + 1;
    let heights = out_from(y, low, dimension.min_y + dimension.height, HEIGHT_STEP);
    let mut probe = terrain.biome_probe();
    for (dx, dz) in spiral(REACH / STEP) {
        let (bx, bz) = (x + dx * STEP, z + dz * STEP);
        for &by in &heights {
            let biome = probe.biome(bx >> 2, by >> 2, bz >> 2);
            if wanted.contains(&*biome) {
                return Some(Found {
                    id: biome.to_string(),
                    at: BlockPos::new(bx, by, bz),
                });
            }
        }
    }
    None
}

/// `origin`, then one step above, one below, two above and so on, inside
/// `low..=high`.
fn out_from(origin: i32, low: i32, high: i32, step: i32) -> Vec<i32> {
    let origin = origin.clamp(low, high);
    let mut out = vec![origin];
    for n in 1.. {
        let (up, down) = (origin + n * step, origin - n * step);
        if up > high && down < low {
            break;
        }
        out.extend([up, down].into_iter().filter(|v| (low..=high).contains(v)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heights_go_out_from_the_sender() {
        assert_eq!(out_from(64, -63, 320, 64), [64, 128, 0, 192, 256, 320]);
    }

    #[test]
    fn the_spiral_covers_the_square_from_the_middle() {
        let all: Vec<_> = spiral(1).collect();
        assert_eq!(all[..3], [(0, 0), (1, 0), (1, 1)]);
        assert_eq!(all.iter().collect::<BTreeSet<_>>().len(), 9);
    }
}
