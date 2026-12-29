//! The settings of placing a template.

use super::processor::Processor;
use crate::structure::{Mirror, Pos, Rotation};

/// Where the palette choice and the processors that draw take their random numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::features) enum PlaceRandom {
    /// The decoration random source: features set it in their settings.
    Decoration,
    /// A source seeded with the position: structure pieces set none.
    Position,
}

/// What a template's blocks mark for when the chunk becomes full.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::features) enum Marks {
    /// What any block set during generation marks.
    AsSet,
    /// Nothing, as vanilla's jigsaw pieces place.
    Nothing,
}

/// How a template is placed.
#[derive(Clone, Copy)]
pub(in crate::features) struct Placement<'a> {
    pub(in crate::features) mirror: Mirror,
    pub(in crate::features) rotation: Rotation,
    /// The template position that the turn goes around.
    pub(in crate::features) pivot: Pos,
    /// The inclusive corners outside which nothing is placed.
    pub(in crate::features) bounds: Option<(Pos, Pos)>,
    pub(in crate::features) processors: &'a [Processor],
    /// Blocks set into water stay waterlogged.
    pub(in crate::features) waterlogging: bool,
    /// The position that processors compare against.
    pub(in crate::features) reference: Pos,
    pub(in crate::features) random: PlaceRandom,
    /// The placed blocks keep their states. Coded template pieces leave it off,
    /// and each block then takes the shape its neighbours give it.
    pub(in crate::features) known_shape: bool,
    /// Jigsaws stay as they are, as a jigsaw block's Generate may ask.
    pub(in crate::features) keep_jigsaws: bool,
    /// What the placed blocks mark.
    pub(in crate::features) marks: Marks,
}

impl<'a> Placement<'a> {
    /// The settings features start from: turned about the origin, waterlogged, with the
    /// decoration random source.
    pub(in crate::features) fn new(rotation: Rotation, processors: &'a [Processor]) -> Self {
        Self {
            mirror: Mirror::None,
            rotation,
            pivot: [0; 3],
            bounds: None,
            processors,
            waterlogging: true,
            reference: [0; 3],
            random: PlaceRandom::Decoration,
            known_shape: true,
            keep_jigsaws: false,
            marks: Marks::AsSet,
        }
    }

    pub(super) fn allows(&self, pos: Pos) -> bool {
        self.bounds
            .is_none_or(|(min, max)| (0..3).all(|i| (min[i]..=max[i]).contains(&pos[i])))
    }

    /// The template position mirrored, then
    /// turned about the pivot.
    pub(in crate::features) fn transform(&self, pos: Pos) -> Pos {
        let [x, y, z] = self.mirror.apply(pos);
        let [dx, _, dz] = self
            .rotation
            .apply([x - self.pivot[0], y, z - self.pivot[2]]);
        [dx + self.pivot[0], y, dz + self.pivot[2]]
    }
}
