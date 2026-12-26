//! A [`PackedChunk`] as bytes. Blocks go as runs of one state, in a few bytes each: the
//! smaller a chunk is, the more of them the shared cache holds.

use alloc::sync::Arc;
use alloc::vec::Vec;

use super::PackedChunk;
use crate::biome::ChunkBiomes;
use crate::cache::Shareable;
use crate::features::region::section::{SECTION, Section};
use crate::wire::{Reader, Writer};

fn write_section(to: &mut Writer, section: &Section) {
    let mut states = [0; SECTION];
    section.unpack_into(&mut states);
    to.runs(&states);
}

fn read_section(from: &mut Reader<'_>) -> Option<Section> {
    let mut states = [0; SECTION];
    from.runs(&mut states)?;
    Some(Section::pack(&states))
}

impl Shareable for PackedChunk {
    fn to_bytes(&self) -> Vec<u8> {
        // Every field is named, so that a new one cannot be forgotten.
        let Self {
            sections,
            biomes,
            post_process,
            block_entities,
            worldgen_heights,
        } = self;
        let mut to = Writer::default();
        to.list(sections.iter(), write_section);
        biomes.write(&mut to);
        to.list(post_process.iter(), |to, pos| to.pos(*pos));
        to.list(block_entities.iter(), |to, (pos, data)| {
            to.pos(*pos);
            to.compound(data);
        });
        for heights in worldgen_heights {
            to.u8(u8::from(heights.is_some()));
            to.list(
                heights.iter().flatten().copied().collect::<Vec<_>>().iter(),
                |to, h| {
                    to.i32(i32::from(*h));
                },
            );
        }
        to.0
    }

    fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let mut from = Reader(bytes);
        let sections = from.list(read_section)?;
        let biomes = Arc::new(ChunkBiomes::read(&mut from)?);
        let post_process = from.list(Reader::pos)?;
        let block_entities = from.list(|from| Some((from.pos()?, from.compound()?)))?;
        let mut heights = || {
            let there = from.u8()? != 0;
            let all: Vec<i16> = from.list(|from| i16::try_from(from.i32()?).ok())?;
            Some(there.then_some(all))
        };
        let worldgen_heights = [heights()?, heights()?];
        Some(Self {
            sections,
            biomes,
            post_process,
            block_entities,
            worldgen_heights,
        })
    }
}
