//! What a decoration changed in one chunk, so that it can be written again into a fresh copy of
//! the chunk without running the decoration.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use orewyn::chunks::Compound;

use super::{ChunkData, Journal, StructureEntity};
use crate::features::registry::{State, narrow};

mod wire;

/// The blocks, block entities and notes that differ, and the post processing marks and
/// entities that were added.
///
/// Whatever else decoration comes to write into [`ChunkData`] belongs here too, or a served
/// chunk loses it.
#[derive(Default)]
pub struct ChunkChanges {
    /// Index into the states of the chunk, and the new state.
    states: Vec<(u32, State)>,
    post_process: Vec<[i32; 3]>,
    /// `None` where the block entity was removed.
    block_entities: Vec<([i32; 3], Option<Compound>)>,
    notes: Vec<([i32; 3], [i32; 2])>,
    entities: Vec<StructureEntity>,
}

impl ChunkChanges {
    /// The positions that the decoration marked for the update of their shape.
    #[must_use]
    pub fn marks(&self) -> &[[i32; 3]] {
        &self.post_process
    }

    /// The states that were written, by their index in the chunk.
    pub(crate) fn states(&self) -> &[(u32, State)] {
        &self.states
    }

    /// Whether nothing was changed.
    pub(crate) fn is_empty(&self) -> bool {
        self.states.is_empty()
            && self.post_process.is_empty()
            && self.block_entities.is_empty()
            && self.notes.is_empty()
            && self.entities.is_empty()
    }
}

/// What a chunk held before a decoration, as far as its writes do not say.
pub(crate) struct Before {
    post_process: usize,
    block_entities: BTreeMap<[i32; 3], Compound>,
    notes: BTreeMap<[i32; 3], [i32; 2]>,
    entities: usize,
}

impl ChunkData {
    /// Everything that the chunk holds beside its states, as changes to a chunk without it.
    pub(crate) fn all_but_states(&self) -> ChunkChanges {
        ChunkChanges {
            states: Vec::new(),
            post_process: self.post_process.clone(),
            block_entities: (self.block_entities.iter())
                .map(|(pos, data)| (*pos, Some(data.clone())))
                .collect(),
            notes: self.notes.iter().map(|(k, v)| (*k, *v)).collect(),
            entities: self.entities.clone(),
        }
    }

    /// Starts to record what is written into this chunk.
    pub(crate) fn begin(&mut self) -> Before {
        self.journal = Some(Journal::default());
        Before {
            post_process: self.post_process.len(),
            block_entities: self.block_entities.clone(),
            notes: self.notes.clone(),
            entities: self.entities.len(),
        }
    }

    /// Writes the state at index `at` and returns the one it replaces. Every write into a
    /// loaded chunk goes through here, or [`Self::finish`] misses it.
    pub(super) fn write(&mut self, at: usize, state: State) -> State {
        let old = State::from(core::mem::replace(&mut self.states[at], narrow(state)));
        if let Some(lazy) = &mut self.lazy {
            lazy.written.entry(at).or_insert_with(|| narrow(old));
        }
        if let Some(journal) = &mut self.journal
            && old != state
        {
            journal.note(self.states.len(), at, old);
        }
        old
    }

    /// The states that differ from those at [`Self::begin`], by index. It costs as much as
    /// was written, however large the chunk is.
    fn written(&mut self) -> Vec<(u32, State)> {
        let journal = self.journal.take().unwrap_or_default();
        let mut written: Vec<_> = journal
            .into_sorted()
            .into_iter()
            .filter_map(|(at, old)| {
                let new = State::from(*self.states.get(usize::try_from(at).ok()?)?);
                (new != old).then_some((at, new))
            })
            .collect();
        // The list is collected in the room of the journal, which holds every write.
        written.shrink_to_fit();
        written
    }

