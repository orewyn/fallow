//! The pieces of `/place jigsaw`, which have no structure.

use alloc::vec::Vec;

use orewyn::chunks::behaviour::JigsawStart;
use serde_json::Value;

use super::Piece;
use super::alias::Aliases;
use super::start::{Bounds, first, grow};
use crate::data::DataError;
use crate::random::LegacyRandom;
use crate::structure::context::Context;

/// The distance from its start that `/place jigsaw` lets a structure grow.
const PLACED_REACH: i32 = 128;

/// The pieces that grow from `pool`, with the jigsaw named `target` of the start piece at
/// `order.at`, as `/place jigsaw` and a jigsaw block's Generate button grow them; `None`
/// for an unknown pool and a start piece without that jigsaw.
pub(crate) fn start_at(
    ctx: &Context<'_>,
    order: &JigsawStart<'_>,
) -> Result<Option<Vec<Piece>>, DataError> {
    let library = ctx.library;
    if library.pool(order.pool)?.is_none() {
        return Ok(None);
    }
    let mut random = LegacyRandom::new(order.seed);
    let wanted = Some(order.target);
    let Some(first) = first(library, order.pool, wanted, order.at, &mut random)? else {
        return Ok(None);
    };
    let [x, z] = [0, 2].map(|a| i32::midpoint(first.bbox.max[a], first.bbox.min[a]));
    let bottom = first.origin[1];
    let center = [x, bottom + first.local[1], z];
    let bounds = Bounds {
        depth: order.levels,
        reach: (PLACED_REACH, PLACED_REACH),
        padding: (0, 0),
        expansion_hack: false,
    };
    let piece = first.at_height(bottom);
    let aliases = Aliases::new(&Value::Null, order.at, order.seed);
    grow(ctx, &bounds, (piece, center), aliases, random).map(Some)
}
