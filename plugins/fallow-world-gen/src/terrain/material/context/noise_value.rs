//! The value of one noise at the context position, shared by the conditions that read it:
//! many rules compare one noise with thresholds of their own.

use alloc::sync::Arc;

use super::{LazyXz, LazyY, MaterialContext};
use crate::noise::{Noise, NoiseStack};
use crate::sync::Mutex;

/// A noise sampled at the column, or at the block when it is three-dimensional.
pub(in crate::terrain::material) struct NoiseValue {
    noise: Arc<NoiseStack>,
    is_3d: bool,
    cache: Mutex<(LazyXz<f64>, LazyY<f64>)>,
}

impl core::fmt::Debug for NoiseValue {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("NoiseValue").finish_non_exhaustive()
    }
}

impl NoiseValue {
    /// The value at the position of `ctx`, computed once for each column or block.
    pub(in crate::terrain::material) fn get(&self, ctx: &MaterialContext) -> f64 {
        let (x, z) = (f64::from(ctx.block_x()), f64::from(ctx.block_z()));
        let mut cache = self.cache.lock();
        let (column, block) = &mut *cache;
        if self.is_3d {
            let y = f64::from(ctx.block_y());
            block.get(ctx, || f64::from(self.noise.get3(x, y, z)))
        } else {
            column.get(ctx, || f64::from(self.noise.get3(x, 0.0, z)))
        }
    }
}

impl MaterialContext {
    /// The shared value of `noise`; conditions ask for it when they compile.
    pub(in crate::terrain::material) fn noise_value(
        &mut self,
        noise: &Arc<NoiseStack>,
        is_3d: bool,
    ) -> Arc<NoiseValue> {
        let same = |v: &&Arc<NoiseValue>| Arc::ptr_eq(&v.noise, noise) && v.is_3d == is_3d;
        if let Some(value) = self.noise_values.iter().find(same) {
            return Arc::clone(value);
        }
        let value = Arc::new(NoiseValue {
            noise: Arc::clone(noise),
            is_3d,
            cache: Mutex::new((LazyXz::new(), LazyY::new())),
        });
        self.noise_values.push(Arc::clone(&value));
        value
    }
}
