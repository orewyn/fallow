//! The biomes of a served chunk.

use alloc::sync::Arc;

use orewyn::chunks::{BiomeRegistry, BlockRegistry, Dimension, PalettedContainer, Strategy};

use super::super::convert;
use super::empty_in;
use crate::biome::ChunkBiomes;

#[test]
fn a_chunk_of_one_biome_gets_it_without_an_allocation() {
    let (blocks, registry) = (
        BlockRegistry::from_report("{}").unwrap(),
        BiomeRegistry::new(vec!["minecraft:desert".into(), "minecraft:plains".into()]),
    );
    let plains: Arc<str> = Arc::from("minecraft:plains");
    let biomes = ChunkBiomes::new((0, 0), (-64, 384), 0, |_, _, _| Arc::clone(&plains));
    let mut chunk = empty_in(Dimension::OVERWORLD, &blocks, &registry, 0, 0);
    let counted = allocation_counter::measure(|| {
        convert::biomes(&mut chunk, &biomes, &registry).unwrap();
    });
    assert_eq!(counted.count_total, 0);
    assert_eq!(chunk.biome(3, 70, 5), registry.id("minecraft:plains"));
}

/// The stored form is the one that writing every entry and packing gives.
#[test]
fn a_filled_section_is_the_one_that_was_written_and_packed() {
    let strategy = Strategy::Biomes { global_bits: 7 };
    let mut written = PalettedContainer::filled(strategy, 0);
    written.set_all(&vec![7; strategy.size()]);
    written.pack();
    let filled = PalettedContainer::filled(strategy, 7);
    assert_eq!(written, filled);
    assert_eq!(written.kind(), filled.kind());
}
