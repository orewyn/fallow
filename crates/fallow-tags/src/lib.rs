//! Tags of vanilla's data: named lists of one registry, which can name other tags.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use serde::Deserialize;

#[derive(Deserialize)]
struct TagFile {
    #[serde(default)]
    replace: bool,
    values: Vec<Value>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Value {
    Name(String),
    Optional { id: String },
}

/// The tags of one registry, each with its `#`, and their values in the order of the file.
#[derive(Debug, Default)]
pub struct Tags(BTreeMap<String, Vec<String>>);

impl Tags {
    /// Takes the file of the tag `tag`.
    ///
    /// # Errors
    ///
    /// When `json` is not a tag file.
    pub fn add(&mut self, tag: &str, json: &[u8]) -> Result<(), serde_json::Error> {
        let file: TagFile = serde_json::from_slice(json)?;
        let values = file.values.into_iter().map(|value| match value {
            Value::Name(name) | Value::Optional { id: name } => name,
        });
        self.0.insert(tag.into(), values.collect());
        Ok(())
    }

    /// Takes one more file of the tag `tag`, of a data pack above those taken: it adds its
    /// values, or takes their place with `"replace": true`.
    ///
    /// # Errors
    ///
    /// When `json` is not a tag file.
    pub fn layer(&mut self, tag: &str, json: &[u8]) -> Result<(), serde_json::Error> {
        let below = self.0.remove(tag);
        let file: TagFile = serde_json::from_slice(json)?;
        let replace = file.replace;
        self.add(tag, json)?;
        if let (false, Some(mut values), Some(above)) = (replace, below, self.0.get_mut(tag)) {
            values.append(above);
            *above = values;
        }
        Ok(())
    }

    /// Takes the members of the tag `tag` as the instance merged them from its data packs.
    pub fn insert(&mut self, tag: &str, members: Vec<String>) {
        self.0.insert(tag.into(), members);
    }

    /// A tag that `named` or a tag names and that has no values yet.
    #[must_use]
    pub fn missing<'a>(&'a self, named: impl Iterator<Item = &'a str>) -> Option<&'a str> {
        let nested = self.0.values().flatten().map(String::as_str);
        named
            .chain(nested)
            .find(|name| name.starts_with('#') && !self.0.contains_key(*name))
    }

    /// Whether `choice`, a name or a tag, is or holds `name`.
    #[must_use]
    pub fn holds(&self, choice: &str, name: &str) -> bool {
        choice == name
            || self
                .0
                .get(choice)
                .is_some_and(|tag| tag.iter().any(|value| self.holds(value, name)))
    }

    /// Whether one of `choices` is or holds `name`.
    #[must_use]
    pub fn any_holds<'a>(&self, choices: impl IntoIterator<Item = &'a str>, name: &str) -> bool {
        choices.into_iter().any(|choice| self.holds(choice, name))
    }

    /// The names of the tag `tag`, nested tags in place and each name once.
    #[must_use]
    pub fn members(&self, tag: &str) -> Vec<&str> {
        let mut out = Vec::new();
        self.expand(tag, &mut out);
        out
    }

    fn expand<'a>(&'a self, tag: &str, out: &mut Vec<&'a str>) {
        for value in self.0.get(tag).into_iter().flatten() {
            if value.starts_with('#') {
                self.expand(value, out);
            } else if !out.contains(&value.as_str()) {
                out.push(value);
            }
        }
    }
}

/// One name or tag, or a list of them, as vanilla's data names what a rule applies to.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Names {
    /// A single name or tag.
    One(String),
    /// A list of them.
    Any(Vec<String>),
}

impl Default for Names {
    fn default() -> Self {
        Self::Any(Vec::new())
    }
}

impl Names {
    /// Each name or tag.
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        match self {
            Self::One(one) => core::slice::from_ref(one),
            Self::Any(any) => any,
        }
        .iter()
        .map(String::as_str)
    }

    /// Whether `name` is one of these or is in one of these tags. `tagged` says whether it is
    /// in a tag, which it gets without the `#`, as the instance's data packs merged it.
    ///
    /// # Errors
    ///
    /// The error of `tagged`.
    pub fn holds_as<E>(
        &self,
        name: &str,
        mut tagged: impl FnMut(&str) -> Result<bool, E>,
    ) -> Result<bool, E> {
        for choice in self.iter() {
            let held = match choice.strip_prefix('#') {
                Some(tag) => tagged(tag)?,
                None => choice == name,
            };
            if held {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::Names;

    #[test]
    fn a_tag_holds_what_the_instance_says_it_holds() {
        let swords = Names::One("#minecraft:swords".into());
        let tagged = |tag: &str| Ok::<_, ()>(tag == "minecraft:swords");
        assert_eq!(swords.holds_as("pack:blade", tagged), Ok(true));
        let stick = Names::One("minecraft:stick".into());
        assert_eq!(stick.holds_as("pack:blade", tagged), Ok(false));
    }
}
