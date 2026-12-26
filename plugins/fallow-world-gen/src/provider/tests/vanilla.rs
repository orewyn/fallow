//! Every block of the served chunks is that of the vanilla server, when vanilla decorates its
//! chunks in the order in which the plugin serves them. `reference/record-chunks.sh` records them.

use alloc::vec::Vec;

use orewyn::chunks::provider::{WorldCtx, WorldGenerator};
use orewyn::chunks::{BlockRegistry, Chunk, Dimension, Preset, Status};

use super::super::order::TURNS;
use super::reference::state_id;
use super::{empty_in, setup_stem};
use crate::stem::Stem;

/// One chunk of a recording: its position, lowest block and blocks in y, z, x order.
struct Recorded {
    pos: (i32, i32),
    min_y: i32,
    blocks: Vec<u32>,
}

fn number<T: core::str::FromStr>(word: Option<&str>) -> T
where
    T::Err: core::fmt::Debug,
{
    word.expect("a number").parse().expect("a number")
}

/// The seed and the chunks of a recording, with states as the IDs of `registry`.
fn parse(text: &str, registry: &BlockRegistry) -> (i64, Vec<Recorded>) {
    let (mut seed, mut chunks, mut states) = (0, Vec::new(), Vec::new());
    let mut pos = ((0, 0), 0);
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let (kind, rest) = line.split_once(' ').expect("a kind");
        match kind {
            "seed" => seed = number(Some(rest)),
            "turns" => {
                let turns: Vec<u8> = rest.split(',').map(|t| number(Some(t))).collect();
                assert_eq!(
                    turns, TURNS,
                    "the order changed: run reference/record-chunks.sh"
                );
            }
            "chunk" => {
                let mut words = rest.split(' ');
                pos = (
                    (number(words.next()), number(words.next())),
                    number(words.next()),
                );
                states.clear();
            }
            "state" => states.push(state_id(registry, rest)),
            "runs" => {
                let blocks = rest.split(' ').flat_map(|run| {
                    let (count, state) = run.split_once('*').expect("count*state");
                    let state: usize = number(Some(state));
                    core::iter::repeat_n(states[state], number(Some(count)))
                });
                chunks.push(Recorded {
                    pos: pos.0,
                    min_y: pos.1,
                    blocks: blocks.collect(),
                });
            }
            other => panic!("unknown line: {other}"),
        }
    }
    (seed, chunks)
}

/// The blocks of `chunk` that are not those of `recorded`, described for a failure.
fn differences(chunk: &Chunk, recorded: &Recorded, registry: &BlockRegistry) -> Vec<String> {
    let (x0, z0) = (recorded.pos.0 * 16, recorded.pos.1 * 16);
    let positions = (recorded.min_y..).flat_map(|y| (0..256).map(move |i| (i % 16, y, i / 16)));
    positions
        .zip(&recorded.blocks)
        .filter_map(|((x, y, z), want)| {
            let (x, z) = (x0 + x, z0 + z);
            let got = chunk.block(x, y, z);
            (got != Some(*want)).then(|| {
                let name = |id| registry.block_name(id).unwrap_or("?");
                let got = got.map_or("nothing", name);
                format!("{x} {y} {z}: {got}, vanilla has {}", name(*want))
            })
        })
        .collect()
}

/// Serves every chunk of `text` from the generator of `stem` and compares all of its blocks.
fn check(stem: Stem, dimension: Dimension, text: &str) {
    let (g, blocks, biomes) = setup_stem(stem);
    let (seed, chunks) = parse(text, &blocks);
    assert!(!chunks.is_empty(), "an empty recording");
    let world = WorldCtx {
        world: "minecraft:overworld".into(),
        seed,
        structures: true,
        dimension: "minecraft:overworld".into(),
        preset: Preset::Normal,
    };
    let height = usize::try_from(dimension.height).expect("height");
    let mut differ = Vec::new();
    for recorded in chunks {
        assert_eq!(recorded.blocks.len(), height * 256, "a whole chunk");
        let (x, z) = recorded.pos;
        let empty = empty_in(dimension, &blocks, &biomes, x, z);
        let chunk = g
            .generate(&world, empty, Status::Features, &[])
            .expect("chunk");
        differ.extend(differences(&chunk, &recorded, &blocks));
    }
    assert!(
        differ.is_empty(),
        "{} blocks differ from vanilla, the first: {:#?}",
        differ.len(),
        &differ[..differ.len().min(20)]
    );
}

#[test]
fn overworld_chunks_are_those_of_vanilla() {
    let text = include_str!("../../../reference/vanilla/chunks_overworld.txt");
    check(Stem::OVERWORLD, Dimension::OVERWORLD, text);
}

#[test]
fn chunks_with_trees_across_borders_are_those_of_vanilla() {
    let text = include_str!("../../../reference/vanilla/chunks_forest.txt");
    check(Stem::OVERWORLD, Dimension::OVERWORLD, text);
}

#[test]
fn nether_chunks_are_those_of_vanilla() {
    let text = include_str!("../../../reference/vanilla/chunks_nether.txt");
    check(Stem::NETHER, Dimension::NETHER, text);
}

#[test]
fn end_chunks_are_those_of_vanilla() {
    let text = include_str!("../../../reference/vanilla/chunks_end.txt");
    check(Stem::END, Dimension::END, text);
}
