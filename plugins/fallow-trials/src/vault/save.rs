//! A vault in its block entity, in vanilla's keys.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use orewyn::items::Item;
use orewyn::nbt::{Compound, Tag};

use super::{Config, Vault, stack};
use crate::data::{uuid_of, uuid_tag};

impl Config {
    /// The config of a block entity. Without one it is vanilla's default; with
    /// one, a missing `key_item` is no key, as in vanilla.
    #[must_use]
    pub fn of_entity(entity: &Compound) -> Self {
        let default = Self::default();
        let Some(Tag::Compound(config)) = entity.get("config") else {
            return default;
        };
        let text = |key: &str| match config.get(key) {
            Some(Tag::String(value)) => Some(value.clone()),
            _ => None,
        };
        let range = |key: &str, or: f64| match config.get(key) {
            Some(Tag::Double(value)) => *value,
            _ => or,
        };
        Self {
            loot_table: text("loot_table").unwrap_or(default.loot_table),
            display_table: text("override_loot_table_to_display"),
            activation_range: range("activation_range", default.activation_range),
            deactivation_range: range("deactivation_range", default.deactivation_range),
            key: config.get("key_item").and_then(stack::read),
        }
    }
}

fn compound(entity: &Compound, key: &str) -> Compound {
    match entity.get(key) {
        Some(Tag::Compound(inner)) => inner.clone(),
        _ => Compound::new(),
    }
}

fn list<T>(from: &Compound, key: &str, read: impl Fn(&Tag) -> Option<T>) -> Vec<T> {
    match from.get(key) {
        Some(Tag::List(list)) => list.iter().filter_map(read).collect(),
        _ => Vec::new(),
    }
}

impl Vault {
    /// Reads what the vault of a block entity remembers.
    #[must_use]
    pub fn read(entity: &Compound) -> Self {
        let server = compound(entity, "server_data");
        let shared = compound(entity, "shared_data");
        let number = |key: &str| server.get(key).and_then(Tag::int).unwrap_or(0);
        Self {
            display: shared.get("display_item").and_then(stack::read),
            connected: list(&shared, "connected_players", uuid_of),
            rewarded: list(&server, "rewarded_players", uuid_of),
            resumes_at: u64::try_from(number("state_updating_resumes_at")).unwrap_or(0),
            to_eject: list(&server, "items_to_eject", stack::read),
            total: usize::try_from(number("total_ejections_needed")).unwrap_or(0),
        }
    }

    /// Puts it into the block entity and keeps the other keys.
    pub fn write(&self, entity: &mut Compound, config: &Config) {
        let uuids = |of: &[u128]| Tag::List(of.iter().map(|&u| uuid_tag(u)).collect());
        let items = |of: &[Item]| Tag::List(of.iter().map(stack::write).collect());
        let key = |k: &str, tag: Tag| -> (String, Tag) { (k.to_string(), tag) };
        let resumes = i64::try_from(self.resumes_at).unwrap_or(i64::MAX);
        let total = i32::try_from(self.total).unwrap_or(i32::MAX);
        let server = Compound::from([
            key("rewarded_players", uuids(&self.rewarded)),
            key("state_updating_resumes_at", Tag::Long(resumes)),
            key("items_to_eject", items(&self.to_eject)),
            key("total_ejections_needed", Tag::Int(total)),
        ]);
        let mut shared = Compound::from([
            key("connected_players", uuids(&self.connected)),
            key(
                "connected_particles_range",
                Tag::Double(config.deactivation_range),
            ),
        ]);
        if let Some(item) = &self.display {
            shared.insert("display_item".to_string(), stack::write(item));
        }
        entity.insert("server_data".to_string(), Tag::Compound(server));
        entity.insert("shared_data".to_string(), Tag::Compound(shared));
    }
}
