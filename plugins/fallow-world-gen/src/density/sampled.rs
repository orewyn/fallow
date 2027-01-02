//! The buffers that evaluators hand on to each other.

use alloc::collections::BTreeMap;
use alloc::sync::Arc;
use alloc::vec::Vec;

use super::node::{Id, NoiseRef};
use super::volume_eval::Values;
use crate::noise::Noise;
use crate::volume::Volume;

/// A noise without shifts over some columns: which noise, its scales, and the volume
/// with the rows left out, but for their place between the steps.
type NoiseKey = (usize, [u64; 2], Volume);

/// The buffers that were computed, which a next evaluator starts from. A blender of a
/// chunk changes them, so they must not outlive the chunk.
#[derive(Debug, Default)]
pub(crate) struct Sampled {
    /// Of the nodes of one graph.
    pub(super) nodes: BTreeMap<(Id, Volume), Values>,
    /// Of noises, which mean the same in every graph of a world: the rows sampled so far.
    noises: BTreeMap<NoiseKey, (Volume, Values)>,
}

impl Sampled {
    /// Gives the noises of `from` to these, for an evaluator of another graph.
    pub(crate) fn take_noises(&mut self, from: &mut Self) {
        self.noises.append(&mut from.noises);
    }

    /// A noise without shifts over `volume`. Only the rows that were not asked for before
    /// are sampled: the batch path gives a row the same values whichever rows are with it.
    pub(super) fn noise(
        &mut self,
        noise: &NoiseRef,
        scales: (f64, f64),
        volume: &Volume,
    ) -> Values {
        let columns = Volume {
            size_y: 0,
            min_y: volume.min_y.rem_euclid(volume.step_y.max(1)),
            ..*volume
        };
        let key = (
            Arc::as_ptr(&noise.0).addr(),
            [scales.0.to_bits(), scales.1.to_bits()],
            columns,
        );
        let sample = |rows: &Volume| sample(noise, scales, rows);
        let (rows, values) = match self.noises.remove(&key) {
            None => (*volume, sample(volume)),
            Some(had) => widen(had, volume, sample),
        };
        let part = cut(&rows, &values, volume);
        self.noises.insert(key, (rows, values));
        part
    }
}

fn sample(noise: &NoiseRef, (xz_scale, y_scale): (f64, f64), volume: &Volume) -> Values {
    #[cfg(test)]
    super::noise_log::record(noise, (xz_scale, y_scale), [None; 3], volume);
    let mut out = vec![0.0; volume.size()];
    noise
        .0
        .add_to_volume(&mut out, volume, xz_scale, y_scale, 1.0);
    out.into()
}

/// The first row of `of` and the row after its last, counted in steps from `origin`.
fn ends(of: &Volume, origin: i32) -> (i32, i32) {
    let first = (of.min_y - origin) / of.step_y.max(1);
    (first, first + crate::math::java::count(of.size_y))
}

/// The rows of `had` and of `wanted`, and those between them.
fn widen(
    (rows, values): (Volume, Values),
    wanted: &Volume,
    sample: impl Fn(&Volume) -> Values,
) -> (Volume, Values) {
    let (low, high) = ends(&rows, rows.min_y);
    let (first, end) = ends(wanted, rows.min_y);
    if first >= low && end <= high {
        return (rows, values);
    }
    let part = |from: i32, to: i32| Volume {
        min_y: rows.min_y + from * rows.step_y,
        size_y: crate::math::java::index((to - from).max(0)),
        ..rows
    };
    let all = part(first.min(low), end.max(high));
    let (below, above) = (part(first.min(low), low), part(high, end.max(high)));
    let sampled = |v: &Volume| {
        if v.size_y == 0 {
            Arc::from([])
        } else {
            sample(v)
        }
    };
    let pieces = [
        (sampled(&below), below.size_y),
        (values, rows.size_y),
        (sampled(&above), above.size_y),
    ];
    let mut out = Vec::with_capacity(all.size());
    for column in 0..all.size_x * all.size_z {
        for (piece, len) in &pieces {
            out.extend_from_slice(&piece[column * len..(column + 1) * len]);
        }
    }
    (all, out.into())
}

/// The values over `wanted`, whose rows are all among `rows`.
fn cut(rows: &Volume, values: &Values, wanted: &Volume) -> Values {
    if rows == wanted {
        return Arc::clone(values);
    }
    let (first, _) = ends(wanted, rows.min_y);
    let first = crate::math::java::index(first);
    values
        .chunks_exact(rows.size_y)
        .flat_map(|column| &column[first..first + wanted.size_y])
        .copied()
        .collect()
}
