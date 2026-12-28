//! Drying out, of a mob of the water that is on land.

/// Counts a tick out of water. Returns whether it is hurt for it now: from `air` ticks and
/// `past` more on, and every `past` ticks then.
pub(crate) const fn dries(dry: &mut u32, wet: bool, air: u32, past: u32) -> bool {
    if wet {
        *dry = 0;
        return false;
    }
    *dry += 1;
    if *dry < air + past {
        return false;
    }
    *dry = air;
    true
}
