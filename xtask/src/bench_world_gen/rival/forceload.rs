//! Vanilla generates what `/forceload` holds loaded, and is asked until it has.

use std::thread;
use std::time::Duration;

use anyhow::Result;

use super::Process;

/// The most chunks on a side that one `/forceload` takes.
const SIDE: u32 = 16;
/// The chunks asked about at once.
const BATCH: usize = 256;

/// Generates the square and returns its chunk count.
pub(super) fn generate(server: &mut Process, size: u32) -> Result<u64> {
    for command in squares(size) {
        server.command(&command)?;
    }
    let mut pending: Vec<(u32, u32)> = (0..size)
        .flat_map(|x| (0..size).map(move |z| (x, z)))
        .collect();
    while !pending.is_empty() {
        let batch: Vec<_> = pending.drain(..pending.len().min(BATCH)).collect();
        for (x, z) in &batch {
            server.command(&format!("execute if loaded {} 0 {}", x * 16, z * 16))?;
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
    Ok(u64::from(size) * u64::from(size))
}

/// The commands that force the square to load.
fn squares(size: u32) -> Vec<String> {
    let starts = || (0..size).step_by(SIDE as usize);
    starts()
        .flat_map(|x| starts().map(move |z| (x, z)))
        .map(|(x, z)| {
            let end = |from: u32| (from + SIDE).min(size) * 16 - 1;
            format!("forceload add {} {} {} {}", x * 16, z * 16, end(x), end(z))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::squares;

    #[test]
    fn the_squares_cover_the_area_and_no_more() {
        assert_eq!(squares(2), ["forceload add 0 0 31 31"]);
        let big = squares(18);
        assert_eq!(big.len(), 4);
        assert_eq!(
            big.last().map(String::as_str),
            Some("forceload add 256 256 287 287")
        );
    }
}
