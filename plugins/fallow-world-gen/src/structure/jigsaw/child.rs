//! One child for each jigsaw of a piece.

use alloc::collections::{BTreeMap, VecDeque};
use alloc::sync::Arc;
use alloc::vec::Vec;

use super::Piece;
use super::alias::Aliases;
use super::blocks::{Blocks, Placed};
use super::candidates::Attempt;
use super::space::Free;
use crate::data::DataError;
use crate::random::LegacyRandom;
use crate::structure::context::Context;
use crate::structure::geom::{BBox, Rotation, add, sub};
use crate::structure::heights::Surface;
use crate::structure::pool::Element;
use crate::structure::template::Template;

/// A piece waiting for its children.
#[derive(Clone, Copy)]
pub(super) struct State {
    pub(super) piece: usize,
    pub(super) free: usize,
    pub(super) depth: i32,
}

/// One start being grown.
pub(super) struct Assembly<'c> {
    pub(super) ctx: &'c Context<'c>,
    pub(super) aliases: Aliases,
    pub(super) random: LegacyRandom,
    pub(super) max_depth: i32,
    pub(super) expansion_hack: bool,
    /// The jigsaw of every feature element.
    pub(super) feature: Arc<Template>,
    pub(super) free: Vec<Free>,
    pub(super) pieces: Vec<Piece>,
    pub(super) queue: BTreeMap<i32, VecDeque<State>>,
}

/// The jigsaw being connected, and what is computed once for it.
pub(super) struct Source<'t> {
    pub(super) state: State,
    pub(super) jigsaw: Placed<'t>,
    /// The position the child's jigsaw must take.
    pub(super) target: [i32; 3],
    pub(super) local_y: i32,
    pub(super) free: usize,
    pub(super) rigid: bool,
    pub(super) box_y: i32,
    pub(super) ground_delta: i32,
    base_height: Option<i32>,
}

impl Assembly<'_> {
    pub(super) fn place_children(&mut self, state: State) -> Result<(), DataError> {
        let Some(piece) = self.pieces.get(state.piece) else {
            return Ok(());
        };
        let (element, position, rotation, bbox, ground_delta) = (
            Arc::clone(&piece.element),
            piece.position,
            piece.rotation,
            piece.bbox,
            piece.ground_level_delta,
        );
        let blocks = self.blocks(&element, rotation)?;
        let jigsaws = blocks.shuffled(position, &mut self.random);
        let mut inside = None;
        for jigsaw in jigsaws {
            let target = add(jigsaw.pos, jigsaw.front.step());
            let Some(pools) = self.pools(&jigsaw.data.pool)? else {
                continue;
            };
            let candidates = self.order(&pools, state.depth);
            let free = if bbox.contains(target) {
                *inside.get_or_insert_with(|| {
                    self.free.push(Free::new(bbox, Vec::new()));
                    self.free.len() - 1
                })
            } else {
                state.free
            };
            let mut source = Source {
                state,
                target,
                local_y: jigsaw.pos[1] - bbox.min[1],
                jigsaw,
                free,
                rigid: element.rigid,
                box_y: bbox.min[1],
                ground_delta,
                base_height: None,
            };
            self.try_candidates(&mut source, &candidates)?;
        }
        Ok(())
    }

    fn blocks(&self, element: &Element, rotation: Rotation) -> Result<Blocks, DataError> {
        Blocks::of(self.ctx.library, &self.feature, element, rotation)
    }

    /// The height the box must have for the children it could hold inside.
    fn expansion(&self, jigsaws: &[Placed<'_>], hack_box: &BBox) -> Result<i32, DataError> {
        if !self.expansion_hack || hack_box.y_span() > 16 {
            return Ok(0);
        }
        let mut most = 0;
        for j in jigsaws {
            if !hack_box.contains(add(j.pos, j.front.step())) {
                continue;
            }
            let library = self.ctx.library;
            let id = self.aliases.lookup(&j.data.pool);
            let Some(pool) = library.pool(id)? else {
                continue;
            };
            most = most
                .max(library.max_height(id)?)
                .max(library.max_height(&pool.fallback)?);
        }
        Ok(most)
    }

    pub(super) fn base_height(&self, source: &mut Source<'_>) -> i32 {
        if let Some(h) = source.base_height {
            return h;
        }
        let [x, _, z] = source.jigsaw.pos;
        let ctx = self.ctx;
        let h = ctx.heights.first_free(ctx.terrain, x, z, Surface::World);
        source.base_height = Some(h);
        h
    }

    /// Places `element` turned by `rotation` on the source jigsaw, if a jigsaw of it connects
    /// and the box fits.
    pub(super) fn try_rotation(
        &mut self,
        source: &mut Source<'_>,
        element: &Arc<Element>,
        rotation: Rotation,
    ) -> Result<Attempt, DataError> {
        let library = self.ctx.library;
        let blocks = self.blocks(element, rotation)?;
        let jigsaws = blocks.shuffled([0; 3], &mut self.random);
        let hack_box = library.bounding_box(element, [0; 3], rotation)?;
        // Only a box that fits needs it: growing a box never makes it fit.
        let mut expand_to = None;
        for jigsaw in &jigsaws {
            if !can_attach(&source.jigsaw, jigsaw) {
                continue;
            }
            let raw_position = sub(source.target, jigsaw.pos);
            // A box moves with its position.
            let raw = hack_box.moved(raw_position);
            let delta = source.local_y - jigsaw.pos[1] + source.jigsaw.front.step()[1];
            let both_rigid = source.rigid && element.rigid;
            let box_y = if both_rigid {
                source.box_y + delta
            } else {
                self.base_height(source) - jigsaw.pos[1]
            };
            let offset = box_y - raw.min[1];
            let mut bbox = raw.moved([0, offset, 0]);
            if !self.free.get(source.free).is_some_and(|f| f.fits(&bbox)) {
                continue;
            }
            let expand_to = match expand_to {
                Some(height) => height,
                None => *expand_to.insert(self.expansion(&jigsaws, &hack_box)?),
            };
            if expand_to > 0 {
                let new_height = (expand_to + 1).max(bbox.max[1] - bbox.min[1]);
                bbox.max[1] = bbox.max[1].max(bbox.min[1] + new_height);
                if !self.free.get(source.free).is_some_and(|f| f.fits(&bbox)) {
                    continue;
                }
            }
            let piece = Piece {
                element: Arc::clone(element),
                position: add(raw_position, [0, offset, 0]),
                rotation,
                bbox,
                ground_level_delta: if element.rigid {
                    source.ground_delta - delta
                } else {
                    1
                },
                junctions: Vec::new(),
            };
            self.attach(source, jigsaw.pos, piece, delta);
            return Ok(Attempt::Placed);
        }
        Ok(Attempt::Failed(blocks.count()))
    }
}

/// Whether two jigsaw blocks may connect.
fn can_attach(source: &Placed<'_>, target: &Placed<'_>) -> bool {
    source.front == target.front.opposite()
        && (source.data.rollable || source.top == target.top)
        && target
            .data
            .name
            .as_ref()
            .is_none_or(|n| *n == source.data.target)
}
