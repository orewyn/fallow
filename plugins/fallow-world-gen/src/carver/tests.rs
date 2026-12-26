//! The mask that carvers write into.

use super::{CarverOutput, CarvingMask};

#[test]
fn a_span_sets_the_same_bits_as_its_blocks() {
    let (mut spans, mut blocks) = (CarvingMask::new(-63, 312), CarvingMask::new(-63, 312));
    for (x, z, low, high) in [(0, 0, -63, -63), (3, 7, -10, 200), (15, 15, 249, 312)] {
        spans.carve_span(x, z, low, high);
        for y in low..=high {
            blocks.carve(x, y, z);
        }
    }
    assert_eq!(spans.count(), blocks.count());
    for y in -63..=312 {
        for (x, z) in [(0, 0), (0, 1), (3, 7), (15, 15)] {
            assert_eq!(spans.is_carved(x, y, z), blocks.is_carved(x, y, z));
        }
    }
}
