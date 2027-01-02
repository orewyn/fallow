//! The generation point of each structure type, without its pieces
//! for the types that are not jigsaw.

use alloc::sync::Arc;
use alloc::vec::Vec;

use super::context::{Context, Detail};
use super::corner::on_corner;
use super::data::StructureDef;
use super::fortress;
use super::geom::Pos;
use super::heights::Surface;
use super::jigsaw::{self, Piece};
use super::json::full_id;
use super::mineshaft;
use super::ocean;
use super::piece::{AfterPlace, StructurePiece};
use super::placement::large_feature_random;
use super::scattered;
use super::stronghold;
use super::templated;
use super::world::Start;
use crate::data::DataError;
use crate::features::jigsaw::JigsawStructurePiece;
use crate::random::{LegacyRandom, RandomSource};
use crate::structure::biome_tag;
use crate::sync::OnceLock;
use crate::terrain::Cell;

/// The sea level of the overworld.
const SEA_LEVEL: i32 = 63;

/// What a successful start is made of.
#[derive(Default)]
pub(super) struct Made {
    /// The pieces, for the types whose layout is supported.
    pub(super) pieces: Vec<Arc<dyn StructurePiece>>,
    /// What the structure does once its pieces are placed in a chunk.
    pub(super) after_place: Option<Arc<dyn AfterPlace>>,
}

impl Made {
    /// A start of one piece.
    pub(super) fn of(piece: Arc<dyn StructurePiece>) -> Self {
        Self {
            pieces: vec![piece],
            ..Self::default()
        }
    }

    /// The pieces of a jigsaw start.
    pub(super) fn jigsaw(pieces: Vec<Piece>, waterlogging: bool, keep_jigsaws: bool) -> Self {
        let wrap = |piece| -> Arc<dyn StructurePiece> {
            Arc::new(JigsawStructurePiece {
                piece,
                waterlogging,
                keep_jigsaws,
            })
        };
        Self {
            pieces: pieces.into_iter().map(wrap).collect(),
            ..Self::default()
        }
    }

    /// The start that these pieces make.
    pub(super) fn start(self, set: usize, structure: usize, chunk: (i32, i32)) -> Start {
        Start {
            set,
            structure,
            chunk,
            pieces: self.pieces,
            after_place: self.after_place,
            bounds: OnceLock::new(),
        }
    }
}

/// Tries to start `def` in chunk `(cx, cz)`.
pub(super) fn generate(
    ctx: &Context<'_>,
    def: &StructureDef,
    (cx, cz): (i32, i32),
) -> Result<Option<Made>, DataError> {
    let mut random = large_feature_random(ctx.terrain.seed(), cx, cz);
    let corner = [cx * 16, 0, cz * 16];
    match def.kind.as_str() {
        "jigsaw" => {
            let pieces = jigsaw::start(ctx, &def.json, random, (cx, cz))?;
            let waterlogging = def.json["liquid_settings"].as_str() != Some("ignore_waterlogging");
            Ok(pieces.map(|pieces| Made::jigsaw(pieces, waterlogging, false)))
        }
        "mineshaft" => {
            let mesa = def.json["mineshaft_type"].as_str() == Some("mesa");
            let made = mineshaft::layout(ctx, mesa, random, (cx, cz))?
                .filter(|(point, _)| ctx.biome_allows(*point))
                .map(|(_, pieces)| Made {
                    pieces,
                    ..Made::default()
                });
            Ok(made)
        }
        "stronghold" => {
            let found = ctx.biome_allows(corner);
            Ok(found.then(|| Made {
                pieces: if ctx.detail == Detail::Pieces {
                    stronghold::layout(ctx.terrain.seed(), (cx, cz))
                } else {
                    Vec::new()
                },
                ..Made::default()
            }))
        }
        "swamp_hut" | "desert_pyramid" | "jungle_temple" => {
            Ok(scattered::start(ctx, &def.kind, &mut random, (cx, cz)))
        }
        "igloo" => {
            let made = on_top(ctx, (cx, cz), Surface::World).filter(|&p| ctx.biome_allows(p));
            made.map(|_| templated::igloo(ctx, &mut random, (cx, cz)))
                .transpose()
        }
        "buried_treasure" => {
            let top = on_top(ctx, (cx, cz), Surface::OceanFloor);
            let made = top
                .filter(|&p| ctx.biome_allows(p))
                .map(|_| Made::of(super::buried_treasure::piece((cx, cz))));
            Ok(made)
        }
        "ocean_ruin" | "shipwreck" => ocean::start(ctx, def, (cx, cz), &mut random),
        "ocean_monument" => {
            let made = monument(ctx, (cx, cz))?
                .map(|_| Made::of(super::monument::building(&mut random, (cx, cz))));
            Ok(made)
        }
        // An end city has the point of a mansion, in the End.
        "woodland_mansion" | "end_city" => on_corner(ctx, def, (cx, cz), random),
        "fortress" => Ok(fortress_start(ctx, random, (cx, cz))),
        "nether_fossil" => templated::fossil(ctx, &def.json, (cx, cz), random),
        "ruined_portal" => templated::ruined_portal(ctx, def, (cx, cz), &mut random),
        _ => Ok(None),
    }
}

