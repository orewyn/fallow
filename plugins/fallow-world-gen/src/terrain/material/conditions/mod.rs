//! The material conditions of the surface rules.

mod basic;
mod gradient;
mod height;
mod noise_threshold;
mod stone_depth;

pub use basic::{AbovePreliminarySurface, Biome, Hole, Not, Steep, Temperature};
pub use gradient::VerticalGradient;
pub use height::{Water, YAbove};
pub use noise_threshold::NoiseThreshold;
pub use stone_depth::StoneDepth;
