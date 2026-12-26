//! `noise_threshold`: a noise value inside a range.

use alloc::boxed::Box;
use alloc::sync::Arc;

use crate::noise::NoiseStack;
use crate::terrain::material::context::NoiseValue;
use crate::terrain::material::{ConditionEvaluator, MaterialCondition, MaterialContext};

/// `noise_threshold`.
pub struct NoiseThreshold {
    /// The noise.
    pub noise: Arc<NoiseStack>,
    /// The lowest value that counts.
    pub min_threshold: f64,
    /// The highest value that counts.
    pub max_threshold: f64,
    /// Whether the noise is sampled at the block's Y, or at 0.
    pub is_3d: bool,
}

impl MaterialCondition for NoiseThreshold {
    fn compile(&self, ctx: &mut MaterialContext) -> Box<dyn ConditionEvaluator> {
        Box::new(Eval {
            value: ctx.noise_value(&self.noise, self.is_3d),
            min: self.min_threshold,
            max: self.max_threshold,
        })
    }
}

struct Eval {
    value: Arc<NoiseValue>,
    min: f64,
    max: f64,
}

impl ConditionEvaluator for Eval {
    fn test(&mut self, ctx: &MaterialContext) -> bool {
        let value = self.value.get(ctx);
        value >= self.min && value <= self.max
    }
}