/// A fortress picks its height after it is built, so its generation point is at y 64.
fn fortress_start(ctx: &Context<'_>, random: LegacyRandom, (cx, cz): (i32, i32)) -> Option<Made> {
    let point = [cx * 16, 64, cz * 16];
    ctx.biome_allows(point).then(|| Made {
        pieces: fortress::layout(random, (cx, cz)),
        after_place: None,
    })
}

/// The top of the chunk's middle, or `None` where no height of the column has a biome of the
/// structure, which saves the height.
pub(super) fn on_top(ctx: &Context<'_>, (cx, cz): (i32, i32), surface: Surface) -> Option<Pos> {
    let (x, z) = (cx * 16 + 8, cz * 16 + 8);
    if !ctx.may_allow_over_surface(x, z, -1) {
        return None;
    }
    let y = ctx.heights.first_free(ctx.terrain, x, z, surface) - 1;
    Some([x, y, z])
}

/// The lowest surface under the four corners of a box, if it is at least
/// `floor`. The first corner below `floor` settles it, and no further column is made.
pub(super) fn lowest_y_from(
    ctx: &Context<'_>,
    (x, z): (i32, i32),
    (sx, sz): (i32, i32),
    floor: i32,
) -> Option<i32> {
    [(x, z), (x, z + sz), (x + sx, z), (x + sx, z + sz)]
        .into_iter()
        .try_fold(i32::MAX, |low, (px, pz)| {
            let y = ctx.heights.first_free(ctx.terrain, px, pz, Surface::World) - 1;
            (y >= floor).then_some(low.min(y))
        })
}

/// The temples need all corners at sea level or above.
pub(super) fn single_piece(
    ctx: &Context<'_>,
    (cx, cz): (i32, i32),
    size: (i32, i32),
) -> Option<Pos> {
    // The biome first: it is cheaper than the corners, and the answer is the same.
    let top = on_top(ctx, (cx, cz), Surface::World)?;
    lowest_y_from(ctx, (cx * 16, cz * 16), size, SEA_LEVEL)?;
    Some(top)
}

fn monument(ctx: &Context<'_>, (cx, cz): (i32, i32)) -> Result<Option<Pos>, DataError> {
    if !ctx.may_allow_over_surface(cx * 16 + 8, cz * 16 + 8, -1) {
        return Ok(None);
    }
    let tag = full_id("required_ocean_monument_surrounding");
    let surrounding = biome_tag(ctx.biome_tags, &tag)?;
    let (x, z) = (cx * 16 + 9, cz * 16 + 9);
    let quarts = |v: i32| ((v - 29) >> 2)..=((v + 29) >> 2);
    let mut probe = ctx.terrain.biome_probe();
    for qz in quarts(z) {
        for qx in quarts(x) {
            if probe.any_in_column((qx, qz), quarts(SEA_LEVEL), |b| !surrounding.contains(b)) {
                return Ok(None);
            }
        }
    }
    let top = on_top(ctx, (cx, cz), Surface::OceanFloor);
    Ok(top.filter(|&p| ctx.biome_allows(p)))
}

/// The point of a nether fossil: down from a drawn height to the first air over solid
/// ground, above the lava sea.
pub(super) fn nether_fossil(
    ctx: &Context<'_>,
    json: &serde_json::Value,
    (cx, cz): (i32, i32),
    random: &mut LegacyRandom,
) -> Result<Option<Pos>, DataError> {
    let x = cx * 16 + random.next_int_bounded(16);
    let z = cz * 16 + random.next_int_bounded(16);
    let sea = ctx.terrain.anchors().sea_level;
    let mut y = ctx.sample_height(&json["height"], random)?;
    // The biome first: it is far cheaper than the column.
    if !ctx.may_allow(x, z, (sea, y)) {
        return Ok(None);
    }
    let column = ctx.heights.column(ctx.terrain, x, z);
    let cell = |y: i32| {
        let index = usize::try_from(y - column.min_block_y).ok();
        solid_and_filled(index.and_then(|i| column.cells.get(i)))
    };
    while y > sea {
        y -= 1;
        if !cell(y + 1).1 && cell(y).0 {
            break;
        }
    }
    Ok((y > sea).then_some([x, y, z]))
}

/// Whether a base column cell is neither air nor a fluid, and whether it is not air.
pub(super) fn solid_and_filled(cell: Option<&Cell>) -> (bool, bool) {
    match cell {
        Some(Cell::Solid) => (true, true),
        Some(Cell::Block(b)) => (false, !b.is_air()),
        None => (false, false),
    }
}
