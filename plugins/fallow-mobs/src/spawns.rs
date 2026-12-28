//! Which animals appear by themselves, where: vanilla's lists of its biomes and structures.
//! `orewyn` reads them in a world whose mobs are `fallow:mobs`, and no other list counts there.
//!
//! The order of the mobs in a list is vanilla's, so that a seed picks the same mob.
//!
//! A monster that the part does not run, such as a skeleton, appears and stands still.
//!
//! `ponytail:` a biome of a data pack has no list, as the tables name vanilla's biomes. Upgrade
//! path: read the lists from the data with `host:vanilla-data/read`.

use alloc::format;
use alloc::vec::Vec;

use orewyn::chunks::mobs::{ListedMob, SpawnList, SpawnPlace};
use orewyn::chunks::spawning::Category;

mod creatures;
mod far;
mod monsters;
mod others;

#[cfg(test)]
mod tests;

/// A mob of a list: its type, its weight, and the least and most that appear together.
type Listed = (&'static str, u32, u32, u32);

/// One list, and the biomes that have it. Its mobs are the parts one after another.
type Row = (
    Category,
    &'static [&'static [Listed]],
    &'static [&'static str],
);

/// The structures that replace the lists of their biomes with none: its name, whether that
/// holds within its pieces only, and the categories that it empties.
const EMPTIED: [(&str, bool, &[Category]); 3] = [
    ("ancient_city", false, &EVERY_CATEGORY),
    (
        "monument",
        false,
        &[Category::Axolotls, Category::UndergroundWaterCreature],
    ),
    ("trial_chambers", true, &EVERY_CATEGORY),
];

const EVERY_CATEGORY: [Category; 7] = [
    Category::Monster,
    Category::Creature,
    Category::Ambient,
    Category::Axolotls,
    Category::UndergroundWaterCreature,
    Category::WaterCreature,
    Category::WaterAmbient,
];

fn listed(&(kind, weight, least, most): &Listed) -> ListedMob {
    ListedMob {
        kind: kind.into(),
        weight,
        group: (least, most),
    }
}

/// What `fallow:mobs` answers for `spawns`, for a plugin that wants to change it.
#[must_use]
pub fn spawn_lists() -> Vec<SpawnList> {
    let rows = creatures::ROWS
        .iter()
        .chain(others::ROWS)
        .chain(monsters::ROWS)
        .chain(far::ROWS);
    let of_biomes = rows.flat_map(|(category, parts, biomes)| {
        biomes.iter().map(|biome| SpawnList {
            place: SpawnPlace::Biome(format!("minecraft:{biome}")),
            category: *category,
            mobs: parts.iter().copied().flatten().map(listed).collect(),
        })
    });
    let structure = |name: &str, within_pieces, category, mobs| SpawnList {
        place: SpawnPlace::Structure {
            id: format!("minecraft:{name}"),
            within_pieces,
        },
        category,
        mobs,
    };
    let emptied = EMPTIED.iter().flat_map(|&(name, within, categories)| {
        categories
            .iter()
            .map(move |&category| structure(name, within, category, Vec::new()))
    });
    let monsters = far::STRUCTURES.iter().map(|&(name, within, mobs)| {
        let mobs = mobs.iter().map(listed).collect();
        structure(name, within, Category::Monster, mobs)
    });
    let cats = [listed(&("cat", 1, 1, 1))].into();
    of_biomes
        .chain(emptied)
        .chain(monsters)
        .chain([structure("swamp_hut", true, Category::Creature, cats)])
        .collect()
}
