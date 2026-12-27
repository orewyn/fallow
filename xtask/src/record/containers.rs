//! What the containers of a case hold, read from the saved world.

use anyhow::Result;
use serde_json::Value;

use super::play::{Pos, world};
use super::region::{Defaults, World};
use super::server::Server;

/// A stack in a container: its position, slot, item and count.
pub(super) type Held = (Pos, i64, String, i64);

/// The positions of the list `key` of a case, which it may leave out.
pub(super) fn optional_positions(case: &Value, key: &str) -> Result<Vec<Pos>> {
    let Some(list) = case.get(key) else {
        return Ok(Vec::new());
    };
    Ok(serde_json::from_value(list.clone())?)
}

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
