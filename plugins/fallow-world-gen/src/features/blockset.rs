//! Block states and sets of blocks from feature JSON.

use alloc::borrow::ToOwned as _;
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::Value;

use super::provider::bad;
use super::region::Shared;
use super::registry::{State, StateRegistry};
use crate::data::DataError;
use crate::sync::OnceLock;

/// Reads a block state: a block name, or `{"Name": ..., "Properties": {...}}`.
///
/// # Errors
/// For an unknown block.
pub fn parse_state(registry: &StateRegistry, v: &Value) -> Result<State, DataError> {
    let (name, props) = match v {
        Value::String(s) => (s.as_str(), None),
        Value::Object(o) => (
            o.get("Name")
                .or_else(|| o.get("id"))
                .and_then(Value::as_str)
                .ok_or_else(|| bad("state Name"))?,
            o.get("Properties")
                .or_else(|| o.get("properties"))
                .and_then(Value::as_object),
        ),
        _ => return Err(bad("block state")),
    };
    let mut state = registry
        .default_state(name)
        .ok_or_else(|| bad(format!("unknown block {name}")))?;
    for (k, value) in props.into_iter().flatten() {
        state = registry.with(state, k, value.as_str().unwrap_or_default());
    }
    Ok(state)
}

/// A block tag as feature data names it. The blocks that are in it are found by name once,
/// and then by the number of their block: features ask millions of times.
#[derive(Debug)]
pub struct BlockTag {
    name: String,
    /// A bit for each block, by [`StateRegistry::block_index`].
    members: OnceLock<Vec<u64>>,
}

impl BlockTag {
    /// The tag `name`, such as `minecraft:dirt`.
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            members: OnceLock::new(),
        }
    }

    /// Whether the block of `state` is in the tag.
    #[must_use]
    pub fn contains(&self, shared: &Shared, state: State) -> bool {
        let members = self.members.get_or_init(|| {
            let names = shared.registry.block_names();
            let mut bits = vec![0_u64; names.len().div_ceil(64)];
            for (at, name) in names.enumerate() {
                if shared.blocks.contains(&self.name, name) {
                    bits[at / 64] |= 1 << (at % 64);
                }
            }
            bits
        });
        let at = shared.registry.block_index(state) as usize;
        members[at / 64] & (1 << (at % 64)) != 0
    }
}

impl Clone for BlockTag {
    fn clone(&self) -> Self {
        Self::new(&self.name)
    }
}

/// A set of blocks: names and tags.
#[derive(Clone, Debug, Default)]
pub struct BlockSet {
    names: Vec<String>,
    tags: Vec<BlockTag>,
}

impl BlockSet {
    /// Reads `"minecraft:x"`, `"#minecraft:tag"` or a list of names.
    ///
    /// # Errors
    /// For other shapes.
    pub fn parse(v: &Value) -> Result<Self, DataError> {
        let mut set = Self::default();
        match v {
            Value::String(s) => set.add(s),
            Value::Array(a) => {
                for item in a {
                    set.add(item.as_str().ok_or_else(|| bad("block set"))?);
                }
            }
            _ => return Err(bad("block set")),
        }
        Ok(set)
    }

    fn add(&mut self, s: &str) {
        match s.strip_prefix('#') {
            Some(tag) => self.tags.push(BlockTag::new(tag)),
            None => self.names.push(s.to_owned()),
        }
    }

    /// `state.is(set)`.
    #[must_use]
    pub fn contains(&self, shared: &Shared, state: State) -> bool {
        let name = shared.registry.name(state);
        self.names.iter().any(|n| n == name) || self.tags.iter().any(|t| t.contains(shared, state))
    }
}

#[cfg(test)]
mod tests {
    use super::{BlockTag, Shared};
    use crate::fs::Path;

    #[test]
    fn a_tag_holds_the_states_whose_block_name_is_in_it() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/vanilla/26.4.1");
        let shared = Shared::load(&dir).expect("run `cargo xtask extract-data`");
        for name in [
            "minecraft:dirt",
            "leaves",
            "replaceable_by_trees",
            "no_such",
        ] {
            let tag = BlockTag::new(name);
            for state in 0..u32::try_from(shared.registry.len()).expect("states") {
                let by_name = shared.blocks.contains(name, shared.registry.name(state));
                assert_eq!(tag.contains(&shared, state), by_name, "{name}: {state}");
            }
        }
    }
}
