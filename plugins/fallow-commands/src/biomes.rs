//! `/fillbiome`, with vanilla's messages and limit.

use alloc::format;

use fallow_tags::Tags;
use orewyn::prelude::*;
use orewyn::vanilla_data;

use crate::blocks::{Area, check_size, namespaced};

/// Where vanilla's biome tags are.
const TAGS: &str = "data/minecraft/tags/worldgen/biome";

/// What `/fillbiome` writes.
#[derive(Debug, Clone, Copy)]
pub struct BiomeFill<'a> {
    /// The box.
    pub area: Area,
    /// The biome.
    pub biome: &'a str,
    /// The only biome, or `#` tag of biomes, to write over.
    pub only: Option<&'a str>,
}

/// vanilla's error for a biome or a tag of biomes that is not there.
fn unknown(what: &str, name: &str) -> Error {
    Error::from(format!(
        "Can't find {what} '{name}' of type 'minecraft:worldgen/biome'"
    ))
}

fn biome_of(ctx: &mut Ctx, name: &str) -> Result<BiomeId, Error> {
    let name = namespaced(name);
    ctx.biome_id(&name).map_err(|_| unknown("element", &name))
}

/// The biomes of the tag `tag`, which has no `#`.
// ponytail: the tags of vanilla's data only, not those of a data pack. Upgrade path: a
// call that lists the biomes of a tag, as `Ctx::block_tag` does for blocks.
fn tagged(ctx: &mut Ctx, tag: &str) -> Result<Vec<BiomeId>, Error> {
    let tag = namespaced(tag);
    let root = format!("#{tag}");
    let mut tags = Tags::default();
    let mut next = Some(root.clone());
    while let Some(name) = next {
        let path = name.trim_start_matches("#minecraft:");
        let file =
            vanilla_data::read(&format!("{TAGS}/{path}.json")).map_err(|_| unknown("tag", &tag))?;
        tags.add(&name, &file)
            .map_err(|e| Error::from(format!("{name}: {e}")))?;
        next = tags.missing(core::iter::empty()).map(String::from);
    }
    let names = tags.members(&root);
    names.into_iter().map(|name| biome_of(ctx, name)).collect()
}

/// `/fillbiome` in the world `world`, and how many biomes it changed.
///
/// # Errors
///
/// When there is no such biome or tag, the box is too large or not loaded, or nothing
/// changes, with vanilla's message. Also when more than 32768 biomes would change, which
/// is the most that the instance writes in one tick.
pub fn fill_biome(ctx: &mut Ctx, world: &str, what: BiomeFill<'_>) -> Result<(usize, Text), Error> {
    let biome = biome_of(ctx, what.biome)?;
    let only = match what.only {
        None => None,
        Some(filter) => Some(match filter.strip_prefix('#') {
            Some(tag) => tagged(ctx, tag)?,
            None => Vec::from([biome_of(ctx, filter)?]),
        }),
    };
    let world = ctx.world(world)?;
    check_size(ctx, world, what.area, "volume")?;
    let positions = what.area.positions();
    let old = ctx.biomes(world, &positions)?;
    let mut changes = Vec::new();
    for (at, old) in positions.into_iter().zip(old) {
        let Some(old) = old else {
            return Err(Error::from(String::from("That position is not loaded")));
        };
        if old != biome && only.as_ref().is_none_or(|only| only.contains(&old)) {
            changes.push((at, biome));
        }
    }
    if changes.is_empty() {
        return Err(Error::from(String::from("No biome entries were changed")));
    }
    ctx.set_biomes(world, &changes)?;
    let count = changes.len();
    let [[x1, y1, z1], [x2, y2, z2]] = what.area.corners();
    let said =
        text!("{count} biome entry/entries set between {x1}, {y1}, {z1} and {x2}, {y2}, {z2}");
    Ok((count, said))
}
