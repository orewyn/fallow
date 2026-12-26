//! An ADR is `ADR-NNNN-title.md`, and no two share a number. A new one takes
//! the next free number. Each repository numbers its own.
//! `.TEMPLATE.md` is not an ADR.
//!
//! "New" means a file that `docs/adr/` did not have where the branch left
//! `origin/main`. While main has no ADRs, none counts as new, so that the pull
//! request that brings the template keeps its ADRs.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::Result;

/// The file that a new ADR starts from.
const TEMPLATE: &str = ".TEMPLATE.md";

pub fn check(root: &Path, problems: &mut Vec<String>) -> Result<()> {
    let mut names = Vec::new();
    for entry in fs::read_dir(root.join("docs/adr"))? {
        names.push(entry?.file_name().to_string_lossy().into_owned());
    }
    names.retain(|name| name != TEMPLATE);
    problems.extend(name_problems(names, on_main(root)?.as_ref()));
    Ok(())
}

/// The ADR file names where the branch left `origin/main`, or `None` when
/// there is no `origin/main` to compare with.
fn on_main(root: &Path) -> Result<Option<BTreeSet<String>>> {
    let git = |args: &[&str]| -> Result<Option<String>> {
        let output = Command::new("git").current_dir(root).args(args).output()?;
        let text = String::from_utf8_lossy(&output.stdout).into_owned();
        Ok(output.status.success().then_some(text))
    };
    let Some(base) = git(&["merge-base", "origin/main", "HEAD"])? else {
        return Ok(None);
    };
    let tree = git(&["ls-tree", "--name-only", base.trim(), "docs/adr/"])?;
    Ok(tree.and_then(|paths| names_of(&paths)))
}

/// The file names in a listing of `docs/adr/`, or `None` when it is empty.
fn names_of(paths: &str) -> Option<BTreeSet<String>> {
    let names: BTreeSet<String> = paths
        .lines()
        .filter_map(|path| path.strip_prefix("docs/adr/"))
        .map(str::to_owned)
        .collect();
    (!names.is_empty()).then_some(names)
}

/// The problems of the file names, given the names that main has.
fn name_problems(mut names: Vec<String>, main: Option<&BTreeSet<String>>) -> Vec<String> {
    let is_new = |name: &str| main.is_some_and(|main| !main.contains(name));
    // Main's files first, so that the new file of a clash is the one to rename.
    names.sort_by_key(|name| (is_new(name), name.clone()));
    let mut next = names
        .iter()
        .filter_map(|name| parse(name))
        .max()
        .unwrap_or(0);
    let mut taken = BTreeSet::new();
    let mut problems = Vec::new();
    for name in &names {
        let Some(number) = parse(name) else {
            problems.push(format!(
                "docs/adr/{name}: name it ADR-NNNN-title.md, in lower case with hyphens after \
                 the number"
            ));
            continue;
        };
        if !taken.insert(number) {
            next += 1;
            problems.push(format!(
                "docs/adr/{name}: the number is taken; {next:04} is free"
            ));
        }
    }
    problems
}

/// The number of a well-formed ADR file name, `ADR-NNNN-title.md`.
fn parse(name: &str) -> Option<u32> {
    let rest = name.strip_prefix("ADR-")?.strip_suffix(".md")?;
    let (number, title) = rest.split_once('-')?;
    let digits = number.len() == 4 && number.bytes().all(|b| b.is_ascii_digit());
    let kebab = !title.is_empty()
        && title
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'.'));
    (digits && kebab).then(|| number.parse().ok()).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The problems of a branch that adds `new` to a main that has `main`.
    fn problems(main: &[&str], new: &[&str]) -> Vec<String> {
        let names = main.iter().chain(new).map(|n| (*n).to_owned()).collect();
        let main = main.iter().map(|n| (*n).to_owned()).collect();
        name_problems(names, Some(&main))
    }

    #[test]
    fn numbered_names_pass() {
        let new = ["ADR-0002-b-0.1.0.md"];
        assert_eq!(problems(&["ADR-0001-a.md"], &new), [""; 0]);
    }

    #[test]
    fn a_taken_number_is_told_a_free_one() {
        let found = problems(&["ADR-0002-z.md"], &["ADR-0002-a.md"]);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with("docs/adr/ADR-0002-a.md"), "{found:?}");
        assert!(found[0].contains("0003 is free"), "{found:?}");
    }

    #[test]
    fn a_badly_named_file_is_a_problem() {
        let new = [
            "notes.md",
            "0001-a.md",
            "i0473-a.md",
            "ADR-12-short.md",
            "ADR-0003-Upper.md",
        ];
        assert_eq!(problems(&[], &new).len(), new.len());
    }

    #[test]
    fn a_main_without_adrs_has_nothing_to_compare_with() {
        assert_eq!(names_of(""), None);
        let main = BTreeSet::from(["ADR-0001-a.md".to_owned()]);
        assert_eq!(names_of("docs/adr/ADR-0001-a.md\n"), Some(main));
    }
}
