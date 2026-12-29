//! Fallow depends on Orewyn and on no other product built on it
//! (`docs/design/boundary.md`). A manifest names a direct dependency; the lock
//! file also names those that a dependency brings.

use std::fs;
use std::path::{Component, Path, PathBuf};

use anyhow::Result;
use toml::{Table, Value};

use crate::standards::{deps, read};
use crate::workspace::Member;

/// Reports each dependency on another Orewyn product.
pub(super) fn check(root: &Path, members: &[Member], problems: &mut Vec<String>) -> Result<()> {
    let workspace = read(&root.join("Cargo.toml"))?;
    let shared = workspace
        .get("workspace")
        .and_then(|w| w.get("dependencies"))
        .and_then(Value::as_table);
    for (name, spec) in shared.into_iter().flatten() {
        problems.extend(problem("Cargo.toml", "", name, spec, members));
    }
    for member in members {
        let manifest = read(&root.join(&member.dir).join("Cargo.toml"))?;
        for (name, spec) in deps::all(&manifest) {
            problems.extend(problem(&member.name, &member.dir, name, spec, members));
        }
    }
    let lock = fs::read_to_string(root.join("Cargo.lock")).unwrap_or_default();
    problems.extend(locked(&toml::from_str(&lock)?));
    Ok(())
}

/// What is wrong with one dependency of the manifest in `dir`: a git source of
/// another product, or a path that is no member of this workspace.
fn problem(owner: &str, dir: &str, name: &str, spec: &Value, members: &[Member]) -> Option<String> {
    let git = spec.get("git").and_then(Value::as_str);
    let outside = spec.get("path").and_then(Value::as_str).filter(|path| {
        let target = normal(&Path::new(dir).join(path));
        !members.iter().any(|m| Path::new(&m.dir) == target)
    });
    let source = git.filter(|url| is_other_product(url)).or(outside)?;
    Some(format!(
        "{owner}: {name} comes from {source}: fallow depends on orewyn and no other product \
         (docs/design/boundary.md)"
    ))
}

fn locked(lock: &Table) -> impl Iterator<Item = String> {
    lock.get("package")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|package| {
            let source = package.get("source")?.as_str()?;
            is_other_product(source)
                .then(|| format!("Cargo.lock: a dependency comes from {source}, another product"))
        })
}

/// Whether `url` is a repository of Orewyn other than Orewyn itself.
fn is_other_product(url: &str) -> bool {
    let url = url.to_ascii_lowercase();
    let Some((_, rest)) = url.split_once("github.com") else {
        return false;
    };
    let Some(repository) = rest.trim_start_matches([':', '/']).strip_prefix("orewyn/") else {
        return false;
    };
    let name = repository.split(['/', '?', '#']).next().unwrap_or_default();
    name.trim_end_matches(".git") != "orewyn"
}

/// `path` without its `.` and `..`.
fn normal(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(spec: &str) -> Option<String> {
        let members = [Member {
            dir: "crates/fallow-fire/".to_owned(),
            ..Member::default()
        }];
        let table: Table = toml::from_str(&format!("a = {spec}")).unwrap();
        problem("x", "plugins/fallow/", "a", &table["a"], &members)
    }

    #[test]
    fn only_orewyn_itself_may_come_from_the_orewyn_repositories() {
        assert!(found("{ git = \"https://github.com/orewyn/orewyn\" }").is_none());
        assert!(found("{ git = \"https://github.com/orewyn/orewyn.git\" }").is_none());
        assert!(found("{ git = \"https://github.com/serde-rs/serde\" }").is_none());
        for product in ["satchel", "assay", "loft", "corbel", "lintel", "cooper"] {
            assert!(
                found(&format!(
                    "{{ git = \"https://github.com/orewyn/{product}\" }}"
                ))
                .is_some()
            );
        }
        assert!(found("{ git = \"ssh://git@github.com/Orewyn/satchel.git\" }").is_some());
        assert!(found("{ git = \"git@github.com:orewyn/loft\" }").is_some());
    }

    #[test]
    fn a_path_stays_among_the_members() {
        assert!(found("{ path = \"../../crates/fallow-fire\" }").is_none());
        assert!(found("{ path = \"../../../satchel/crates/satchel\" }").is_some());
    }

    #[test]
    fn a_product_that_a_dependency_brings_is_in_the_lock() {
        let lock = "[[package]]\nname = \"a\"\n\
                    source = \"git+https://github.com/orewyn/satchel#1\"\n\
                    [[package]]\nname = \"b\"\n\
                    source = \"git+https://github.com/orewyn/orewyn#1\"";
        assert_eq!(locked(&toml::from_str(lock).unwrap()).count(), 1);
    }
}
