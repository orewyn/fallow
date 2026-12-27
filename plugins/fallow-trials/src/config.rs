//! The settings of a trial spawner, in the form of vanilla's
//! `trial_spawner` data and of the block entity that holds them.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use fallow_nbt::to_json;
use orewyn::nbt::Tag;
use serde_json::Value;

/// One of the two settings of a spawner: the normal or the ominous one.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    /// How far from the spawner, along x and z, a mob can appear.
    pub spawn_range: f64,
    /// The mobs of a fight of one player.
    pub total_mobs: f64,
    /// The mobs alive at once with one player.
    pub simultaneous_mobs: f64,
    /// The mobs that each further player adds to the fight.
    pub total_mobs_added_per_player: f64,
    /// The mobs alive at once that each further player adds.
    pub simultaneous_mobs_added_per_player: f64,
    /// The ticks between two mobs.
    pub ticks_between_spawn: u64,
    /// What it spawns: the `data` of each entry with its weight.
    pub spawn_potentials: Vec<(Value, u32)>,
    /// The loot tables of a reward with their weights.
    pub loot_tables_to_eject: Vec<(String, u32)>,
    /// The loot table of what an ominous spawner drops on a fight.
    pub items_to_drop_when_ominous: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            spawn_range: 4.0,
            total_mobs: 6.0,
            simultaneous_mobs: 2.0,
            total_mobs_added_per_player: 2.0,
            simultaneous_mobs_added_per_player: 1.0,
            ticks_between_spawn: 40,
            spawn_potentials: Vec::new(),
            loot_tables_to_eject: ["consumables", "key"]
                .map(|t| (["minecraft:spawners/trial_chamber/", t].concat(), 1))
                .into(),
            items_to_drop_when_ominous:
                "minecraft:spawners/trial_chamber/items_to_drop_when_ominous".to_string(),
        }
    }
}

impl Config {
    /// Reads a config; what it leaves out, or holds in a wrong form, is vanilla's
    /// default.
    #[must_use]
    pub fn read(json: &Value) -> Self {
        let mut config = Self::default();
        let number = |key: &str, into: &mut f64| {
            if let Some(v) = json.get(key).and_then(Value::as_f64) {
                *into = v.max(0.0);
            }
        };
        number("spawn_range", &mut config.spawn_range);
        number("total_mobs", &mut config.total_mobs);
        number("simultaneous_mobs", &mut config.simultaneous_mobs);
        number(
            "total_mobs_added_per_player",
            &mut config.total_mobs_added_per_player,
        );
        number(
            "simultaneous_mobs_added_per_player",
            &mut config.simultaneous_mobs_added_per_player,
        );
        if let Some(v) = json.get("ticks_between_spawn").and_then(Value::as_u64) {
            config.ticks_between_spawn = v;
        }
        if let Some(list) = weighted(json.get("spawn_potentials"), |v| Some(v.clone())) {
            config.spawn_potentials = list;
        }
        let name = |v: &Value| v.as_str().map(ToString::to_string);
        if let Some(list) = weighted(json.get("loot_tables_to_eject"), name) {
            config.loot_tables_to_eject = list;
        }
        if let Some(table) = json.get("items_to_drop_when_ominous").and_then(name) {
            config.items_to_drop_when_ominous = table;
        }
        config
    }

    /// The mobs of a fight with `additional` players beside the first.
    #[must_use]
    pub fn target_total(&self, additional: usize) -> u64 {
        grown(
            self.total_mobs,
            self.total_mobs_added_per_player,
            additional,
        )
    }

    /// The mobs alive at once with `additional` players beside the first.
    #[must_use]
    pub fn target_simultaneous(&self, additional: usize) -> u64 {
        let each = self.simultaneous_mobs_added_per_player;
        grown(self.simultaneous_mobs, each, additional)
    }
}

/// `base` and `each` for every additional player, rounded down.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a count of players and mobs is small and not negative"
)]
fn grown(base: f64, each: f64, additional: usize) -> u64 {
    (base + each * additional as f64) as u64
}

