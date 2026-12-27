//! The samples of the preliminary surface level that a generator keeps, so that the chunks
//! whose aquifers and surface rules read a point compute it once between them.
//!
//! The volume path and the point path can round differently, so each has its own map.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::density::Sampler;
use crate::sync::RefCell;
use crate::terrain::Bound;
use crate::volume::Volume;

/// Points kept before a map starts again. A chunk next to made ones adds 44.
// ponytail: a map that is cleared when it is full. Upgrade path: least recently used eviction.
const KEPT: usize = 16_384;

/// Samples of one function over layers at Y 0, by block X and Z.
///
/// They are the values of the volume path, which for the preliminary surface level do not
/// depend on the shape of the volume. A function with an `upscale` in it would.
#[derive(Default)]
pub struct SurfaceLevels {
    points: RefCell<BTreeMap<(i32, i32), f32>>,
    /// The values of the point path, which the aquifer asks for centres around a chunk.
    /// Neighbouring chunks have the same centres.
    values: RefCell<BTreeMap<(i32, i32), f32>>,
    /// The points that were sampled and not found.
    #[cfg(test)]
    pub(crate) computed: core::sync::atomic::AtomicUsize,
}

impl SurfaceLevels {
    /// `sampler.sample_value(x, 0, z)`, computed once while it is kept.
    pub(crate) fn value(&self, sampler: &Sampler, x: i32, z: i32) -> f32 {
        if let Some(level) = self.values.borrow().get(&(x, z)) {
            return *level;
        }
        let level = sampler.sample_value(x, 0, z);
        #[cfg(test)]
        self.computed
            .fetch_add(1, core::sync::atomic::Ordering::Relaxed);
        let mut values = self.values.borrow_mut();
        if values.len() >= KEPT {
            values.clear();
        }
        values.insert((x, z), level);
        level
    }

    /// `sampler.sample_volume(volume)`, with the kept points taken from the map. A volume
    /// that is not one layer at Y 0 is sampled whole.
    pub(crate) fn sample(&self, sampler: &Sampler, volume: &Volume) -> Vec<f32> {
        if volume.size_y != 1 || volume.min_y != 0 {
            return Bound::sample_volume(sampler, volume);
        }
        let mut points = self.points.borrow_mut();
        if points.len() + volume.size() > KEPT {
            points.clear();
        }
        let mut out = vec![0.0; volume.size()];
        for x in 0..volume.size_x {
            let bx = volume.block_x(x);
            let mut z = 0;
            while z < volume.size_z {
                if let Some(level) = points.get(&(bx, volume.block_z(z))) {
                    out[volume.index(x, 0, z)] = *level;
                    z += 1;
                    continue;
                }
                // The run of points that are not kept is sampled as one volume.
                let end = (z + 1..volume.size_z)
                    .find(|&z| points.contains_key(&(bx, volume.block_z(z))))
                    .unwrap_or(volume.size_z);
                let run = Volume {
                    size_x: 1,
                    size_z: end - z,
                    min_x: bx,
                    min_z: volume.block_z(z),
                    ..*volume
                };
                let levels = Bound::sample_volume(sampler, &run);
                #[cfg(test)]
                self.computed
                    .fetch_add(levels.len(), core::sync::atomic::Ordering::Relaxed);
                for (z, level) in (z..end).zip(levels) {
                    points.insert((bx, volume.block_z(z)), level);
                    out[volume.index(x, 0, z)] = level;
                }
                z = end;
            }
        }
        out
    }
}
