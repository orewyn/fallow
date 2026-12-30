//! The structure data of one chunk in storage's neutral form.

use alloc::collections::BTreeMap;
use alloc::string::ToString as _;
use alloc::sync::Arc;
use alloc::vec::Vec;

use orewyn::chunks::ChunkPos;
use orewyn::chunks::structures::{
    ChunkStructures, JigsawPiece, PieceJunction, SavedPiece, StructureStart,
};

use super::data::Catalog;
use super::jigsaw::Piece;
use super::world::Start;

/// The starts of the chunk and the references of the starts that reach it.
///
/// A start whose pieces are not all supported is left out, and vanilla drops a start without
/// pieces.
#[must_use]
pub fn chunk_structures(
    catalog: &Catalog,
    own: &[Arc<Start>],
    near: &[Arc<Start>],
) -> ChunkStructures {
    let id = |s: &Start| &catalog.structures[s.structure].id;
    let starts = own
        .iter()
        .filter(|s| !s.pieces.is_empty())
        .filter_map(|s| {
            let pieces: Option<Vec<SavedPiece>> = s.pieces.iter().map(|p| p.save()).collect();
            Some(StructureStart {
                id: id(s).clone(),
                chunk: ChunkPos {
                    x: s.chunk.0,
                    z: s.chunk.1,
                },
                pieces: pieces?,
            })
        })
        .collect();
    let mut references: BTreeMap<&str, Vec<ChunkPos>> = BTreeMap::new();
    // Each saved piece is dropped at once: only whether all of them save matters here.
    for start in near
        .iter()
        .filter(|s| !s.pieces.is_empty() && s.pieces.iter().all(|p| p.save().is_some()))
    {
        let (x, z) = start.chunk;
        references
            .entry(id(start))
            .or_default()
            .push(ChunkPos { x, z });
    }
    ChunkStructures {
        starts,
        references: references
            .into_iter()
            .map(|(id, chunks)| (id.to_string(), chunks))
            .collect(),
    }
}

/// The saved form of a jigsaw piece.
pub(crate) fn jigsaw(p: &Piece) -> JigsawPiece {
    let ([x0, y0, z0], [x1, y1, z1]) = (p.bbox.min, p.bbox.max);
    JigsawPiece {
        bounding_box: [x0, y0, z0, x1, y1, z1],
        position: p.position.into(),
        rotation: p.rotation.saved_name(),
        ground_level_delta: p.ground_level_delta,
        junctions: p
            .junctions
            .iter()
            .map(|j| PieceJunction {
                source: [j.x, j.ground_y, j.z].into(),
                delta_y: j.delta_y,
                rigid: j.other_rigid,
            })
            .collect(),
        element: p.element.source.to_string(),
    }
}
