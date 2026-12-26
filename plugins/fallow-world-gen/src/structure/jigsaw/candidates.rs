//! The elements tried for one jigsaw, in vanilla's order.

use alloc::sync::Arc;
use alloc::vec::Vec;

use super::child::{Assembly, Source};
use crate::data::DataError;
use crate::random::RandomSource;
use crate::structure::geom::Rotation;
use crate::structure::pool::{Element, ElementKind, Pool};

/// The pool of a jigsaw and its fallback.
pub(super) type Pools = (Arc<Pool>, Arc<Pool>);

impl Assembly<'_> {
    /// The pools for a jigsaw of pool `id`; `None` skips the jigsaw.
    pub(super) fn pools(&self, id: &str) -> Result<Option<Pools>, DataError> {
        let library = self.ground.library();
        let id = self.aliases.lookup(id);
        let empty = "minecraft:empty";
        let Some(pool) = library.pool(id)? else {
            return Ok(None);
        };
        if pool.elements.is_empty() && id != empty {
            return Ok(None);
        }
        let Some(fallback) = library.pool(&pool.fallback)? else {
            return Ok(None);
        };
        if fallback.elements.is_empty() && pool.fallback != empty {
            return Ok(None);
        }
        Ok(Some((pool, fallback)))
    }

    /// The elements to try, in order: the pool's shuffled, then the fallback's shuffled.
    pub(super) fn order<'p>(
        &mut self,
        (pool, fallback): &'p Pools,
        depth: i32,
    ) -> Vec<&'p Arc<Element>> {
        let own: &[Arc<Element>] = if depth == self.max_depth {
            &[]
        } else {
            &pool.elements
        };
        let mut out = Vec::with_capacity(own.len() + fallback.elements.len());
        out.extend(own);
        self.random.shuffle(&mut out);
        out.extend(&fallback.elements);
        self.random.shuffle(&mut out[own.len()..]);
        out
    }

    /// Places the first candidate that connects and fits.
    ///
    /// A pool repeats an element by its weight. A repeat of one that failed fails again, as
    /// nothing changed, so it only draws what its shuffles would.
    pub(super) fn try_candidates(
        &mut self,
        source: &mut Source<'_>,
        candidates: &[&Arc<Element>],
    ) -> Result<(), DataError> {
        // Each failed element with its number of jigsaws.
        let mut failed: Vec<(&Arc<Element>, usize)> = Vec::new();
        for &element in candidates {
            if matches!(element.kind, ElementKind::Empty) {
                break;
            }
            let mut rotations = Rotation::ALL;
            self.random.shuffle(&mut rotations);
            if let Some(&(_, count)) = failed.iter().find(|(e, _)| Arc::ptr_eq(e, element)) {
                for _ in rotations {
                    // A `Vec` of units does not allocate.
                    self.random.shuffle(alloc::vec![(); count].as_mut_slice());
                }
                continue;
            }
            let mut count = 0;
            for rotation in rotations {
                match self.try_rotation(source, element, rotation)? {
                    Attempt::Placed => return Ok(()),
                    Attempt::Failed(jigsaws) => count = jigsaws,
                }
            }
            failed.push((element, count));
        }
        Ok(())
    }
}

/// What became of one rotation of an element.
pub(super) enum Attempt {
    Placed,
    /// Nothing fit; holds the number of jigsaws of the element.
    Failed(usize),
}
