//! What the containers of a case hold, read from the saved world.

use anyhow::Result;

use super::play::{Pos, world};
use super::region::{Defaults, World};
use super::server::Server;

/// A stack in a container: its position, slot, item and count.
pub(super) type Held = (Pos, i64, String, i64);

/// What the containers of a case hold in the saved world.
pub(super) fn held(
    server: &mut Server,
    defaults: &Defaults,
    containers: &[Pos],
) -> Result<Vec<Held>> {
    let mut saved = World::new(server.saved()?, defaults);
    let mut held = Vec::new();
    for &at in containers {
        for (slot, item, count) in saved.items(world(at))? {
            held.push((at, slot, item, count));
        }
    }
    Ok(held)
}
