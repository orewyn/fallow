//! The part `fallow-fishing`: the plugin `fallow:fishing` and the rules of bites and catches,
//! as vanilla's `FishingHook` has them.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it. The rules make no host call: the
//! caller says what surrounds its line and shows what the [`Sign`]s say.
//! [`examples/fishing`](https://github.com/orewyn/fallow/tree/main/examples/fishing)
//! is a plugin that uses it.
//!
//! ```
//! use fallow_fishing::{Line, Sign, Surroundings};
//! use orewyn::random::Random;
//!
//! let mut random = Random::seeded(1, 2, 3);
//! let mut line = Line::new(0);
//! let pool = Surroundings { in_water: true, rain: false, sky: true };
//! // Once each tick, until a fish bites.
//! while !matches!(line.tick(pool, || true, &mut random), Sign::Bite) {}
//! assert!(line.is_biting() && line.is_open_water());
//! ```
#![no_std]
#![forbid(unsafe_code)]

#[cfg(not(feature = "library"))]
mod plugin;

mod bite;
mod catch;
mod water;

pub use bite::{Line, Sign, Surroundings};
pub use catch::{counts_as_fish, experience, velocity};
pub use water::{Spot, is_open_water};
