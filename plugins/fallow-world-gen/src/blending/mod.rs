//! Blending new terrain with the chunks of an older version, as vanilla's `Blender` does: the
//! old surface heights pull the terrain's offset, old solid and air pull the final density,
//! old biomes reach a little into new chunks, and carvers keep away from old blocks
//! ([ADR i0422](https://github.com/orewyn/orewyn/blob/main/docs/adr/i0422-blending-with-old-chunks.md)).

mod blender;
mod carve;
mod data;
mod ground;
mod kept;
mod old;
mod order;
mod reader;

use crate::sync::Mutex;
use alloc::sync::Arc;

pub use blender::Blender;
pub use old::OldTerrain;

/// The blender of the chunk that is being made. The blend functions of the density graph read
/// it, so that the graph stays one for every chunk. A plugin instance has one thread.
static CURRENT: Mutex<Option<Arc<Blender>>> = Mutex::new(None);

/// The blender that [`with`] set on this thread.
#[must_use]
pub fn current() -> Option<Arc<Blender>> {
    CURRENT.lock().clone()
}

/// Runs `f` with `blender` as [`current`], and puts back the one before, also on a panic.
pub fn with<T>(blender: Option<Arc<Blender>>, f: impl FnOnce() -> T) -> T {
    struct Restore(Option<Arc<Blender>>);
    impl Drop for Restore {
        fn drop(&mut self) {
            *CURRENT.lock() = self.0.take();
        }
    }
    let _restore = Restore(core::mem::replace(&mut *CURRENT.lock(), blender));
    f()
}
