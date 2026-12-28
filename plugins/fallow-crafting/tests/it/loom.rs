//! The loom and the cartography table. The harness's `ClickMenu` reaches plugin menus only,
//! so these hold the rules that the handlers answer with.

#![allow(clippy::unwrap_used, reason = "a test fails loudly")]

use fallow_crafting::{chart, weave};
use orewyn::blocks::Charted;
use orewyn::chunks::tag::{Compound, Tag};
use orewyn::items::Item;

fn layer(colour: &str, pattern: &str) -> Tag {
    Tag::Compound(Compound::from([
        ("color".into(), Tag::String(colour.into())),
        ("pattern".into(), Tag::String(pattern.into())),
    ]))
}

#[test]
fn a_banner_gets_the_chosen_pattern_in_the_colour_of_the_dye_up_to_six_layers() {
    let name = Tag::String("Flag".into());
    let mut banner = Item::new("white_banner").component("minecraft:custom_name", name.clone());
    let dye = Item::new("light_blue_dye");
    for _ in 0..6 {
        banner = weave(&[Some(banner), Some(dye.clone()), None], "minecraft:cross").unwrap();
    }
    let layers = Tag::List(vec![layer("light_blue", "minecraft:cross"); 6]);
    assert_eq!(banner.get("minecraft:banner_patterns"), Some(&layers));
    assert_eq!(banner.get("minecraft:custom_name"), Some(&name));
    let full = [Some(banner), Some(dye), None];
    assert_eq!(weave(&full, "minecraft:cross"), None);
}

#[test]
fn paper_scales_a_map_an_empty_map_copies_it_and_a_pane_locks_it() {
    let beside = |id| chart(&Item::new(id));
    assert_eq!(beside("paper"), Some(Charted::Scale));
    assert_eq!(beside("map"), Some(Charted::Copy));
    assert_eq!(beside("glass_pane"), Some(Charted::Lock));
    assert_eq!(beside("stick"), None);
}
