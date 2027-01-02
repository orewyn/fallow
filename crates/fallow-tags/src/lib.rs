//! Tags of vanilla's data: named lists of one registry, which can name other tags.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::OnceCell;

use serde::Deserialize;

#[derive(Deserialize)]
struct TagFile {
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
pub struct Tags {
    values: BTreeMap<String, Vec<String>>,
    /// The tags that hold each name or tag, also through other tags, in their order. It is
    /// made at the first question after a change.
    holding: OnceCell<BTreeMap<String, Vec<String>>>,
}

/// One name or tag with the tags that hold it, for many questions about it.
#[derive(Debug, Clone, Copy)]
pub struct Holding<'a> {
    name: &'a str,
    tags: &'a [String],
}

impl<'a> Holding<'a> {
    /// The tags that hold the name, in their order.
    pub fn tags(&self) -> impl Iterator<Item = &'a str> + use<'a> {
        self.tags.iter().map(String::as_str)
    }

    /// Whether `choice`, a name or a tag, is or holds the name.
    #[must_use]
    pub fn holds(&self, choice: &str) -> bool {
        choice == self.name || self.tags.iter().any(|tag| tag == choice)
    }

    /// Whether one of `choices` is or holds the name.
    #[must_use]
    pub fn any_holds<'c>(&self, choices: impl IntoIterator<Item = &'c str>) -> bool {
        choices.into_iter().any(|choice| self.holds(choice))
    }
}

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
        self.insert(tag, values.collect());
        Ok(())
    }

    /// Takes the members of the tag `tag` as the instance merged them from its data packs.
    pub fn insert(&mut self, tag: &str, members: Vec<String>) {
        self.values.insert(tag.into(), members);
        self.holding.take();
    }

    /// A tag that `named` or a tag names and that has no values yet.
    #[must_use]
    pub fn missing<'a>(&'a self, named: impl Iterator<Item = &'a str>) -> Option<&'a str> {
        let nested = self.values.values().flatten().map(String::as_str);
        named
            .chain(nested)
            .find(|name| name.starts_with('#') && !self.values.contains_key(*name))
    }

    /// `name` with the tags that hold it.
    #[must_use]
    pub fn holding<'a>(&'a self, name: &'a str) -> Holding<'a> {
        let holding = self.holding.get_or_init(|| self.invert());
        let tags = holding.get(name).map_or(&[][..], Vec::as_slice);
        Holding { name, tags }
    }

    fn invert(&self) -> BTreeMap<String, Vec<String>> {
        let mut holding = BTreeMap::<String, Vec<String>>::new();
        for tag in self.values.keys() {
            let mut seen = BTreeSet::new();
            let mut open = Vec::from([tag]);
            while let Some(next) = open.pop() {
                for value in self.values.get(next).into_iter().flatten() {
                    if seen.insert(value) {
                        holding.entry(value.clone()).or_default().push(tag.clone());
                        open.push(value);
                    }
                }
            }
        }
        holding
    }

    /// Whether `choice`, a name or a tag, is or holds `name`.
    #[must_use]
    pub fn holds(&self, choice: &str, name: &str) -> bool {
        self.holding(name).holds(choice)
    }

    /// Whether one of `choices` is or holds `name`.
    #[must_use]
    pub fn any_holds<'a>(&self, choices: impl IntoIterator<Item = &'a str>, name: &str) -> bool {
        self.holding(name).any_holds(choices)
    }

    /// The names of the tag `tag`, nested tags in place and each name once.
    #[must_use]
    pub fn members(&self, tag: &str) -> Vec<&str> {
        let mut out = Vec::new();
        self.expand(tag, &mut out);
        out
    }

    fn expand<'a>(&'a self, tag: &str, out: &mut Vec<&'a str>) {
        for value in self.values.get(tag).into_iter().flatten() {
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
    use super::{Names, Tags};
    use alloc::vec::Vec;

    #[test]
    fn a_name_is_held_through_nested_tags_and_again_after_a_change() {
        let mut tags = Tags::default();
        tags.insert("#a", Vec::from(["#b".into(), "x".into()]));
        tags.insert("#b", Vec::from(["y".into(), "#a".into()]));
        tags.insert("#c", Vec::from(["z".into()]));
        assert!(tags.holds("#a", "y") && tags.holds("#b", "x") && tags.holds("#a", "#b"));
        assert!(tags.holds("y", "y") && !tags.holds("#c", "y") && !tags.holds("#d", "y"));
        assert_eq!(tags.holding("y").tags().collect::<Vec<_>>(), ["#a", "#b"]);
        tags.insert("#b", Vec::from(["w".into()]));
        assert!(!tags.holds("#a", "y") && tags.holds("#a", "w"));
    }

    #[test]
    fn a_tag_holds_what_the_instance_says_it_holds() {
        let swords = Names::One("#minecraft:swords".into());
        let tagged = |tag: &str| Ok::<_, ()>(tag == "minecraft:swords");
        assert_eq!(swords.holds_as("pack:blade", tagged), Ok(true));
        let stick = Names::One("minecraft:stick".into());
        assert_eq!(stick.holds_as("pack:blade", tagged), Ok(false));
    }
}
