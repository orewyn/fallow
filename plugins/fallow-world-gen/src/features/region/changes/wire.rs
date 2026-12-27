//! [`ChunkChanges`] as bytes.

use alloc::vec::Vec;

use super::ChunkChanges;
use crate::features::region::StructureEntity;
use crate::features::registry::State;
use crate::wire::{Reader, Writer, place};

fn write_entity(to: &mut Writer, entity: &StructureEntity) {
    match entity {
        StructureEntity::ChestCart {
            at,
            loot_table,
            seed,
        } => {
            to.u8(0);
            to.pos(*at);
            to.str(loot_table);
            to.i64(*seed);
        }
        StructureEntity::ItemFrame {
            block,
            facing,
            item,
        } => {
            to.u8(1);
            to.pos(*block);
            to.u8(*facing);
            to.str(item);
        }
        StructureEntity::ArmorStand { block, nbt } => {
            to.u8(2);
            to.pos(*block);
            to.compound(nbt);
        }
        StructureEntity::EndCrystal { block, yaw } => {
            to.u8(3);
            to.pos(*block);
            to.u32(yaw.to_bits());
        }
        StructureEntity::Mob { block, nbt } => {
            to.u8(4);
            to.pos(*block);
            to.compound(nbt);
        }
    }
}

fn read_entity(from: &mut Reader<'_>) -> Option<StructureEntity> {
    let kind = from.u8()?;
    let block = from.pos()?;
    Some(match kind {
        0 => StructureEntity::ChestCart {
            at: block,
            loot_table: from.str()?.into(),
            seed: from.i64()?,
        },
        1 => StructureEntity::ItemFrame {
            block,
            facing: from.u8()?,
            item: from.str()?.into(),
        },
        2 => StructureEntity::ArmorStand {
            block,
            nbt: from.compound()?,
        },
        3 => StructureEntity::EndCrystal {
            block,
            yaw: f32::from_bits(from.u32()?),
        },
        4 => StructureEntity::Mob {
            block,
            nbt: from.compound()?,
        },
        _ => return None,
    })
}

/// The written states as runs: the blocks of a vein or a patch are next to each other and of
/// one state. A run is the gap after the one before, the place of its state in the palette
/// with a bit that says whether it is longer than one block, and then its length.
fn write_states(to: &mut Writer, states: &[(u32, State)]) {
    let follows = |a: &(u32, State), b: &(u32, State)| b.0 == a.0.wrapping_add(1) && b.1 == a.1;
    to.len(states.len());
    let palette = to.palette(states.iter().map(|&(_, state)| state));
    let mut next = 0;
    for run in states.chunk_by(follows) {
        let (at, state) = run[0];
        let long = u32::from(run.len() > 1);
        to.var(at.wrapping_sub(next));
        to.var(place(&palette, state) << 1 | long);
        if long == 1 {
            to.var(u32::try_from(run.len()).unwrap_or(u32::MAX));
        }
        next = at.wrapping_add(u32::try_from(run.len()).unwrap_or(u32::MAX));
    }
}

fn read_states(from: &mut Reader<'_>) -> Option<Vec<(u32, State)>> {
    let len = from.len()?;
    let palette = from.palette()?;
    let mut states = Vec::new();
    let mut next = 0_u32;
    while states.len() < len {
        let at = next.wrapping_add(from.var()?);
        let kind = from.var()?;
        let state = *palette.get(usize::try_from(kind >> 1).ok()?)?;
        let run = if kind & 1 == 1 { from.var()? } else { 1 };
        // Bytes that do not read must not fill the memory.
        if usize::try_from(run).ok()? > len - states.len() {
            return None;
        }
        states.extend((0..run).map(|i| (at.wrapping_add(i), state)));
        next = at.wrapping_add(run);
    }
    Some(states)
}

impl ChunkChanges {
    pub(crate) fn write(&self, to: &mut Writer) {
        // Every field is named, so that a new one cannot be forgotten.
        let Self {
            states,
            post_process,
            block_entities,
            notes,
            entities,
        } = self;
        write_states(to, states);
        to.list(post_process.iter(), |to, pos| to.pos(*pos));
        to.list(block_entities.iter(), |to, (pos, data)| {
            to.pos(*pos);
            to.u8(u8::from(data.is_some()));
            if let Some(data) = data {
                to.compound(data);
            }
        });
        to.list(notes.iter(), |to, (pos, [a, b])| {
            to.pos(*pos);
            to.i32(*a);
            to.i32(*b);
        });
        to.list(entities.iter(), write_entity);
    }

    pub(crate) fn read(from: &mut Reader<'_>) -> Option<Self> {
        Some(Self {
            states: read_states(from)?,
            post_process: from.list(Reader::pos)?,
            block_entities: from.list(|from| {
                let pos = from.pos()?;
                let data = if from.u8()? == 0 {
                    None
                } else {
                    Some(from.compound()?)
                };
                Some((pos, data))
            })?,
            notes: from.list(|from| Some((from.pos()?, [from.i32()?, from.i32()?])))?,
            entities: from.list(read_entity)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use orewyn::chunks::{Compound, Tag};

    use super::{StructureEntity, read_entity, read_states, write_entity, write_states};
    use crate::wire::{Reader, Writer};

    #[test]
    fn every_entity_reads_back_and_cut_bytes_do_not() {
        let nbt = Compound::from([("id".into(), Tag::String("minecraft:pig".into()))]);
        let block = [-1, 64, 300];
        let entities = [
            StructureEntity::ChestCart {
                at: block,
                loot_table: "minecraft:chests/abandoned_mineshaft".into(),
                seed: -7,
            },
            StructureEntity::ItemFrame {
                block,
                facing: 3,
                item: "minecraft:elytra".into(),
            },
            StructureEntity::ArmorStand {
                block,
                nbt: nbt.clone(),
            },
            StructureEntity::EndCrystal { block, yaw: 12.5 },
            StructureEntity::Mob { block, nbt },
        ];
        for entity in entities {
            let mut to = Writer::default();
            write_entity(&mut to, &entity);
            let bytes: Vec<u8> = to.0;
            assert_eq!(read_entity(&mut Reader(&bytes)), Some(entity));
            assert_eq!(read_entity(&mut Reader(&bytes[..bytes.len() - 1])), None);
        }
    }

    #[test]
    fn written_states_read_back_and_cut_bytes_do_not() {
        // A run, a gap, one state after another, and a run of one state across a gap.
        let states = vec![(3, 7), (4, 7), (5, 7), (9, 7), (10, 8), (400, 8), (401, 8)];
        let mut to = Writer::default();
        write_states(&mut to, &states);
        assert_eq!(read_states(&mut Reader(&to.0)), Some(states));
        assert_eq!(read_states(&mut Reader(&to.0[..to.0.len() - 1])), None);
    }
}