/// The entries `{data, weight}` of a list.
fn weighted<T>(json: Option<&Value>, read: impl Fn(&Value) -> Option<T>) -> Option<Vec<(T, u32)>> {
    let entries = json?.as_array()?.iter();
    Some(
        entries
            .filter_map(|e| {
                let weight = e.get("weight").and_then(Value::as_u64).unwrap_or(1);
                Some((read(e.get("data")?)?, u32::try_from(weight).unwrap_or(1)))
            })
            .collect(),
    )
}

/// One entry of a weighted list. `below(n)` draws a number under `n`.
pub fn pick<T>(list: &[(T, u32)], below: impl FnOnce(u64) -> u64) -> Option<&T> {
    let total: u64 = list.iter().map(|(_, w)| u64::from(*w)).sum();
    if total == 0 {
        return None;
    }
    let mut at = below(total);
    list.iter()
        .find(|(_, w)| {
            let inside = at < u64::from(*w);
            at = at.saturating_sub(u64::from(*w));
            inside
        })
        .map(|(entry, _)| entry)
}

/// Both settings of a spawner and what holds for both.
#[derive(Debug, Clone, PartialEq)]
pub struct FullConfig {
    /// The settings without an omen.
    pub normal: Config,
    /// The settings of an ominous spawner.
    pub ominous: Config,
    /// The ticks it rests after a reward.
    pub target_cooldown_length: u64,
    /// How near a player must be.
    pub required_player_range: f64,
}

impl FullConfig {
    /// Reads the config keys of a block entity. `file` gives the bytes of a
    /// file of the vanilla data, for a config that is named by its ID.
    #[must_use]
    pub fn of_entity(
        entity: &[(String, Tag)],
        mut file: impl FnMut(&str) -> Option<Vec<u8>>,
    ) -> Self {
        let entity = to_json(&Tag::Compound(entity.to_vec()));
        Self::read(&entity, |id| {
            let (namespace, path) = id.split_once(':').unwrap_or(("minecraft", id));
            let path = ["data/", namespace, "/trial_spawner/", path, ".json"].concat();
            serde_json::from_slice(&file(&path)?).ok()
        })
    }

    pub(crate) fn read(entity: &Value, mut by_id: impl FnMut(&str) -> Option<Value>) -> Self {
        let mut config = |key: &str| match entity.get(key) {
            Some(Value::String(id)) => by_id(id).map(|v| Config::read(&v)),
            Some(inline) => Some(Config::read(inline)),
            None => None,
        };
        let (normal, ominous) = (config("normal_config"), config("ominous_config"));
        let cooldown = entity.get("target_cooldown_length").and_then(Value::as_u64);
        let range = entity.get("required_player_range").and_then(Value::as_f64);
        Self {
            normal: normal.unwrap_or_default(),
            ominous: ominous.unwrap_or_default(),
            target_cooldown_length: cooldown.unwrap_or(36_000),
            required_player_range: range.unwrap_or(14.0).clamp(1.0, 128.0),
        }
    }

    /// The settings that hold now.
    #[must_use]
    pub const fn active(&self, ominous: bool) -> &Config {
        if ominous { &self.ominous } else { &self.normal }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Config, FullConfig, pick};

    #[test]
    fn a_zombie_fight_grows_with_the_players() {
        let zombie = Config::read(&json!({
            "simultaneous_mobs": 3.0, "simultaneous_mobs_added_per_player": 0.5
        }));
        let totals = [0, 1, 3].map(|p| (zombie.target_total(p), zombie.target_simultaneous(p)));
        assert_eq!(totals, [(6, 3), (8, 3), (12, 4)]);
    }

    #[test]
    fn a_config_is_named_or_inline() {
        let entity = json!({"normal_config": "a:b", "ominous_config": {"total_mobs": 9}});
        let full = FullConfig::read(&entity, |id| {
            (id == "a:b").then(|| json!({"total_mobs": 1}))
        });
        let totals = (full.normal.total_mobs, full.ominous.total_mobs);
        assert_eq!(totals, (1.0, 9.0));
        assert_eq!(full.target_cooldown_length, 36_000);
    }

    #[test]
    fn a_weight_takes_its_share() {
        let list = [('a', 3), ('b', 1)];
        let picked = [0, 2, 3].map(|n| pick(&list, |_| n).copied());
        assert_eq!(picked, [Some('a'), Some('a'), Some('b')]);
    }
}