    /// What turns this chunk as it was at [`Self::begin`] into what it is now.
    pub(crate) fn finish(&mut self, before: Before) -> ChunkChanges {
        let Before {
            post_process,
            block_entities,
            notes: held,
            entities,
        } = before;
        let states = self.written();
        let marks = self.post_process.get(post_process..);
        let now = &self.block_entities;
        let mut changed: Vec<_> = now
            .iter()
            .filter(|(pos, data)| block_entities.get(*pos) != Some(*data))
            .map(|(pos, data)| (*pos, Some(data.clone())))
            .collect();
        let removed = block_entities
            .into_keys()
            .filter(|pos| !now.contains_key(pos));
        changed.extend(removed.map(|pos| (pos, None)));
        let notes = self
            .notes
            .iter()
            .filter(|(key, value)| held.get(*key) != Some(*value))
            .map(|(key, value)| (*key, *value))
            .collect();
        let entities = self.entities.get(entities..);
        ChunkChanges {
            entities: entities.unwrap_or_default().to_vec(),
            notes,
            block_entities: changed,
            states,
            post_process: marks.unwrap_or_default().to_vec(),
        }
    }

    /// Writes `changes` into the chunk. The heightmaps that follow writes must not be taken
    /// yet: they are read from the blocks on first use.
    pub(crate) fn apply(&mut self, changes: &ChunkChanges) {
        for (i, state) in &changes.states {
            if let Some(slot) = self.states.get_mut(*i as usize) {
                *slot = narrow(*state);
            }
        }
        self.post_process.extend_from_slice(&changes.post_process);
        self.notes.extend(changes.notes.iter().copied());
        self.entities.extend_from_slice(&changes.entities);
        for (pos, data) in &changes.block_entities {
            self.replace_block_entity(*pos, data.as_ref());
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::sync::Arc;
    use alloc::vec::Vec;

    use orewyn::chunks::Tag;

    use super::{ChunkData, StructureEntity};
    use crate::biome::ChunkBiomes;

    #[test]
    fn a_fresh_copy_gets_the_blocks_marks_and_block_entities_that_were_written() {
        let plains: Arc<str> = Arc::from("minecraft:plains");
        let biomes = ChunkBiomes::new((0, 0), (0, 16), 0, |_, _, _| Arc::clone(&plains));
        let mut before = ChunkData::new(vec![0; 4096], Arc::new(biomes));
        let data = |id: &str| [("id".to_owned(), Tag::String(id.into()))].into();
        before.replace_block_entity([1, 2, 3], Some(&data("kept")));
        before.replace_block_entity([4, 5, 6], Some(&data("removed")));
        let mut after = before.clone();
        let mark = after.begin();
        after.write(300, 7);
        after.post_process.push([1, 1, 1]);
        after.notes.insert([0, 64, 0], [71, 70]);
        after.replace_block_entity([4, 5, 6], None);
        after.replace_block_entity([7, 8, 9], Some(&data("new")));
        after.entities.push(StructureEntity::ItemFrame {
            block: [1, 2, 3],
            facing: 3,
            item: "minecraft:elytra".into(),
        });
        let changes = after.finish(mark);
        before.apply(&changes);
        assert_eq!(before.states, after.states);
        assert_eq!(before.post_process, after.post_process);
        assert_eq!(before.block_entities, after.block_entities);
        assert_eq!(before.notes, after.notes);
        assert_eq!(before.entities, after.entities);
    }

    /// The record of the writes says what a comparison of every block would say.
    #[test]
    fn the_recorded_states_are_those_that_differ() {
        let plains: Arc<str> = Arc::from("minecraft:plains");
        let biomes = ChunkBiomes::new((0, 0), (0, 16), 0, |_, _, _| Arc::clone(&plains));
        let before = ChunkData::new(vec![0; 4096], Arc::new(biomes));
        let mut after = before.clone();
        let _mark = after.begin();
        // Positions that repeat, and writes that put back what was there.
        for i in 0..5000_u32 {
            after.write((i * 7919 % 600) as usize, i % 3);
        }
        let compared: Vec<_> = (0_u32..)
            .zip(after.states.iter().zip(&before.states))
            .filter(|(_, (new, old))| new != old)
            .map(|(at, (new, _))| (at, u32::from(*new)))
            .collect();
        assert!(!compared.is_empty());
        let written = after.written();
        assert_eq!(written, compared);
        // A served world keeps thousands of these: the room of the record of every write
        // is not kept with them.
        assert_eq!(written.capacity(), written.len());
    }
}
