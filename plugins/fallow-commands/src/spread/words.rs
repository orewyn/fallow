//! Vanilla's messages of `/spreadplayers`.

use alloc::format;

use orewyn::prelude::*;

use super::SpreadRequest;

/// How Java writes a float.
fn java(value: f64) -> String {
    #[allow(clippy::cast_possible_truncation, reason = "vanilla reads floats")]
    let value = value as f32;
    if libm::fabsf(value - libm::truncf(value)) > 0.0 {
        format!("{value}")
    } else {
        format!("{value:.1}")
    }
}

const fn noun(request: &SpreadRequest) -> &'static str {
    if request.teams {
        "team(s)"
    } else {
        "entity/entities"
    }
}

pub(super) fn success(request: &SpreadRequest, count: u32, average: f64) -> Text {
    let [x, z] = request.center.map(java);
    let what = noun(request);
    text!(
        "Spread {count} {what} around {x}, {z} with an average distance of {average:.2} block(s) apart"
    )
}

/// The positions could not be spread. `closest` is the smallest distance of the last pass.
pub(super) fn failure(request: &SpreadRequest, count: usize, closest: f64) -> Error {
    let [x, z] = request.center.map(java);
    let what = noun(request);
    Error::from(format!(
        "Could not spread {count} {what} around {x}, {z} (too many entities for space - try using spread of at most {closest:.2})"
    ))
}
