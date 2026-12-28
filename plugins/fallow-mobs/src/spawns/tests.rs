//! The lists against those of the vanilla data, which `cargo xtask check` extracts.

extern crate std;

use alloc::borrow::ToOwned as _;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use std::path::PathBuf;

use orewyn::chunks::mobs::{SpawnList, SpawnPlace};
use orewyn::chunks::spawning::Category;
use serde_json::Value;

use super::{EVERY_CATEGORY, spawn_lists};

/// A place, a category, and whether it holds within pieces only.
type Key = (String, &'static str, bool);
type Lists = BTreeMap<Key, Vec<(String, u64, u64, u64)>>;

fn ours(lists: &[SpawnList]) -> Lists {
    lists
        .iter()
        .map(|list| {
            let (place, within) = match &list.place {
                SpawnPlace::Biome(biome) => (format!("biome {biome}"), false),
                SpawnPlace::Structure { id, within_pieces } => (id.clone(), *within_pieces),
            };
            let mobs = list.mobs.iter().map(|m| {
                let (least, most) = m.group;
                (m.kind.clone(), m.weight.into(), least.into(), most.into())
            });
            ((place, list.category.name(), within), mobs.collect())
        })
        .collect()
}

fn entry(mob: &Value) -> (String, u64, u64, u64) {
    let count = &mob["count"];
    let of = |key: &str| count.as_u64().or_else(|| count[key].as_u64()).unwrap_or(0);
    let kind = mob["type"].as_str().unwrap_or_default();
    (
        kind.trim_start_matches("minecraft:").to_owned(),
        mob["weight"].as_u64().unwrap_or(0),
        of("min_inclusive"),
        of("max_inclusive"),
    )
}

/// Each JSON file of one worldgen folder, by its name.
fn files(folder: &str) -> Vec<(String, Value)> {
    let versions = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/vanilla");
    let version = std::fs::read_dir(versions)
        .into_iter()
        .flatten()
        .flatten()
        .find(|e| e.path().is_dir());
    let Some(version) = version else {
        return Vec::new();
    };
    let folder = version.path().join("data/minecraft/worldgen").join(folder);
    let read = |path: PathBuf| {
        let name = path.file_stem()?.to_str()?.to_owned();
        Some((
            name,
            serde_json::from_slice(&std::fs::read(path).ok()?).ok()?,
        ))
    };
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    entries.filter_map(|e| read(e.path())).collect()
}

/// The monsters of a biome that lists the ocelot: the ocelot, and the share of the others
/// under no type.
fn ocelots(mobs: &[Value]) -> Option<Vec<(String, u64, u64, u64)>> {
    let ocelot = mobs.iter().map(entry).find(|m| m.0 == "ocelot")?;
    let others = mobs.iter().map(|m| entry(m).1).sum::<u64>() - ocelot.1;
    Some([ocelot, (String::new(), others, 1, 1)].into())
}

/// The lists of the data: every one of a biome but the monsters, of those the ocelot alone,
/// and of a structure every category, its monsters emptied.
fn vanilla() -> Lists {
    let mut lists = Lists::new();
    for (biome, json) in files("biome") {
        let spawns = &json["attributes"]["minecraft:gameplay/natural_mob_spawns"]["argument"];
        for category in EVERY_CATEGORY {
            let mobs = spawns["spawns_by_category"][category.name()].as_array();
            let Some(mobs) = mobs.filter(|m| !m.is_empty()) else {
                continue;
            };
            let listed = if category == Category::Monster {
                ocelots(mobs)
            } else {
                Some(mobs.iter().map(entry).collect())
            };
            if let Some(listed) = listed {
                let key = (format!("biome minecraft:{biome}"), category.name(), false);
                lists.insert(key, listed);
            }
        }
    }
    for (structure, json) in files("structure") {
        for category in EVERY_CATEGORY {
            let over = &json["spawn_overrides"][category.name()];
            let Some(mobs) = over["spawns"].as_array() else {
                continue;
            };
            let within = over["bounding_box"] == "piece";
            let key = (format!("minecraft:{structure}"), category.name(), within);
            let kept = mobs.iter().filter(|_| category != Category::Monster);
            lists.insert(key, kept.map(entry).collect());
        }
    }
    lists
}

#[test]
fn the_lists_are_those_of_vanilla_without_the_monsters() {
    let vanilla = vanilla();
    assert!(!vanilla.is_empty(), "there is no data/vanilla");
    let ours = ours(&spawn_lists());
    let keys = vanilla.keys().chain(ours.keys());
    let differ: Vec<_> = keys
        .filter(|key| vanilla.get(*key) != ours.get(*key))
        .map(|key| (key, vanilla.get(key), ours.get(key)))
        .collect();
    assert!(differ.is_empty(), "key, vanilla, ours: {differ:#?}");
}
