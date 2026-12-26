//! What a player sees of the plugin's overworld is what the vanilla server has there, when it
//! decorates its chunks in the order in which the plugin serves them
//! (`reference/record-chunks.sh`). The unit tests compare every block of those chunks; this
//! one reads, through the running plugin, whole columns at and away from chunk borders.

#![allow(clippy::expect_used, reason = "a broken recording fails the test")]

use std::collections::BTreeMap;

use orewyn::test::prelude::*;

/// Vanilla's chunks -2 to 1 on both axes, around the spawn point.
const RECORDED: &str = include_str!("../../reference/vanilla/chunks_overworld.txt");
const SEED: i64 = 4242;
/// The step at which the chunks around the spawn point are there.
const LOADED: u64 = 600;
/// Both sides of the chunk borders at -16, 0 and 16, on each axis.
const BORDERS: [i32; 6] = [-17, -16, -1, 0, 15, 16];
/// Columns away from the borders; (31, 30) crosses a mineshaft.
const INSIDE: [(i32, i32); 5] = [(7, 9), (-13, 4), (21, -18), (-24, -27), (31, 30)];
const HEIGHTS: core::ops::Range<i32> = -64..128;

/// The recorded states of each chunk, in y, z, x order from y -64.
fn recorded() -> BTreeMap<(i32, i32), Vec<&'static str>> {
    let mut chunks = BTreeMap::new();
    let (mut pos, mut states) = ((0, 0), Vec::new());
    for line in RECORDED.lines() {
        let Some((kind, rest)) = line.split_once(' ') else {
            continue;
        };
        match kind {
            "chunk" => {
                let mut words = rest.split(' ').map(|w| w.parse().expect("a number"));
                pos = (words.next().expect("x"), words.next().expect("z"));
                states.clear();
            }
            "state" => states.push(rest),
            "runs" => {
                let blocks = rest.split(' ').flat_map(|run| {
                    let (count, state) = run.split_once('*').expect("count*state");
                    let state: usize = state.parse().expect("a state");
                    std::iter::repeat_n(states[state], count.parse().expect("a count"))
                });
                chunks.insert(pos, blocks.collect());
            }
            _ => {}
        }
    }
    chunks
}

fn columns() -> impl Iterator<Item = (i32, i32)> {
    BORDERS
        .into_iter()
        .flat_map(|x| BORDERS.into_iter().map(move |z| (x, z)))
        .chain(INSIDE)
}

/// What vanilla has at the observed positions, as the harness writes blocks, sorted.
fn expected() -> Vec<String> {
    let chunks = recorded();
    let mut lines: Vec<String> = columns()
        .flat_map(|(x, z)| HEIGHTS.map(move |y| (x, y, z)))
        .map(|(x, y, z)| {
            let chunk = &chunks[&(x.div_euclid(16), z.div_euclid(16))];
            let index = (y + 64) * 256 + z.rem_euclid(16) * 16 + x.rem_euclid(16);
            let state = chunk[usize::try_from(index).expect("in the chunk")];
            format!("{x},{y},{z} {state}")
        })
        .collect();
    lines.sort();
    lines
}

// ponytail: 600 steps, so that the first chunks of a debug build are there.
#[test]
fn the_overworld_of_the_plugin_is_that_of_vanilla() {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .worlds(["a"])
        .generated_world("a", "fallow:world-gen", SEED)
        .player("alice")
        .steps(LOADED + 2);
    for (x, z) in columns() {
        for y in HEIGHTS {
            scenario = scenario.observe_block(LOADED, "alice", x, y, z);
        }
    }
    scenario.assert(|view| {
        let mut seen: Vec<String> = view
            .blocks("alice")
            .into_iter()
            .map(str::to_owned)
            .collect();
        seen.sort();
        let want = expected();
        assert_eq!(seen.len(), want.len());
        let differ: Vec<_> = seen.iter().zip(&want).filter(|(s, w)| s != w).collect();
        assert!(
            differ.is_empty(),
            "{} blocks differ (seen, vanilla): {:#?}",
            differ.len(),
            &differ[..differ.len().min(20)]
        );
    });
}
