//! Every block of the served chunks is that of the vanilla server, when vanilla decorates its
//! chunks in the order in which an instance decorates chunks asked for together.
//! `reference/record-chunks.sh` records them.

use alloc::vec::Vec;

use orewyn::chunks::provider::WorldCtx;
use orewyn::chunks::{BlockRegistry, Chunk, Preset};

use super::super::Served;
use super::setup_stem;
use crate::fs::PathBuf;
use crate::stem::Stem;

mod difference;

use difference::{Difference, between_sources, over_bubbles};

fn state_id(blocks: &BlockRegistry, text: &str) -> u32 {
    let (name, props) = text
        .split_once('[')
        .map_or((text, ""), |(n, p)| (n, p.trim_end_matches(']')));
    let default = blocks.state_id(name, &[]).unwrap();
    let mut wanted: Vec<(&str, &str)> =
        props.split(',').filter_map(|p| p.split_once('=')).collect();
    if wanted.is_empty() {
        return default;
    }
    for (k, v) in blocks.state(default).unwrap().pairs() {
        if !wanted.iter().any(|(wk, _)| *wk == k) {
            wanted.push((k, v));
        }
    }
    blocks.state_id(name, &wanted).unwrap()
}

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

/// The blocks of `chunk` that are not those of `recorded`.
fn differences(chunk: &Chunk, recorded: &Recorded, registry: &BlockRegistry) -> Vec<Difference> {
    let (x0, z0) = (recorded.pos.0 * 16, recorded.pos.1 * 16);
    let positions = (recorded.min_y..).flat_map(|y| (0..256).map(move |i| (i % 16, y, i / 16)));
    positions
        .zip(&recorded.blocks)
        .enumerate()
        .filter_map(|(index, ((x, y, z), want))| {
            let (x, z) = (x0 + x, z0 + z);
            let got = chunk.block(x, y, z);
            (got != Some(*want)).then(|| {
                let name = |id| {
                    let name = registry.block_name(id).unwrap_or("?");
                    let pairs = registry.state(id).map(|state| {
                        state
                            .pairs()
                            .map(|(k, v)| format!("{k}={v}"))
                            .collect::<Vec<_>>()
                    });
                    format!("{name}[{}]", pairs.unwrap_or_default().join(","))
                };
                Difference {
                    at: (x, y, z),
                    got: got.map_or_else(|| String::from("nothing"), name),
                    want: name(*want),
                    between_sources: between_sources(&recorded.blocks, index, registry),
                    // The block below, 256 places back, was between sources as well.
                    on_washed: index
                        .checked_sub(256)
                        .is_some_and(|below| between_sources(&recorded.blocks, below, registry)),
                    over_bubbles: over_bubbles(&recorded.blocks, index, registry),
                }
            })
        })
        .collect()
}

/// Serves the chunks of `text` from the generator of `stem` for a world of `preset`, as one
/// request for all of them, and gives the blocks that differ.
fn compare(stem: Stem, preset: Preset, text: &str) -> Vec<Difference> {
    let (g, blocks, _) = setup_stem(stem);
    let (seed, chunks) = parse(text, &blocks);
    assert!(!chunks.is_empty(), "an empty recording");
    let world = WorldCtx {
        world: "minecraft:overworld".into(),
        seed,
        structures: true,
        dimension: "minecraft:overworld".into(),
        preset,
    };
    let height = usize::try_from(stem.dimension.height).expect("height");
    let wanted: Vec<(i32, i32)> = chunks.iter().map(|c| c.pos).collect();
    let served = Served::new(&g, &world).serve(&wanted).expect("chunks");
    let mut differ = Vec::new();
    for (chunk, recorded) in served.iter().zip(&chunks) {
        assert_eq!(recorded.blocks.len(), height * 256, "a whole chunk");
        differ.extend(differences(chunk, recorded, &blocks));
    }
    differ
}

