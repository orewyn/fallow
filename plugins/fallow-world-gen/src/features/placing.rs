//! What `/place feature` and `/place template` put into a copy of the running world's
//! chunks, which hold plains as their biome.

use alloc::vec;
use alloc::vec::Vec;

use orewyn::chunks::behaviour::BlockView;
use orewyn::chunks::{ChunkPos, Dimension};
use serde_json::Value;

use super::feature::Ctx;
use super::library::Library;
use super::plot::Plot;
use super::template::{Placement, Processor, Template, place};
use crate::data::DataError;
use crate::place::{Outcome, TemplateOrder};
use crate::random::WorldgenRandom;

/// Whether the chunk at `at` is loaded.
fn loaded(view: &dyn BlockView, extent: Dimension, at: ChunkPos) -> bool {
    view.state([at.x * 16, extent.min_y, at.z * 16]).is_some()
}

/// The chunks from the one of `low` to the one of `high`, both included.
fn chunks(low: [i32; 2], high: [i32; 2]) -> impl Iterator<Item = ChunkPos> {
    let [from, to] = [low, high].map(|[x, z]| ChunkPos::of_block(x, z));
    (from.x..=to.x).flat_map(move |x| (from.z..=to.z).map(move |z| ChunkPos { x, z }))
}

/// Runs `placed` on a copy of the loaded chunks among `copied`; false means it did nothing.
fn on_copy(
    library: &Library,
    extent: Dimension,
    view: &dyn BlockView,
    (at, seed): ([i32; 3], i64),
    copied: impl Iterator<Item = ChunkPos>,
    placed: impl FnOnce(&mut Ctx) -> bool,
) -> Outcome {
    let centre = ChunkPos::of_block(at[0], at[2]);
    let copied = copied.filter(|&c| loaded(view, extent, c));
    let height = (extent.min_y, extent.height);
    let mut plot = Plot::copy(view, library, height, (centre, copied), |_, state| state);
    plot.region.seed = seed;
    plot.region.write_anywhere();
    let mut random = WorldgenRandom::new(seed);
    let mut ctx = Ctx {
        region: &mut plot.region,
        random: &mut random,
        lib: library,
    };
    if !placed(&mut ctx) {
        return Outcome::Failed;
    }
    // A feature drops what it cannot write, so the loaded chunks are all that it asks.
    Outcome::Built(plot.built(view))
}

/// The configured feature `name` of the vanilla data at `at`.
pub(crate) fn feature(
    library: &Library,
    extent: Dimension,
    view: &dyn BlockView,
    name: &str,
    (at, seed): ([i32; 3], i64),
) -> Result<Outcome, DataError> {
    // ponytail: the features of data packs are not read, as in Orewyn's `/place`.
    if !name.starts_with("minecraft:") {
        return Ok(Outcome::Unknown);
    }
    let found = match library.configured_from(&Value::from(name)) {
        Err(DataError::Missing { .. }) => return Ok(Outcome::Unknown),
        found => found?,
    };
    // As vanilla: the chunk of the position and the ones around it.
    let [x, _, z] = at;
    let around = || chunks([x - 16, z - 16], [x + 16, z + 16]);
    if !around().all(|c| loaded(view, extent, c)) {
        return Ok(Outcome::Unloaded);
    }
    Ok(on_copy(
        library,
        extent,
        view,
        (at, seed),
        around(),
        |ctx| found.place(ctx, at),
    ))
}

/// The template of `order` at its position, read from `json`.
pub(crate) fn template(
    library: &Library,
    extent: Dimension,
    view: &dyn BlockView,
    order: &TemplateOrder<'_>,
    json: &Value,
) -> Result<Outcome, DataError> {
    let template = Template::parse(library, json)?;
    let size = template.size();
    if size.iter().any(|&s| s < 1) {
        return Ok(Outcome::Failed);
    }
    let processors: Vec<Processor> = if order.integrity < 1.0 {
        vec![Processor::Rot {
            integrity: order.integrity,
            blocks: None,
        }]
    } else {
        Vec::new()
    };
    let placement = Placement {
        mirror: order.mirror,
        reference: order.at,
        known_shape: order.strict,
        keep_jigsaws: true,
        ..Placement::new(order.rotation, &processors)
    };
    let at = order.at;
    let far = placement.transform(size.map(|s| s - 1));
    let [low, high] = [i32::min, i32::max].map(|of| [0, 2].map(|a| of(at[a], at[a] + far[a])));
    if !chunks(low, high).all(|c| loaded(view, extent, c)) {
        return Ok(Outcome::Unloaded);
    }
    // One block more on each side, which the shapes at the border read.
    let around = chunks(low.map(|v| v - 1), high.map(|v| v + 1));
    Ok(on_copy(
        library,
        extent,
        view,
        (at, order.seed),
        around,
        |ctx| place(ctx, &template, at, &placement),
    ))
}
