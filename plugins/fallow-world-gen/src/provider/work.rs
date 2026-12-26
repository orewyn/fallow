//! The order in which one copy makes what a chunk needs, so that copies that need the same
//! share the work.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use super::memo::State;
use super::{Local, VanillaGenerator, order};
use crate::features::ChunkData;

/// Undecorated chunks by their positions.
type Terrains = Vec<((i32, i32), ChunkData)>;

impl VanillaGenerator {
    /// Makes what is missing for the decorations of `of`, taking whatever is ready and that no
    /// other worker or copy is making, so that those that need the same decorations share the
    /// work and do not queue for it. This only orders the work: [`Self::decoration`] would make
    /// it too.
    pub(super) fn share_work(
        &self,
        local: &Local,
        structures: bool,
        of: Vec<(i32, i32)>,
    ) -> Result<(), String> {
        let key = |pos| (local.seed, structures, pos);
        let state = |pos| self.decorations.state(&local.share, key(pos));
        let mut missing = Vec::new();
        let mut seen = BTreeSet::new();
        let mut open = of;
        while let Some(pos) = open.pop() {
            if seen.insert(pos) && state(pos) != State::Made {
                missing.push(pos);
                open.extend(order::before(pos));
            }
        }
        while !missing.is_empty() {
            let (mut made, mut theirs) = (false, None);
            for pos in &missing {
                let now = state(*pos);
                if now == State::Made
                    || !order::before(*pos).iter().all(|p| state(*p) == State::Made)
                {
                    continue;
                }
                if now == State::Missing && self.decorations.claim(&local.share, key(*pos)) {
                    self.decoration(local, structures, *pos)?;
                    made = true;
                } else {
                    theirs.get_or_insert(*pos);
                }
            }
            // Nothing was ready to make: wait for one that somebody else is making.
            if let Some(pos) = theirs.filter(|_| !made) {
                self.decoration(local, structures, pos)?;
            } else if !made {
                // One was dropped as it was made: the caller makes it when it asks.
                break;
            }
            missing.retain(|pos| state(*pos) != State::Made);
        }
        Ok(())
    }

    /// The undecorated chunks at `of`. Those that nobody makes are made first, so that two
    /// copies that need the same ones each make a part and wait less.
    pub(super) fn terrains(
        &self,
        local: &Local,
        structures: bool,
        of: impl IntoIterator<Item = (i32, i32)> + Clone,
    ) -> Result<Terrains, String> {
        if local.share.is_some() {
            for pos in of.clone() {
                let key = (local.seed, structures, pos);
                if self.old_chunk(pos).is_none()
                    && self.terrain.state(&local.share, key) == State::Missing
                    && self.terrain.claim(&local.share, key)
                {
                    self.undecorated(local, structures, pos)?;
                }
            }
        }
        of.into_iter()
            .map(|at| Ok((at, self.undecorated(local, structures, at)?)))
            .collect()
    }
}
