//! A table of 65,536 floats, as vanilla uses them.

use crate::math::java;
use crate::sync::OnceLock;
use alloc::boxed::Box;

use super::fdlibm_sin;

/// The table's scale: `65536 / (2 pi)`.
const SCALE: f64 = 10_430.378_350_470_453;

fn table() -> &'static [f32] {
    static TABLE: OnceLock<Box<[f32]>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = vec![0.0_f32; 65536].into_boxed_slice();
        for (i, entry) in table.iter_mut().enumerate() {
            *entry = java::d2f(fdlibm_sin::sin(f64::from(java::count(i)) / SCALE));
        }
        // Vanilla pins the four quadrant points exactly.
        table[0] = 0.0;
        table[16384] = 1.0;
        table[32768] = 0.0;
        table[49152] = -1.0;
        table
    })
}

/// The table entry at the scaled angle `at`.
fn entry(at: f64) -> f32 {
    table()[java::index(java::l2i(java::d2l(at) & 65535))]
}

/// The sine of the angle of table index `i`.
#[must_use]
pub fn sin(i: f64) -> f32 {
    if i >= 0.0 {
        entry(i * SCALE + 0.5)
    } else {
        -entry(-i * SCALE + 0.5)
    }
}

/// The cosine of the angle of table index `i`.
#[must_use]
pub fn cos(i: f64) -> f32 {
    entry(i.abs() * SCALE + 16384.0 + 0.5)
}
