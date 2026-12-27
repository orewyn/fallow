//! The search over made-up chunks.

use super::*;

const STONE: Cell = Cell {
    air: false,
    full: true,
    end_stone: true,
};

/// Runs the search over an End that holds `blocks` and nothing else.
fn run(origin: [i32; 3], blocks: &[([i32; 3], Cell)]) -> Exit {
    let mut chunks = Chunks::new();
    loop {
        match search(&chunks, origin) {
            Ok(exit) => return exit,
            Err(Missing(at)) => {
                let mut chunk = Chunk::new();
                for &(pos, cell) in blocks {
                    if [pos[0] >> 4, pos[2] >> 4] == at {
                        chunk.set(pos, cell);
                    }
                }
                chunks.insert(at, chunk);
            }
        }
    }
}

#[test]
fn an_island_is_made_where_nothing_is() {
    // East: 1024 blocks and then 16 chunks more, which are all empty.
    let exit = run([96, 75, 0], &[]);
    assert!(exit.island.contains(&[1280, 75, 0]), "{exit:?}");
    assert!(exit.island.iter().all(|&[_, y, _]| y <= 75), "{exit:?}");
    let [x, y, z] = exit.gateway;
    // The first highest block in vanilla's order, ten blocks up.
    let first = exit.island.iter().filter(|p| p[1] == 75).min();
    assert_eq!(first, Some(&[x, y - ABOVE, z]));
}

#[test]
fn ground_at_the_outer_islands_is_used() {
    // North: inward until a chunk is empty, then out to the next one with blocks.
    let exit = run([0, 75, -96], &[([0, 60, -1100], STONE)]);
    assert_eq!(exit.island, Vec::<[i32; 3]>::new());
    assert_eq!(exit.gateway, [0, 70, -1100]);
}

#[test]
fn the_gateway_stands_above_the_highest_block_near_the_nearest_stone() {
    let pillar = Cell {
        air: false,
        full: true,
        end_stone: false,
    };
    let exit = run(
        [96, 75, 0],
        &[([1282, 60, 0], STONE), ([1290, 80, 5], pillar)],
    );
    assert_eq!(exit.gateway, [1290, 90, 5]);
}
