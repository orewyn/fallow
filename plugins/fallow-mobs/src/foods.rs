//! What the food of the animals holds: the item tags that they name, as the instance merged
//! them from its data packs.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use fallow_tags::Tags;

use crate::behaviour::Animal;
use crate::kinds::{KINDS, Kind};

/// The item tags that animals name, and their items.
#[derive(Debug, Default)]
pub struct Foods(Tags);

impl Foods {
    /// Reads each tag that an animal of [`KINDS`] names. `tag` gives the items of an item
    /// tag, named without its `#`, as `Ctx::item_tag` does.
    ///
    /// # Errors
    ///
    /// The error of `tag`.
    pub fn read<E>(mut tag: impl FnMut(&str) -> Result<Vec<String>, E>) -> Result<Self, E> {
        let mut foods = Self::default();
        for (_, kind) in KINDS {
            if let Kind::Walks(animal) = kind {
                foods.add(&animal, &mut tag)?;
            }
        }
        Ok(foods)
    }

    /// Reads the tags that `animal` names, for one that is not of [`KINDS`].
    ///
    /// # Errors
    ///
    /// The error of `tag`.
    pub fn add<E>(
        &mut self,
        animal: &Animal,
        mut tag: impl FnMut(&str) -> Result<Vec<String>, E>,
    ) -> Result<(), E> {
        let tames = animal.tamed_by.map_or(&[][..], |t| t.items);
        for name in [animal.food, animal.feeds, tames].into_iter().flatten() {
            if let Some(short) = name.strip_prefix('#') {
                self.0.insert(name, tag(short)?);
            }
        }
        Ok(())
    }

    /// The items that `list` names, with the items of each tag in its place.
    #[must_use]
    pub fn items(&self, list: &[&str]) -> Vec<String> {
        let mut items = Vec::new();
        for name in list {
            if name.starts_with('#') {
                items.extend(self.0.members(name).into_iter().map(String::from));
            } else {
                items.push(name.to_string());
            }
        }
        items
    }
}
