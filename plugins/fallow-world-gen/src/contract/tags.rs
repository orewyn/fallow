//! The block, fluid and biome tags of the data packs, for the generators.

use alloc::string::{String, ToString as _};
use alloc::sync::Arc;
use alloc::vec::Vec;

use orewyn::prelude::TagRegistry;

use super::Generators;
use crate::features::{keep_library, read_library};

impl Generators {
    /// Has the generators go by the block, fluid and biome tags that `merged` names, which the
    /// world's data packs may extend. Call it before the first call that reads data; only the first one
    /// that succeeds asks.
    ///
    /// # Errors
    /// The first error of `merged`, or when the data is missing or malformed.
    // ponytail: read once, so a reload of the data packs changes nothing until a restart.
    // Upgrade path: an event for the reload.
    pub fn follow_tags(
        &mut self,
        mut merged: impl FnMut(TagRegistry, &str) -> Result<Vec<String>, String>,
    ) -> Result<(), String> {
        if self.library.is_some() {
            return Ok(());
        }
        let mut failed = None;
        let library = read_library(&self.root, |registry, tag| {
            merged(registry, tag)
                .map_err(|e| failed.get_or_insert(e))
                .ok()
        })
        .map_err(|e| e.to_string())?;
        if let Some(error) = failed {
            return Err(error);
        }
        let library = Arc::new(library);
        keep_library(&self.root, &library);
        self.library = Some(library);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fs::PathBuf;

    #[test]
    fn the_generators_ask_the_instance_for_the_tags() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/vanilla/26.4.1");
        let mut generators = Generators {
            root,
            ..Generators::default()
        };
        // A tag that cannot be had fails the call, and nothing is kept.
        let failed = generators.follow_tags(|_, _| Err("no tags".into()));
        assert_eq!(failed, Err("no tags".to_string()));
        assert!(generators.library.is_none());

        let mut asked = Vec::new();
        let followed = generators.follow_tags(|registry, tag| {
            asked.push((registry, tag.to_string()));
            Ok(Vec::new())
        });
        assert_eq!(followed, Ok(()));
        for (registry, tag) in [
            (TagRegistry::Block, "minecraft:replaceable_by_trees"),
            (TagRegistry::Fluid, "minecraft:water"),
            (TagRegistry::Biome, "minecraft:has_structure/village_plains"),
        ] {
            assert!(asked.contains(&(registry, tag.to_string())), "{tag}");
        }
    }
}
