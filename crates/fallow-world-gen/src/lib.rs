//! The library of the part `fallow-world-gen`: the vanilla terrain, biomes, carvers, features
//! and structures of the overworld, the Nether and the End. What differs between dimensions is
//! a [`stem::Stem`]; the rest comes from the vanilla data.
//!
//! It exports no plugin, so any plugin can link it. The plugins `fallow:overworld`,
//! `fallow:nether` and `fallow:end` are in `plugins/fallow-world-gen`.
//!
//! Every number it computes must match the Java server bit for bit, so the maths follows
//! Java's rules: wrapping integer arithmetic, no fused multiply-add, and fdlibm functions
//! where Java uses `StrictMath`.
//!
//! ```
//! use fallow_world_gen::stem::Stem;
//!
//! assert_eq!(Stem::OVERWORLD.id, "vanilla:overworld");
//! ```
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]
#![cfg_attr(
    not(target_arch = "wasm32"),
    allow(
        unused_imports,
        reason = "natively the floats of `std` are there, and `math::Float` brings nothing"
    )
)]
#![cfg_attr(
    test,
    allow(
        redundant_imports,
        reason = "the tests have the prelude of `std`, which the library names from `alloc`"
    )
)]
#![allow(
    clippy::many_single_char_names,
    clippy::excessive_precision,
    clippy::float_cmp,
    reason = "Java narrows and widens numbers silently and compares floats exactly, and vanilla's \
              output depends on that, so these casts are the behaviour we copy. Ported routines \
              keep the names and constants of their Java or C source for a line by line comparison"
)]

#[macro_use]
extern crate alloc;

pub mod biome;
pub mod blending;
pub mod carver;
pub mod contract;
pub mod data;
pub mod density;
pub mod end;
pub mod features;
pub mod fs;
pub mod math;
pub mod noise;
pub mod provider;
pub mod random;
mod shared;
pub mod spawn;
pub mod state;
pub mod stem;
pub mod structure;
mod sync;
pub mod terrain;
pub mod volume;
