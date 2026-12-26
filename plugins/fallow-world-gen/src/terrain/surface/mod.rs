//! The surface step: the material system (surface depth, clay bands) and the extensions
//! (eroded badlands pillars, frozen ocean icebergs).

mod extensions;
mod system;

pub use extensions::{BlockColumn, SurfaceExtensions};
pub use system::MaterialSystem;
