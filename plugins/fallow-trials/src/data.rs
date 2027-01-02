//! What a trial spawner keeps: vanilla's keys in the block entity, and under
//! `fallow:mobs` the numbers of the mobs that the plugin spawned.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use fallow_nbt::{from_json, to_json};
use orewyn::nbt::{Compound, Tag};
use serde_json::Value;

/// A mob of the fight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mob {
    /// The plugin's number for it.
    pub number: u32,
    /// The tick it appeared in.
    pub spawned_at: u64,
}

/// The item that hovers over an ominous fight, in vanilla's
/// `ominous_item_spawner`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Falling {
    /// The plugin's number for the spawner entity.
    pub number: u32,
    /// The tick the item drops in.
    pub drops_at: u64,
    /// The seed of the loot roll, which gives the same item again.
    pub seed: u64,
    /// Where it hovers.
    pub at: [f64; 3],
}

/// The state of one trial spawner.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Spawner {
    /// The players of the fight, by UUID, each owed a reward.
    pub players: Vec<u128>,
    /// The mobs that are alive.
    pub mobs: Vec<Mob>,
    /// When the rest ends. In an ominous fight: when the next item drops.
    pub cooldown_ends_at: u64,
    /// The earliest tick for the next mob.
    pub next_mob_spawns_at: u64,
    /// The mobs spawned in this fight.
    pub total_mobs_spawned: u64,
    /// The `data` of the spawn potential that comes next.
    pub spawn_data: Option<Value>,
    /// The loot table that this reward comes from.
    pub ejecting_loot_table: Option<String>,
    /// The item that has not dropped yet.
    pub falling: Option<Falling>,
}

/// The keys of the block entity that [`Spawner::write`] owns.
const KEYS: [&str; 9] = [
    "registered_players",
    "cooldown_ends_at",
    "next_mob_spawns_at",
    "total_mobs_spawned",
    "spawn_data",
    "ejecting_loot_table",
    "current_mobs",
    "fallow:mobs",
    "fallow:falling",
];

impl Spawner {
    /// Reads the state of a block entity. What it lacks is at its start.
    #[must_use]
    pub fn read(entity: &Compound) -> Self {
        let get = |key: &str| entity.get(key);
        let time = |key: &str| {
            let v = get(key).and_then(Tag::int).unwrap_or(0);
            u64::try_from(v).unwrap_or(0)
        };
        let players = match get("registered_players") {
            Some(Tag::List(list)) => list.iter().filter_map(uuid_of).collect(),
            _ => Vec::new(),
        };
        let mobs = match get("fallow:mobs") {
            Some(Tag::IntArray(numbers)) => numbers.iter().map(|&n| saved_mob(n)).collect(),
            _ => Vec::new(),
        };
        Self {
            players,
            mobs,
            cooldown_ends_at: time("cooldown_ends_at"),
            next_mob_spawns_at: time("next_mob_spawns_at"),
            total_mobs_spawned: time("total_mobs_spawned"),
            spawn_data: get("spawn_data").map(to_json),
            ejecting_loot_table: match get("ejecting_loot_table") {
                Some(Tag::String(table)) => Some(table.clone()),
                _ => None,
            },
            falling: get("fallow:falling").and_then(falling_of),
        }
    }

    /// Puts the state into a block entity and keeps its other keys.
    pub fn write(&self, entity: &mut Compound) {
        entity.retain(|name, _| !KEYS.contains(&name.as_str()));
        let long = |v: u64| Tag::Long(i64::try_from(v).unwrap_or(i64::MAX));
        let mut put = |key: &str, tag: Tag| {
            entity.insert(key.to_string(), tag);
        };
        let players = self.players.iter().map(|&u| uuid_tag(u)).collect();
        put("registered_players", Tag::List(players));
        put("cooldown_ends_at", long(self.cooldown_ends_at));
        put("next_mob_spawns_at", long(self.next_mob_spawns_at));
        let total = i32::try_from(self.total_mobs_spawned).unwrap_or(i32::MAX);
        put("total_mobs_spawned", Tag::Int(total));
        if let Some(data) = self.spawn_data.as_ref().and_then(from_json) {
            put("spawn_data", data);
        }
        if let Some(table) = &self.ejecting_loot_table {
            put("ejecting_loot_table", Tag::String(table.clone()));
        }
        let numbers = self
            .mobs
            .iter()
            .map(|m| i32::from_le_bytes(m.number.to_le_bytes()));
        put("fallow:mobs", Tag::IntArray(numbers.collect()));
        if let Some(falling) = self.falling {
            put("fallow:falling", falling_tag(falling));
        }
    }
}

/// `number`, `drops_at`, `seed` and the bits of the three coordinates.
fn falling_tag(falling: Falling) -> Tag {
    let [x, y, z] = falling.at.map(f64::to_bits);
    let longs = [
        u64::from(falling.number),
        falling.drops_at,
        falling.seed,
        x,
        y,
        z,
    ];
    let signed = longs.map(|v| i64::from_le_bytes(v.to_le_bytes()));
    Tag::LongArray(signed.into())
}

fn falling_of(tag: &Tag) -> Option<Falling> {
    let Tag::LongArray(longs) = tag else {
        return None;
    };
    let unsigned: Vec<u64> = longs
        .iter()
        .map(|v| u64::from_le_bytes(v.to_le_bytes()))
        .collect();
    let [number, drops_at, seed, x, y, z] = unsigned.try_into().ok()?;
    Some(Falling {
        number: u32::try_from(number).ok()?,
        drops_at,
        seed,
        at: [x, y, z].map(f64::from_bits),
    })
}

fn saved_mob(number: i32) -> Mob {
    Mob {
        number: u32::from_le_bytes(number.to_le_bytes()),
        spawned_at: 0,
    }
}

/// A UUID as vanilla saves it: four ints, the highest first.
pub(crate) fn uuid_tag(uuid: u128) -> Tag {
    let bytes = uuid.to_be_bytes();
    let words = bytes.as_chunks::<4>().0;
    Tag::IntArray(words.iter().map(|w| i32::from_be_bytes(*w)).collect())
}

pub(crate) fn uuid_of(tag: &Tag) -> Option<u128> {
    let Tag::IntArray(words) = tag else {
        return None;
    };
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_be_bytes()).collect();
    Some(u128::from_be_bytes(bytes.try_into().ok()?))
}

#[cfg(test)]
mod tests {
    use orewyn::nbt::{Compound, Tag};
    use serde_json::json;

    use super::{Falling, Mob, Spawner};

    #[test]
    fn a_state_is_saved_and_read() {
        let spawner = Spawner {
            players: [0x0123_4567_89ab_cdef_fedc_ba98_7654_3210].into(),
            mobs: [Mob {
                number: 7,
                spawned_at: 0,
            }]
            .into(),
            cooldown_ends_at: 36_040,
            next_mob_spawns_at: 80,
            total_mobs_spawned: 3,
            spawn_data: Some(json!({"entity": {"id": "minecraft:zombie"}})),
            ejecting_loot_table: Some("minecraft:spawners/trial_chamber/key".into()),
            falling: Some(Falling {
                number: 8,
                drops_at: 120,
                seed: u64::MAX,
                at: [1.5, 70.0, -2.5],
            }),
        };
        let mut entity = Compound::from([("required_player_range".into(), Tag::Int(9))]);
        spawner.write(&mut entity);
        assert_eq!(Spawner::read(&entity), spawner);
        assert!(entity.contains_key("required_player_range"));
    }
}
