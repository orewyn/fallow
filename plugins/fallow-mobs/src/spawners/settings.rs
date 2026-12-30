//! What the block entity of a spawner says, under vanilla's keys and with its defaults.

use alloc::vec::Vec;

use orewyn::nbt::{self, Compound, Tag};
use orewyn::random::Random;

/// The settings of one spawner.
pub(super) struct Settings {
    /// The ticks until it spawns; -1 draws a new delay at once.
    pub(super) delay: i64,
    pub(super) min_delay: i64,
    pub(super) max_delay: i64,
    /// The mobs that it tries to spawn at once.
    pub(super) count: i64,
    /// The mobs of the type near it at which it waits.
    pub(super) max_nearby: i64,
    /// The distance to a player within which it works.
    pub(super) player_range: i64,
    /// The distance from it within which its mobs appear.
    pub(super) range: i64,
    /// What it spawns next.
    pub(super) next: Option<Entry>,
    /// What it draws the next from, with their weights.
    potentials: Vec<(u64, Entry)>,
}

/// What one spawn makes: vanilla's `SpawnData`.
pub(super) struct Entry {
    /// The whole `SpawnData`, as bytes, to write it back.
    data: Vec<u8>,
    /// The `entity` of it.
    entity: Option<Compound>,
    /// The block light and the sky light of `custom_spawn_rules`.
    pub(super) light: Option<[(u8, u8); 2]>,
}

impl Settings {
    pub(super) fn read(bytes: &[u8]) -> Self {
        let c = nbt::read_unnamed(bytes).unwrap_or_default();
        let number = |name: &str, default: i64| c.get(name).and_then(Tag::int).unwrap_or(default);
        let potentials = match c.get("SpawnPotentials") {
            Some(Tag::List(list)) => list.iter().filter_map(potential).collect(),
            _ => Vec::new(),
        };
        Self {
            delay: number("Delay", 20),
            min_delay: number("MinSpawnDelay", 200),
            max_delay: number("MaxSpawnDelay", 800),
            count: number("SpawnCount", 4),
            max_nearby: number("MaxNearbyEntities", 6),
            player_range: number("RequiredPlayerRange", 16),
            range: number("SpawnRange", 4),
            next: c.get("SpawnData").and_then(compound).map(Entry::read),
            potentials,
        }
    }

    /// One of the potentials, by their weights.
    pub(super) fn drawn(&self, random: &mut Random) -> Option<&Entry> {
        let weights = self.potentials.iter().map(|p| p.0);
        let total = weights.fold(0, u64::saturating_add);
        let mut roll = (total > 0).then(|| random.below(total))?;
        self.potentials.iter().find_map(|(weight, entry)| {
            let found = roll < *weight;
            roll = roll.saturating_sub(*weight);
            found.then_some(entry)
        })
    }
}

fn potential(tag: &Tag) -> Option<(u64, Entry)> {
    let data = compound(tag.get("data")?)?;
    let weight = tag.get("weight").and_then(Tag::int).unwrap_or(1);
    Some((u64::try_from(weight).ok()?, Entry::read(data)))
}

fn compound(tag: &Tag) -> Option<&Compound> {
    match tag {
        Tag::Compound(entries) => Some(entries),
        _ => None,
    }
}

impl Entry {
    fn read(data: &Compound) -> Self {
        let rules = data.get("custom_spawn_rules").and_then(compound);
        Self {
            data: nbt::write_unnamed(data),
            entity: data.get("entity").and_then(compound).map(|entity| {
                let copy = nbt::write_unnamed(entity);
                nbt::read_unnamed(&copy).unwrap_or_default()
            }),
            light: rules.map(|r| ["block_light_limit", "sky_light_limit"].map(|k| limit(r, k))),
        }
    }

    /// The vanilla type that it names, without `minecraft:`.
    pub(super) fn kind(&self) -> Option<&str> {
        let Some(Tag::String(id)) = self.entity.as_ref()?.get("id") else {
            return None;
        };
        match id.split_once(':') {
            Some((namespace, path)) => (namespace == "minecraft").then_some(path),
            None => Some(id),
        }
    }

    /// The entity NBT, where it holds more than the type.
    pub(super) fn entity(&self) -> Option<&Compound> {
        let entity = self.entity.as_ref()?;
        entity.keys().any(|k| k != "id").then_some(entity)
    }

    /// The `SpawnData` to save.
    pub(super) fn data(&self) -> Compound {
        nbt::read_unnamed(&self.data).unwrap_or_default()
    }
}

/// A light limit: an inclusive range, a list of two levels, or one level. A limit that is not
/// there allows any light.
fn limit(rules: &Compound, name: &str) -> (u8, u8) {
    let level = |tag: Option<&Tag>, or: u8| {
        let level = tag.and_then(Tag::int).and_then(|v| u8::try_from(v).ok());
        level.unwrap_or(or)
    };
    match rules.get(name) {
        Some(Tag::List(list)) => (level(list.first(), 0), level(list.get(1), 15)),
        Some(range @ Tag::Compound(_)) => (
            level(range.get("min_inclusive"), 0),
            level(range.get("max_inclusive"), 15),
        ),
        one => (level(one, 0), level(one, 15)),
    }
}
