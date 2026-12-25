//! Every crate of the workspace is held to the same lints: it inherits
//! `[workspace.lints]`. A crate with its own `clippy.toml` replaces the root
//! file, so it must repeat every line of it.

use std::fs;
use std::path::Path;

use anyhow::Result;
use toml::{Table, Value};

/// What is wrong with the `[lints]` of one member, if anything.
pub(super) fn problem(member: &str, manifest: &Table) -> Option<String> {
    let inherits = manifest
        .get("lints")
        .and_then(|l| l.get("workspace"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    (!inherits).then(|| format!("{member}: add `[lints]` with `workspace = true`"))
}

/// Adds the lines of the root `clippy.toml` that the member's own file leaves
/// out.
pub(super) fn check_clippy_file(root: &Path, dir: &str, problems: &mut Vec<String>) -> Result<()> {
    let own = root.join(dir).join("clippy.toml");
    if !own.exists() {
        return Ok(());
    }
    let shared = fs::read_to_string(root.join("clippy.toml"))?;
    problems.extend(missing_lines(dir, &shared, &fs::read_to_string(own)?));
    Ok(())
}

fn missing_lines(dir: &str, shared: &str, own: &str) -> Vec<String> {
    shared
        .lines()
        .filter(|line| !line.trim().is_empty() && !own.lines().any(|l| l == *line))
        .map(|line| format!("{dir}clippy.toml: repeat this line of the root file: {line}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(text: &str) -> Table {
        toml::from_str(text).unwrap()
    }

    #[test]
    fn a_member_must_inherit_the_workspace_lints() {
        assert_eq!(problem("a", &table("[lints]\nworkspace = true")), None);
        assert!(problem("a", &table("[package]\nname = \"a\"")).is_some());
        assert!(problem("a", &table("[lints.rust]\nunsafe_code = \"allow\"")).is_some());
    }

    #[test]
    fn a_crate_clippy_file_repeats_the_root() {
        let shared = "a = 1\nb = [\n  2,\n]\n";
        assert!(missing_lines("crates/a/", shared, "a = 1\nb = [\n  2,\n]\nc = 3\n").is_empty());
        assert_eq!(
            missing_lines("crates/a/", shared, "b = [\n  2,\n]\n").len(),
            1
        );
    }
}
