//! The features of a chunk, step by step, from the
//! per-chunk decoration seed.

use crate::math::java;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::string::ToString as _;
use alloc::sync::Arc;
use alloc::vec::Vec;

use orewyn::chunks::preset::Flat;

use super::feature::Ctx;
use super::library::Library;
use super::placed::place_placed;
use super::region::Region;
use crate::data::DataError;
use crate::random::WorldgenRandom;
use crate::structure::{Placed, place_in_chunk};

/// The number of decoration steps: structures may sit in a step that has
/// no feature.
const STRUCTURE_STEPS: usize = 11;

/// The placed features of each biome, by step.
type BiomeSteps = BTreeMap<String, Vec<Vec<String>>>;

/// The decoration of one dimension for one seed.
pub struct Decorator {
    lib: Arc<Library>,
    seed: i64,
    /// The features of each generation step, in the order the sorter gives.
    steps: Vec<Vec<String>>,
    /// The features of each biome, by step, as their places in `steps`: found once, so that
    /// a chunk looks up no name.
    biome_steps: BTreeMap<String, Vec<Vec<usize>>>,
}

type Node = (usize, usize);

/// True when a cycle is found.
fn dfs(
    edges: &BTreeMap<Node, BTreeSet<Node>>,
    discovered: &mut BTreeSet<Node>,
    visiting: &mut BTreeSet<Node>,
    out: &mut Vec<Node>,
    current: Node,
) -> bool {
    if discovered.contains(&current) {
        return false;
    }
    if visiting.contains(&current) {
        return true;
    }
    visiting.insert(current);
    if let Some(next) = edges.get(&current) {
        for n in next {
            if dfs(edges, discovered, visiting, out, *n) {
                return true;
            }
        }
    }
    visiting.remove(&current);
    discovered.insert(current);
    out.push(current);
    false
}

impl Decorator {
    /// Builds the sorted feature steps over `biomes`, the possible biomes of the dimension's
    /// biome source in its order.
    ///
    /// # Errors
    /// When the data is missing, malformed or the feature order has a cycle.
    pub fn new(biomes: &[String], lib: Arc<Library>, seed: i64) -> Result<Self, DataError> {
        Self::for_world(biomes, lib, seed, None)
    }

    /// [`Self::new`], with what the settings of a flat world change.
    ///
    /// # Errors
    /// As [`Self::new`].
    pub fn for_world(
        biomes: &[String],
        lib: Arc<Library>,
        seed: i64,
        flat: Option<&Flat>,
    ) -> Result<Self, DataError> {
        let mut biome_steps = BTreeMap::new();
        for b in biomes {
            let mut lists = lib.biome_features(b)?;
            if let Some(flat) = flat {
                lists = super::flat::adjust(flat, &lists);
            }
            biome_steps.insert(b.clone(), lists);
        }
        let steps = sort(biomes, &biome_steps)?;
        let biome_steps = places(&steps, biome_steps);
        Ok(Self {
            lib,
            seed,
            steps,
            biome_steps,
        })
    }

    /// The library.
    #[must_use]
    pub fn library(&self) -> &Library {
        &self.lib
    }

    /// Decorates chunk `(cx, cz)`: `biomes` are the distinct biomes of the 3 by 3 chunks around it.
    ///
    /// # Errors
    /// When a placed feature's data is missing or malformed.
    pub fn decorate(
        &self,
        region: &mut Region,
        (cx, cz): (i32, i32),
        biomes: &[Arc<str>],
        structures: &[Placed],
    ) -> Result<(), DataError> {
        region.begin((cx, cz));
        let origin = [cx * 16, region.min_y(), cz * 16];
        let mut random = WorldgenRandom::new(0);
        let decoration_seed = random.set_decoration_seed(self.seed, origin[0], origin[2]);
        for step_index in 0..STRUCTURE_STEPS.max(self.steps.len()) {
            for placed in structures.iter().filter(|p| p.step == step_index) {
                random.set_feature_seed(
                    decoration_seed,
                    java::count(placed.index),
                    java::count(step_index),
                );
                for start in &placed.starts {
                    let mut ctx = Ctx {
                        region,
                        random: &mut random,
                        lib: &self.lib,
                    };
                    place_in_chunk(start, &mut ctx, (cx, cz))?;
                }
            }
            let Some(step) = self.steps.get(step_index) else {
                continue;
            };
            let mut wanted: BTreeSet<usize> = BTreeSet::new();
            for biome in biomes {
                let Some(lists) = self.biome_steps.get(&**biome) else {
                    continue;
                };
                wanted.extend(lists.get(step_index).into_iter().flatten());
            }
            for index in wanted {
                let name = &step[index];
                random.set_feature_seed(
                    decoration_seed,
                    java::count(index),
                    java::count(step_index),
                );
                // Data that is not supported yet (a predicate or provider of a later track) costs
                // that feature, not the chunk; the parity check lists it.
                let placed = match self.lib.placed(name) {
                    Ok(placed) => placed,
                    Err(e) => {
                        self.lib.note_unsupported(&e.to_string());
                        continue;
                    }
                };
                let mut ctx = Ctx {
                    region,
                    random: &mut random,
                    lib: &self.lib,
                };
                place_placed(&mut ctx, &placed, origin, Some(name));
            }
        }
        Ok(())
    }
}

/// The features of each step, in an order that respects every biome's list.
fn sort(biomes: &[String], steps: &BiomeSteps) -> Result<Vec<Vec<String>>, DataError> {
    let mut index_of: BTreeMap<String, usize> = BTreeMap::new();
    let mut names: Vec<String> = Vec::new();
    let mut edges: BTreeMap<Node, BTreeSet<Node>> = BTreeMap::new();
    let mut max_step = 0;
    for biome in biomes {
        let lists = &steps[biome];
        max_step = max_step.max(lists.len());
        let mut list: Vec<Node> = Vec::new();
        for (step, features) in lists.iter().enumerate() {
            for f in features {
                let next = names.len();
                let id = *index_of.entry(f.clone()).or_insert_with(|| {
                    names.push(f.clone());
                    next
                });
                list.push((step, id));
            }
        }
        for (i, node) in list.iter().enumerate() {
            let entry = edges.entry(*node).or_default();
            if i + 1 < list.len() {
                entry.insert(list[i + 1]);
            }
        }
    }
    let mut discovered = BTreeSet::new();
    let mut visiting = BTreeSet::new();
    let mut sorted = Vec::new();
    for node in edges.keys() {
        if dfs(&edges, &mut discovered, &mut visiting, &mut sorted, *node) {
            return Err(DataError::invalid("feature order cycle found"));
        }
    }
    sorted.reverse();
    Ok((0..max_step)
        .map(|step| {
            sorted
                .iter()
                .filter(|n| n.0 == step)
                .map(|n| names[n.1].clone())
                .collect()
        })
        .collect())
}

/// Each biome's features as their places in the sorted `steps`.
fn places(steps: &[Vec<String>], biomes: BiomeSteps) -> BTreeMap<String, Vec<Vec<usize>>> {
    let index: Vec<BTreeMap<&str, usize>> = (steps.iter())
        .map(|step| step.iter().map(String::as_str).zip(0..).collect())
        .collect();
    (biomes.into_iter())
        .map(|(biome, lists)| {
            let lists = (lists.iter().zip(&index))
                .map(|(names, index)| {
                    let names = names.iter();
                    names
                        .filter_map(|n| index.get(n.as_str()).copied())
                        .collect()
                })
                .collect();
            (biome, lists)
        })
        .collect()
}
