//! Block and fluid tags, read from the extracted `data/minecraft/tags`.

use crate::fs::Path;
use alloc::borrow::ToOwned as _;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::Value;

/// Tags as sets of names, with nested tags resolved.
pub struct Tags {
    sets: BTreeMap<String, BTreeSet<String>>,
    /// Each tag's entries as its file lists them, for draws that depend on the order.
    raw: BTreeMap<String, Vec<String>>,
}

impl Tags {
    /// Reads every tag of a kind (`block`, `fluid`) under `vanilla_dir/data/minecraft/tags`.
    #[must_use]
    pub fn load(vanilla_dir: &Path, kind: &str) -> Self {
        let root = vanilla_dir.join("data/minecraft/tags").join(kind);
        let mut raw: BTreeMap<String, Vec<String>> = BTreeMap::new();
        collect(&root, "", &mut raw);
        let mut sets = BTreeMap::new();
        let names: Vec<String> = raw.keys().cloned().collect();
        for name in names {
            let mut out = BTreeSet::new();
            expand(&raw, &name, &mut out, 0);
            sets.insert(name, out);
        }
        Self { sets, raw }
    }

    /// Takes the members of each tag from `merged`, which is asked for it as
    /// `minecraft:<name>` and answers with the tags of the world's packs, nested tags in
    /// place. A tag that it does not know stays as the file has it.
    pub fn follow(&mut self, mut merged: impl FnMut(&str) -> Option<Vec<String>>) {
        for (name, set) in &mut self.sets {
            if let Some(members) = merged(&format!("minecraft:{name}")) {
                *set = members.iter().cloned().collect();
                self.raw.insert(name.clone(), members);
            }
        }
    }

    /// Every tag with its members, by name without a namespace.
    pub fn all(&self) -> impl Iterator<Item = (&str, &BTreeSet<String>)> {
        self.sets.iter().map(|(name, set)| (name.as_str(), set))
    }

    /// The members in the order the game holds them: the file's order, a
    /// nested tag in place, each block once.
    #[must_use]
    pub fn ordered(&self, tag: &str) -> Vec<&str> {
        let tag = tag.strip_prefix("minecraft:").unwrap_or(tag);
        let mut out = Vec::new();
        ordered(&self.raw, tag, &mut BTreeSet::new(), &mut out, 0);
        out
    }

    /// Whether `member` (such as `minecraft:dirt`) is in the tag `tag` (such as
    /// `minecraft:dirt` or `dirt`).
    #[must_use]
    pub fn contains(&self, tag: &str, member: &str) -> bool {
        let tag = tag.strip_prefix("minecraft:").unwrap_or(tag);
        self.sets.get(tag).is_some_and(|s| s.contains(member))
    }

    /// The members of a tag.
    #[must_use]
    pub fn members(&self, tag: &str) -> Vec<&str> {
        let tag = tag.strip_prefix("minecraft:").unwrap_or(tag);
        let mut v: Vec<&str> = self
            .sets
            .get(tag)
            .into_iter()
            .flatten()
            .map(String::as_str)
            .collect();
        v.sort_unstable();
        v
    }
}

fn collect(dir: &Path, prefix: &str, out: &mut BTreeMap<String, Vec<String>>) {
    let Ok(entries) = crate::fs::read_dir(dir) else {
        return;
    };
    for path in entries {
        let file = path.name();
        if path.is_dir() {
            collect(&path, &format!("{prefix}{file}/"), out);
        } else if let Some(stem) = file.strip_suffix(".json") {
            let Ok(text) = crate::fs::read_to_string(&path) else {
                continue;
            };
            let Ok(json) = serde_json::from_str::<Value>(&text) else {
                continue;
            };
            let values = json["values"].as_array().into_iter().flatten();
            let list = values
                .filter_map(|v| v.as_str().or_else(|| v["id"].as_str()).map(str::to_owned))
                .collect();
            out.insert(format!("{prefix}{stem}"), list);
        }
    }
}

fn expand(raw: &BTreeMap<String, Vec<String>>, name: &str, out: &mut BTreeSet<String>, depth: u8) {
    if depth > 16 {
        return;
    }
    for entry in raw.get(name).into_iter().flatten() {
        if let Some(nested) = entry.strip_prefix('#') {
            expand(
                raw,
                nested.strip_prefix("minecraft:").unwrap_or(nested),
                out,
                depth + 1,
            );
        } else {
            out.insert(entry.clone());
        }
    }
}

fn ordered<'a>(
    raw: &'a BTreeMap<String, Vec<String>>,
    name: &str,
    seen: &mut BTreeSet<&'a str>,
    out: &mut Vec<&'a str>,
    depth: u8,
) {
    if depth > 16 {
        return;
    }
    for entry in raw.get(name).into_iter().flatten() {
        if let Some(nested) = entry.strip_prefix('#') {
            let nested = nested.strip_prefix("minecraft:").unwrap_or(nested);
            ordered(raw, nested, seen, out, depth + 1);
        } else if seen.insert(entry) {
            out.push(entry);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tag_that_a_pack_extends_holds_the_new_block() {
        let file = BTreeSet::from(["minecraft:sand".to_owned()]);
        let mut tags = Tags {
            sets: BTreeMap::from([("sand".to_owned(), file)]),
            raw: BTreeMap::new(),
        };
        tags.follow(|tag| {
            let merged = ["minecraft:sand", "minecraft:clay"];
            (tag == "minecraft:sand").then(|| merged.map(str::to_owned).into())
        });
        assert!(tags.contains("minecraft:sand", "minecraft:clay"));
        assert_eq!(tags.ordered("sand"), ["minecraft:sand", "minecraft:clay"]);
    }
}
