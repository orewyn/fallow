//! The jigsaw blocks of an element, read from its template without copying their names.

use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Reverse;

use crate::data::DataError;
use crate::random::{LegacyRandom, RandomSource};
use crate::structure::geom::{Direction, Pos, Rotation, add};
use crate::structure::library::Library;
use crate::structure::pool::{Element, ElementKind};
use crate::structure::template::{Jigsaw, Template};

/// A jigsaw of a template, turned and moved.
#[derive(Clone, Copy)]
pub(super) struct Placed<'t> {
    pub(super) data: &'t Jigsaw,
    pub(super) pos: Pos,
    pub(super) front: Direction,
    pub(super) top: Direction,
}

/// The template that holds an element's jigsaws, and the turn that applies to them.
pub(super) struct Blocks {
    template: Option<Arc<Template>>,
    turn: Rotation,
}

/// The single jigsaw that every feature element has, which no rotation turns.
pub(super) fn feature() -> Arc<Template> {
    let empty: Arc<str> = Arc::from("minecraft:empty");
    Arc::new(Template {
        size: [0; 3],
        jigsaws: vec![Jigsaw {
            pos: [0; 3],
            front: Direction::Down,
            top: Direction::South,
            rollable: true,
            name: None,
            pool: Arc::clone(&empty),
            target: empty,
            placement_priority: 0,
            selection_priority: 0,
        }],
    })
}

impl Blocks {
    pub(super) fn of(
        library: &Library,
        feature: &Arc<Template>,
        element: &Element,
        rotation: Rotation,
    ) -> Result<Self, DataError> {
        let (template, turn) = match &element.kind {
            ElementKind::Single { template, .. } => (Some(library.template(template)?), rotation),
            ElementKind::List(parts) => match parts.first() {
                Some(first) => return Self::of(library, feature, first, rotation),
                None => (None, rotation),
            },
            ElementKind::Feature(_) => (Some(Arc::clone(feature)), Rotation::None),
            ElementKind::Empty => (None, rotation),
        };
        Ok(Self { template, turn })
    }

    fn jigsaws(&self) -> &[Jigsaw] {
        self.template.as_ref().map_or(&[], |t| &t.jigsaws)
    }

    /// The number of jigsaws, the same for every rotation.
    pub(super) fn count(&self) -> usize {
        self.jigsaws().len()
    }

    /// The jigsaw blocks of a piece at `pos`: shuffled, then ordered by selection priority.
    pub(super) fn shuffled(&self, pos: Pos, random: &mut LegacyRandom) -> Vec<Placed<'_>> {
        let turn = self.turn;
        let mut out: Vec<Placed<'_>> = self
            .jigsaws()
            .iter()
            .map(|data| Placed {
                data,
                pos: add(turn.apply(data.pos), pos),
                front: turn.turn(data.front),
                top: turn.turn(data.top),
            })
            .collect();
        random.shuffle(&mut out);
        out.sort_by_key(|j| Reverse(j.data.selection_priority));
        out
    }
}

impl Library {
    /// The jigsaws of an element at `pos`, shuffled, then ordered
    /// by selection priority.
    ///
    /// # Errors
    /// When a template cannot be read.
    pub fn jigsaws(
        &self,
        element: &Element,
        pos: Pos,
        rotation: Rotation,
        random: &mut LegacyRandom,
    ) -> Result<Vec<Jigsaw>, DataError> {
        let blocks = Blocks::of(self, &feature(), element, rotation)?;
        let turned = |j: Placed<'_>| Jigsaw {
            pos: j.pos,
            front: j.front,
            top: j.top,
            ..j.data.clone()
        };
        Ok(blocks
            .shuffled(pos, random)
            .into_iter()
            .map(turned)
            .collect())
    }
}