fn check(stem: Stem, preset: Preset, text: &str) {
    assert_none(&compare(stem, preset, text));
}

fn assert_none(differ: &[Difference]) {
    assert!(
        differ.is_empty(),
        "{} blocks differ from vanilla, the first: {:#?}",
        differ.len(),
        &differ[..differ.len().min(20)]
    );
}

#[test]
fn overworld_chunks_are_those_of_vanilla() {
    let text = include_str!("../../../tests/recordings/chunks_overworld.txt");
    check(Stem::OVERWORLD, Preset::Normal, text);
}

#[test]
fn chunks_with_trees_across_borders_are_those_of_vanilla() {
    let text = include_str!("../../../tests/recordings/chunks_forest.txt");
    check(Stem::OVERWORLD, Preset::Normal, text);
}

#[test]
fn icebergs_with_a_hollow_are_those_of_vanilla() {
    let text = include_str!("../../../tests/recordings/chunks_icebergs.txt");
    check(Stem::OVERWORLD, Preset::Normal, text);
}

#[test]
fn a_lake_above_the_land_keeps_its_cave_air() {
    let text = include_str!("../../../tests/recordings/chunks_lake.txt");
    check(Stem::OVERWORLD, Preset::Normal, text);
}

#[test]
fn nether_chunks_are_those_of_vanilla() {
    let text = include_str!("../../../tests/recordings/chunks_nether.txt");
    check(Stem::NETHER, Preset::Normal, text);
}

#[test]
fn end_chunks_are_those_of_vanilla() {
    let text = include_str!("../../../tests/recordings/chunks_end.txt");
    check(Stem::END, Preset::Normal, text);
}

#[test]
fn chunks_of_the_end_s_main_island_are_those_of_vanilla() {
    let text = include_str!("../../../tests/recordings/chunks_end_island.txt");
    check(Stem::END, Preset::Normal, text);
}

#[test]
fn large_biomes_chunks_are_those_of_vanilla() {
    let text = include_str!("../../../tests/recordings/chunks_large_biomes.txt");
    check(Stem::OVERWORLD, Preset::LargeBiomes, text);
}

#[test]
fn amplified_chunks_are_those_of_vanilla() {
    let text = include_str!("../../../tests/recordings/chunks_amplified.txt");
    // This land holds water over magma, which vanilla has turned into bubble columns since.
    let mut differ = compare(Stem::OVERWORLD, Preset::Amplified, text);
    differ.retain(|difference| !difference.by_fluid_ticks());
    assert_none(&differ);
}

#[test]
fn single_biome_surface_chunks_are_those_of_vanilla() {
    let text = include_str!("../../../tests/recordings/chunks_single_biome_surface.txt");
    let preset = Preset::SingleBiome("minecraft:plains".into());
    check(Stem::OVERWORLD, preset, text);
}

#[test]
#[ignore = "reads what `reference/record-chunks.sh structures` or `area` wrote to $FALLOW_RECORDINGS"]
fn recorded_structures_are_those_of_vanilla() {
    let folder = std::env::var("FALLOW_RECORDINGS").expect("FALLOW_RECORDINGS");
    let folder = PathBuf::from(folder);
    let mut differ = Vec::new();
    for file in crate::fs::read_dir(&folder).expect("the folder") {
        let name = String::from(file.name());
        let stem = match name.split('_').nth(1) {
            Some("overworld") => Stem::OVERWORLD,
            Some("nether") => Stem::NETHER,
            Some("end") => Stem::END,
            _ => continue,
        };
        let text = crate::fs::read_to_string(folder.join(&name)).expect("a recording");
        let mut found = compare(stem, Preset::Normal, &text);
        found.retain(|difference| !difference.by_fluid_ticks());
        std::println!("{name}: {} blocks differ {:#?}", found.len(), &*found);
        differ.extend((!found.is_empty()).then(|| name.clone()));
    }
    assert!(differ.is_empty(), "differ from vanilla: {differ:?}");
}
