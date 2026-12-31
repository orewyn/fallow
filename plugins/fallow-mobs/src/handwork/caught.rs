//! A fish, an axolotl or a tadpole in its bucket, with what the bucket keeps of it.

use alloc::format;

use orewyn::Uuid;
use orewyn::nbt_data::{Compound, Tag};
use orewyn::prelude::*;

use super::{Asked, WATER_BUCKET};
use crate::behaviour::DYES;

/// The keys that the data of a bucket keeps under their own names.
const KEPT: [&str; 9] = [
    "NoAI",
    "Silent",
    "NoGravity",
    "Glowing",
    "Invulnerable",
    "Health",
    "Age",
    "AgeLocked",
    "HuntingCooldown",
];
/// The colours of an axolotl, by their numbers.
const AXOLOTLS: [&str; 5] = ["lucy", "wild", "gold", "cyan", "blue"];
/// The patterns of a tropical fish, with their numbers.
const PATTERNS: [(&str, i32); 12] = [
    ("kob", 0),
    ("sunstreak", 0x100),
    ("snooper", 0x200),
    ("dasher", 0x300),
    ("brinely", 0x400),
    ("spotty", 0x500),
    ("flopper", 1),
    ("stripey", 0x101),
    ("glitter", 0x201),
    ("blockfish", 0x301),
    ("betty", 0x401),
    ("clayfish", 0x501),
];

/// Takes the mob of `data` into the water bucket in the hand.
///
/// `ponytail:` vanilla's advancements by their names, as no plugin raises `filled_bucket`.
/// Upgrade path: a call of Orewyn for it.
pub(super) fn catch(
    ctx: &mut Ctx,
    asked: &Asked,
    kind: &str,
    data: &Compound,
) -> Result<(), Error> {
    let (sound, advancement) = match kind {
        "axolotl" => ("axolotl", "axolotl_in_a_bucket"),
        "tadpole" => ("tadpole", "tadpole_in_a_bucket"),
        _ => ("fish", "tactical_fishing"),
    };
    let sound = Sound::new(&format!("item.bucket.fill_{sound}")).category(SoundCategory::Neutral);
    fallow_nearby::hear(ctx, asked.world, asked.feet, &sound)?;
    ctx.remove_any(Uuid(asked.mob))?;
    let name = format!("{kind}_bucket");
    asked
        .hand
        .fill(ctx, WATER_BUCKET, bucket_of(kind, &name, data))?;
    let advancement = format!("minecraft:husbandry/{advancement}");
    ctx.grant_criterion(asked.hand.player, &advancement, &name)
}

fn number(data: &Compound, key: &str) -> i32 {
    match data.get(key) {
        Some(Tag::Int(n)) => *n,
        _ => 0,
    }
}

/// The bucket `item` with the mob of `data` in it.
fn bucket_of(kind: &str, item: &str, data: &Compound) -> Item {
    let mut bucket = Item::new(item);
    if let Some(name) = data.get("CustomName") {
        bucket = bucket.component("minecraft:custom_name", name.clone());
    }
    let kept: Compound = KEPT
        .iter()
        .filter_map(|&key| Some((key.into(), data.get(key)?.clone())))
        .collect();
    if !kept.is_empty() {
        bucket = bucket.component("minecraft:bucket_entity_data", Tag::Compound(kept));
    }
    let text = |value: &str| Tag::String(String::from(value));
    let variant = number(data, "Variant");
    match kind {
        "axolotl" => {
            let colour = usize::try_from(variant).ok().and_then(|n| AXOLOTLS.get(n));
            match colour {
                Some(colour) => bucket.component("minecraft:axolotl/variant", text(colour)),
                None => bucket,
            }
        }
        "salmon" => match data.get("type") {
            Some(size) => bucket.component("minecraft:salmon/size", size.clone()),
            None => bucket,
        },
        "tropical_fish" => {
            let pattern = PATTERNS.iter().find(|p| p.1 == variant & 0xffff);
            let dye = |shift: i32| {
                let n = usize::try_from((variant >> shift) & 0xff).ok();
                text(n.and_then(|n| DYES.get(n)).copied().unwrap_or("white"))
            };
            bucket
                .component(
                    "minecraft:tropical_fish/pattern",
                    text(pattern.map_or("kob", |p| p.0)),
                )
                .component("minecraft:tropical_fish/base_color", dye(16))
                .component("minecraft:tropical_fish/pattern_color", dye(24))
        }
        _ => bucket,
    }
}
