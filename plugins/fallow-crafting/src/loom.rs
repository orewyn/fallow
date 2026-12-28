//! What a loom weaves, as in vanilla.

use alloc::vec::Vec;

use orewyn::chunks::tag::{Compound, Tag};
use orewyn::items::Item;

const PATTERNS: &str = "minecraft:banner_patterns";
/// The most layers that a banner takes.
const LAYERS: usize = 6;

/// What a loom makes of its banner, dye and pattern item with the chosen `pattern`, as a
/// `#[orewyn::weave]` handler answers it: the banner with one more layer in the colour of
/// the dye. `None` without a banner and a dye, and for a banner with six layers.
///
/// ```
/// use orewyn::items::Item;
///
/// let items = [Some(Item::new("white_banner")), Some(Item::new("red_dye")), None];
/// let banner = fallow_crafting::weave(&items, "minecraft:cross").expect("woven");
/// assert!(banner.get("minecraft:banner_patterns").is_some());
/// ```
#[must_use]
pub fn weave(items: &[Option<Item>; 3], pattern: &str) -> Option<Item> {
    let [Some(banner), Some(dye), _] = items else {
        return None;
    };
    // A plugin can name an item without `minecraft:`.
    let name = dye
        .id()
        .strip_prefix("minecraft:")
        .unwrap_or_else(|| dye.id());
    let colour = name.strip_suffix("_dye")?;
    let mut layers = match banner.get(PATTERNS) {
        Some(Tag::List(layers)) => layers.clone(),
        _ => Vec::new(),
    };
    if layers.len() >= LAYERS {
        return None;
    }
    let layer = Compound::from([
        ("color".into(), Tag::String(colour.into())),
        ("pattern".into(), Tag::String(pattern.into())),
    ]);
    layers.push(Tag::Compound(layer));
    Some(banner.clone().component(PATTERNS, Tag::List(layers)))
}
