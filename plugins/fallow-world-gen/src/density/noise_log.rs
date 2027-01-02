//! Which noise volumes this thread sampled, so that a test can hold that none is sampled
//! twice.

use core::cell::RefCell;

use super::node::{Id, NoiseRef};
use crate::volume::Volume;

/// The noise, its scales, its shifts and the volume.
type Sample = (usize, [u64; 2], [Option<Id>; 3], Volume);

std::thread_local! {
    static SAMPLED: RefCell<Vec<Sample>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn record(
    noise: &NoiseRef,
    (xz, y): (f64, f64),
    shifts: [Option<Id>; 3],
    volume: &Volume,
) {
    let noise = core::ptr::from_ref(&*noise.0).addr();
    let sample = (noise, [xz.to_bits(), y.to_bits()], shifts, *volume);
    SAMPLED.with_borrow_mut(|sampled| sampled.push(sample));
}

/// The volumes of the noises sampled since the last call.
pub(crate) fn take_volumes() -> Vec<Volume> {
    SAMPLED.take().into_iter().map(|sample| sample.3).collect()
}

/// How many noise volumes were sampled since the last call, and how many of them were the
/// same as one before.
pub(crate) fn take() -> (usize, usize) {
    let mut sampled = SAMPLED.take();
    let all = sampled.len();
    sampled.sort_unstable();
    sampled.dedup();
    (all, all - sampled.len())
}
