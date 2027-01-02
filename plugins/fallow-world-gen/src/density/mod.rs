//! Density functions: a JSON tree of operators that turns a block position into a number.
//!
//! Each function becomes a [`Sampler`] with a point path
//! (`sample_value`) and a volume path (`sample_volume`). Functions compiled together
//! ([`compile_all`]) are one flat array of operators that both paths evaluate with caches.
//! Vanilla's optimisations that depend on value ranges (such as dropping a `clamp` that
//! cannot clamp) give the same values, so they are left out.

mod blend;
mod bounds;
mod bounds_boxes;
mod bounds_ops;
#[cfg(test)]
mod bounds_tests;
mod cell_eval;
mod cell_interpolate;
mod cell_volume;
mod cells;
#[cfg(test)]
mod cells_tests;
mod compile;
mod compile_more;
mod compile_ops;
mod end;
mod gradient;
mod graph;
mod interval;
mod java_float;
mod misc;
mod node;
#[cfg(test)]
pub(crate) mod noise_log;
mod ops;
mod point;
mod row_span;
mod sampled;
mod sampler;
mod spline;
mod upscale;
mod upscale_fill;
mod upscale_grid;
mod volume_eval;

#[cfg(test)]
mod graph_tests;
#[cfg(test)]
mod rows_tests;
#[cfg(test)]
mod test_data;
pub use bounds::Bounds;
pub(crate) use cells::Addition;
pub use cells::{CellDensity, Density};
pub use compile::{compile, compile_all};
pub(crate) use sampled::Sampled;
pub use sampler::{Sampler, Session};
#[cfg(test)]
pub(crate) use test_data::vanilla_dir;
