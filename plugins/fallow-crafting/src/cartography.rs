//! What a cartography table does with a map, as in vanilla.

use orewyn::blocks::Charted;
use orewyn::items::Item;

/// What a cartography table does with the map of its first slot and the item `beside` it, as
/// a `#[orewyn::chart]` handler answers it: paper scales the map, an empty map copies it and
/// a glass pane locks it. The instance refuses a map that cannot change.
#[must_use]
pub fn chart(beside: &Item) -> Option<Charted> {
    match beside.id() {
        "minecraft:paper" => Some(Charted::Scale),
        "minecraft:map" => Some(Charted::Copy),
        "minecraft:glass_pane" => Some(Charted::Lock),
        _ => None,
    }
}
