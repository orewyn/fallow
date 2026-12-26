//! [`ChunkChanges`] as bytes.

use super::ChunkChanges;
use crate::features::region::StructureEntity;
use crate::wire::{Reader, Writer};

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
        to.list(states.iter(), |to, &(at, state)| {
            to.u32(at);
            to.u32(state);
        });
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
            states: from.list(|from| Some((from.u32()?, from.u32()?)))?,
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

    use super::{StructureEntity, read_entity, write_entity};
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
}
