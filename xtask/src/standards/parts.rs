//! The layout of the parts (`docs/design/plugins.md`, ADR-0012): each part is
//! one package in `plugins/` with its tables in the package `fallow`, and needs
//! only the parts that the parts table lists for it. `crates/` holds only code
//! that plugins share.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use toml::{Table, Value};

use crate::workspace::Member;

mod exports;
mod foreign;
mod manifest;
#[cfg(test)]
mod tests;

pub(crate) use manifest::write as write_manifest;

/// The package with every part but those of [`APART`].
const ALL: &str = "plugins/fallow/";

/// The parts that the package `fallow` leaves out. A package is one component, so each of its
/// plugins has the permissions of all: these parts hold some that no other part may have.
const APART: [&str; 1] = ["fallow-admin"];

/// The parts that each part of the parts table needs, by the name of its
/// package.
type Needs = BTreeMap<String, BTreeSet<String>>;

/// Reports what breaks the layout or depends on another product.
pub(super) fn check(root: &Path, members: &[Member], problems: &mut Vec<String>) -> Result<()> {
    let read =
        |path: &str| fs::read_to_string(root.join(path)).with_context(|| format!("reading {path}"));
    let needs = needs(&read("docs/design/plugins.md")?);
    layout(&needs, members, problems);
    dependencies(&needs, members, problems);
    let all = read(&format!("{ALL}orewyn.toml"))?;
    if all != manifest::generate(root)? {
        problems.push(format!(
            "{ALL}orewyn.toml is not what the parts' manifests give: run `cargo xtask manifest`"
        ));
    }
    let mut manifests = BTreeMap::new();
    for part in needs.keys() {
        let path = format!("plugins/{part}/orewyn.toml");
        if root.join(&path).exists() {
            manifests.insert(path.clone(), read(&path)?);
        }
    }
    let all_lib = read(&format!("{ALL}src/lib.rs"))?;
    included(&needs, &all_lib, problems);
    manifests.insert(format!("{ALL}orewyn.toml"), all);
    for (path, manifest) in &manifests {
        let dir = path.trim_end_matches("orewyn.toml");
        let source = read(&format!("{dir}src/lib.rs"))?;
        let tables = tables(manifest)?;
        problems.extend(exports::problems(dir, tables.values(), &source));
    }
    foreign::check(root, members, problems)
}

/// Reads the parts table.
fn needs(doc: &str) -> Needs {
    rows(doc).into_iter().collect()
}

/// The rows of the parts table, in its order: the first cell names the part, the
/// last the parts it needs.
fn rows(doc: &str) -> Vec<(String, BTreeSet<String>)> {
    doc.lines()
        .filter_map(|line| {
            let cells: Vec<&str> = line.trim().strip_prefix('|')?.split('|').collect();
            // Only a cell that is a name: other tables name folders of parts.
            let first = cells.first()?.trim();
            let part = *named_parts(first)
                .first()
                .filter(|p| first.starts_with(&format!("`{p}`")))?;
            // The text after the last `|` is an empty cell.
            let needed = cells.get(cells.len().checked_sub(2)?)?;
            let needed = named_parts(needed).into_iter().map(str::to_owned);
            Some((part.to_owned(), needed.collect()))
        })
        .collect()
}

/// The `fallow-<part>` names in a cell.
fn named_parts(cell: &str) -> Vec<&str> {
    cell.split(|c: char| !(c.is_ascii_lowercase() || c == '-'))
        .filter(|word| word.starts_with("fallow-"))
        .collect()
}

/// Every row has a plugin and every part has a row. A crate in `crates/` is
/// code that two or more plugins share; the code of one plugin stays in it.
fn layout(needs: &Needs, members: &[Member], problems: &mut Vec<String>) {
    let dirs: BTreeSet<&str> = members.iter().map(|m| m.dir.as_str()).collect();
    for part in needs.keys() {
        let dir = format!("plugins/{part}/");
        if !dirs.contains(dir.as_str()) {
            problems.push(format!("{part} is a part without its package {dir}"));
        }
    }
    for member in members {
        let dir = member.dir.trim_end_matches('/');
        if let Some(name) = dir.strip_prefix("plugins/")
            && name.starts_with("fallow-")
            && !needs.contains_key(name)
        {
            problems.push(format!(
                "{dir} has no row in the parts table of docs/design/plugins.md"
            ));
        }
        if dir.starts_with("crates/") && users(member, members) < 2 {
            problems.push(format!(
                "{dir}: crates/ holds only code that two or more plugins share; \
                 move it into the plugin that uses it, under plugins/"
            ));
        }
    }
}

/// The plugins that depend on `shared`. The package `fallow` is all of them
/// again, so it does not count.
fn users(shared: &Member, members: &[Member]) -> usize {
    members
        .iter()
        .filter(|m| m.dir.starts_with("plugins/") && m.dir != ALL)
        .filter(|m| m.deps.contains(&shared.name))
        .count()
}

/// No shared crate depends on a plugin, and no part on a part that its row
/// does not list.
fn dependencies(needs: &Needs, members: &[Member], problems: &mut Vec<String>) {
    let is_plugin = |name: &str| {
        members
            .iter()
            .any(|m| m.name == name && m.dir.starts_with("plugins/"))
    };
    for member in members {
        if member.dir.starts_with("crates/") {
            for dep in member.deps.iter().filter(|d| is_plugin(d)) {
                problems.push(format!(
                    "{}: a shared crate must not depend on the plugin {dep}",
                    member.name
                ));
            }
        }
        let part = member
            .dir
            .split('/')
            .nth(1)
            .filter(|p| needs.contains_key(*p));
        let Some(part) = part else { continue };
        let listed = &needs[part];
        for dep in &member.deps {
            if needs.contains_key(dep) && dep != part && !listed.contains(dep) {
                problems.push(format!(
                    "{}: {part} depends on {dep}, which its \"Needs\" in docs/design/plugins.md \
                     does not list",
                    member.name
                ));
            }
        }
    }
}

/// The `[[plugin]]` tables of a manifest, by ID.
fn tables(text: &str) -> Result<BTreeMap<String, Value>> {
    let manifest: Table = toml::from_str(text)?;
    manifest
        .get("plugin")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|table| {
            let id = table.get("id").and_then(Value::as_str);
            Ok((
                id.context("a [[plugin]] table has no id")?.to_owned(),
                table.clone(),
            ))
        })
        .collect()
}

/// The permissions that a `[[plugin]]` table requests.
fn requested(table: &Value) -> BTreeSet<String> {
    table
        .get("permissions")
        .and_then(|p| p.get("request"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect()
}

/// The package `fallow` compiles the `plugin.rs` of every part.
fn included(needs: &Needs, lib: &str, problems: &mut Vec<String>) {
    for part in needs.keys().filter(|p| !APART.contains(&p.as_str())) {
        if !lib.contains(&format!("\"../../{part}/src/plugin.rs\"")) {
            problems.push(format!(
                "{ALL}src/lib.rs does not include the plugin of {part}"
            ));
        }
    }
}
