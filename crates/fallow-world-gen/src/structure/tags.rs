//! The biome tags that a structure type reads by name, read once.

use alloc::borrow::ToOwned as _;
use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::sync::Arc;

use super::data::biome_tag;
use super::library::Library;
use crate::data::DataError;

impl Library {
    /// The members of the biome tag `tag`, with nested tags expanded.
    ///
    /// # Errors
    /// When the tag file is missing or malformed.
    pub(crate) fn biome_tag(&self, tag: &str) -> Result<Arc<BTreeSet<String>>, DataError> {
        if let Some(found) = self.tags.borrow().get(tag) {
            return Ok(Arc::clone(found));
        }
        let members = Arc::new(biome_tag(&self.root, tag)?);
        self.tags
            .borrow_mut()
            .insert(tag.to_owned(), Arc::clone(&members));
        Ok(members)
    }
}
