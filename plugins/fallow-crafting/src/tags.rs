//! Tags of vanilla's data: named lists of one registry, which can name other tags.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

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

/// One name or tag, or a list of them.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub(crate) enum Names {
    One(String),
    Any(Vec<String>),
}

impl Default for Names {
    fn default() -> Self {
        Self::Any(Vec::new())
    }
}

impl Names {
    pub(crate) fn iter(&self) -> impl Iterator<Item = &str> {
        match self {
            Self::One(one) => core::slice::from_ref(one),
            Self::Any(any) => any,
        }
        .iter()
        .map(String::as_str)
    }
}

/// The tags of one registry, each with its `#`, and their values in the order of the file.
#[derive(Debug, Default)]
pub(crate) struct Tags(BTreeMap<String, Vec<String>>);

impl Tags {
    pub(crate) fn add(&mut self, tag: &str, json: &[u8]) -> Result<(), crate::Error> {
        let file: TagFile = serde_json::from_slice(json)?;
        let values = file.values.into_iter().map(|value| match value {
            Value::Name(name) | Value::Optional { id: name } => name,
        });
        self.0.insert(tag.into(), values.collect());
        Ok(())
    }

    /// A tag that `named` or a tag names and that has no values yet.
    pub(crate) fn missing<'a>(&'a self, named: impl Iterator<Item = &'a str>) -> Option<&'a str> {
        let nested = self.0.values().flatten().map(String::as_str);
        named
            .chain(nested)
            .find(|name| name.starts_with('#') && !self.0.contains_key(*name))
    }

    /// Whether `choice`, a name or a tag, is or holds `name`.
    pub(crate) fn holds(&self, choice: &str, name: &str) -> bool {
        choice == name
            || self
                .0
                .get(choice)
                .is_some_and(|tag| tag.iter().any(|value| self.holds(value, name)))
    }

    /// Whether one of `choices` is or holds `name`.
    pub(crate) fn any_holds(&self, choices: &Names, name: &str) -> bool {
        choices.iter().any(|choice| self.holds(choice, name))
    }

    /// The names of the tag `tag`, nested tags in place and each name once.
    pub(crate) fn members(&self, tag: &str) -> Vec<&str> {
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
