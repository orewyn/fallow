//! Vanilla generates what `/forceload` holds loaded, and is asked until it has.

use std::thread;
use std::time::Duration;

use anyhow::Result;

use super::{Process, Square};

/// The most chunks on a side that one `/forceload` takes.
const SIDE: u32 = 16;
/// The chunks asked about at once.
const BATCH: usize = 256;

/// Generates the square and returns its chunk count.
pub(super) fn generate(server: &mut Process, square: Square) -> Result<u64> {
    let dimension = square.dimension.id();
    for command in squares(square) {
        server.command(&command)?;
    }
    let across = square.from..square.from + square.size;
    let mut pending: Vec<(u32, u32)> = across
        .clone()
        .flat_map(|x| across.clone().map(move |z| (x, z)))
        .collect();
    while !pending.is_empty() {
        let batch: Vec<_> = pending.drain(..pending.len().min(BATCH)).collect();
        for (x, z) in &batch {
            let (x, z) = (x * 16, z * 16);
            server.command(&format!("execute in {dimension} if loaded {x} 0 {z}"))?;
        }
        let mut missing = Vec::new();
        for chunk in batch {
            let answer = server.wait_for_any(&["Test passed", "Test failed"])?;
            if answer.contains("Test failed") {
                missing.push(chunk);
            }
        }
        if !missing.is_empty() {
            thread::sleep(Duration::from_millis(500));
            pending.splice(0..0, missing);
        }
    }
    Ok(square.chunks())
}

/// The commands that force the square to load.
fn squares(square: Square) -> Vec<String> {
    let Square {
        dimension,
        from,
        size,
    } = square;
    let starts = || (from..from + size).step_by(SIDE as usize);
    starts()
        .flat_map(|x| starts().map(move |z| (x, z)))
        .map(|(x, z)| {
            let end = |start: u32| (start + SIDE).min(from + size) * 16 - 1;
            let corners = format!("{} {} {} {}", x * 16, z * 16, end(x), end(z));
            format!("execute in {} run forceload add {corners}", dimension.id())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::super::square::Dimension;
    use super::{Square, squares};

    #[test]
    fn the_squares_cover_the_area_and_no_more() {
        let square = |dimension, from, size| Square {
            dimension,
            from,
            size,
        };
        assert_eq!(
            squares(square(Dimension::Overworld, 0, 2)),
            ["execute in minecraft:overworld run forceload add 0 0 31 31"]
        );
        let big = squares(square(Dimension::End, 100, 18));
        assert_eq!(big.len(), 4);
        assert_eq!(
            big.last().map(String::as_str),
            Some("execute in minecraft:the_end run forceload add 1856 1856 1887 1887")
        );
    }
}
