//! Runs a tree feature on the 3 by 3 chunks around the sapling.

use alloc::vec::Vec;
use orewyn::chunks::ChunkPos;
use orewyn::chunks::behaviour::Pos;

use crate::rules::Cx;
use fallow_world_gen::features::feature::Ctx;
use fallow_world_gen::features::plot::{Plot, full_first};
use fallow_world_gen::features::{Library, State};
use fallow_world_gen::random::WorldgenRandom;

/// The blocks below and above the sapling that the plot spans: the roots and the tallest tree.
const BELOW: i32 = 16;
const HEIGHT: i32 = 64;

/// What stays where a sapling is taken away: water where it stood in water.
fn left(cx: Cx<'_>, state: State) -> State {
    if cx.w.prop(state, "waterlogged") == "true" {
        cx.default_of("minecraft:water")
    } else {
        cx.w.data.air
    }
}

/// Runs `place` on the world around `origin`, with the blocks of `cleared` gone, and again
/// from the start while it asks for blocks that were not read yet.
/// Returns the blocks to set, the full blocks first so that what hangs on them stays; nothing
/// when `place` did nothing or a block fell outside the world.
pub(crate) fn run(
    cx: Cx<'_>,
    library: &Library,
    origin: Pos,
    cleared: &[Pos],
    seed: i64,
    place: impl Fn(&mut Ctx) -> bool,
) -> Vec<(Pos, State)> {
    let centre = ChunkPos::of_block(origin[0], origin[2]);
    let around = (-1..=1).flat_map(|x| (-1..=1).map(move |z| (x, z)));
    let chunks = around.map(|(dx, dz)| ChunkPos {
        x: centre.x + dx,
        z: centre.z + dz,
    });
    let extent = (origin[1] - BELOW, HEIGHT);
    let mut plot = Plot::new(cx.w.view, library, extent, (centre, chunks));
    let placed = plot.place(|region| {
        for &[x, y, z] in cleared {
            let state = region.get(x, y, z);
            region.set_raw(x, y, z, left(cx, state));
        }
        place(&mut Ctx {
            region,
            random: &mut WorldgenRandom::new(seed),
            lib: library,
        })
    });
    if !placed {
        return Vec::new();
    }
    let (mut blocks, lost) = plot.changes();
    if lost {
        return Vec::new();
    }
    full_first(&library.shared.registry, &mut blocks);
    blocks
}

/// [`run`] for one feature of the data, such as `oak`, placed at `origin`.
pub(crate) fn feature(
    cx: Cx<'_>,
    library: &Library,
    name: &str,
    origin: Pos,
    cleared: &[Pos],
    seed: i64,
) -> Vec<(Pos, State)> {
    let name = serde_json::Value::String(format!("minecraft:{name}"));
    // A test grows each kind of tree, so a feature that cannot be read does not get this far.
    let Ok(found) = library.configured_from(&name) else {
        return Vec::new();
    };
    run(cx, library, origin, cleared, seed, |ctx| {
        found.place(ctx, origin)
    })
}
