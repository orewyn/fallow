//! A plugin that admins run is built for speed. World generation that is built to be small,
//! or without `--release`, runs several times slower, and nothing else shows it: the output is
//! the same.

use std::fs;
use std::path::Path;

use anyhow::Result;
use toml::{Table, Value};

/// The command that builds the packages that an admin installs.
const BUILD: &str = "cargo orewyn build";

/// The compiler flag of the 128 bit SIMD of WebAssembly, which every host of the plugins runs.
const SIMD: &str = "target-feature=+simd128";

/// Reports a release profile or a plugin target that is not built for speed, and a README that tells a reader
/// to build without it.
pub(super) fn check(root: &Path, dirs: &[&str], problems: &mut Vec<String>) -> Result<()> {
    problems.extend(profile(&super::read(&root.join("Cargo.toml"))?));
    problems.extend(target(&super::read(&root.join(".cargo/config.toml"))?));
    for dir in std::iter::once(&"").chain(dirs) {
        let readme = root.join(dir).join("README.md");
        if readme.exists() {
            problems.extend(commands(dir, &fs::read_to_string(readme)?));
        }
    }
    Ok(())
}

/// Every package of the release profile has level 3. One level for all of them means that a new
/// dependency of a hot path cannot be left out.
fn profile(manifest: &Table) -> Vec<String> {
    let release = manifest.get("profile").and_then(|p| p.get("release"));
    let fast = |table: &Value| table.get("opt-level").and_then(Value::as_integer) == Some(3);
    let mut out = Vec::new();
    if !release.is_some_and(fast) {
        out.push("Cargo.toml: `[profile.release]` needs `opt-level = 3`".to_owned());
    }
    let packages = release.and_then(|r| r.get("package"));
    for (name, table) in packages.and_then(Value::as_table).into_iter().flatten() {
        if table.get("opt-level").is_some() && !fast(table) {
            out.push(format!(
                "Cargo.toml: `[profile.release.package.{name}]` lowers `opt-level`"
            ));
        }
    }
    out
}

/// The plugins are compiled with SIMD.
fn target(config: &Table) -> Option<String> {
    let flags = config
        .get("target")
        .and_then(|t| t.get("wasm32-wasip2"))
        .and_then(|t| t.get("rustflags"))
        .and_then(Value::as_array);
    let simd = flags.is_some_and(|f| f.iter().any(|f| f.as_str() == Some(SIMD)));
    (!simd).then(|| {
        format!(".cargo/config.toml: `[target.wasm32-wasip2]` needs `rustflags` with `{SIMD}`")
    })
}

/// The lines of a README that build packages without `--release`.
fn commands(dir: &str, readme: &str) -> Vec<String> {
    readme
        .lines()
        .flat_map(|line| line.split(BUILD).skip(1))
        // The rest of the command, up to the end of its code span.
        .filter(|rest| !rest.split('`').next().unwrap_or(rest).contains("--release"))
        .map(|_| format!("{dir}README.md: write `{BUILD} --release`"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(text: &str) -> Table {
        toml::from_str(text).unwrap()
    }

    #[test]
    fn the_release_profile_is_built_for_speed_throughout() {
        assert!(profile(&table("[profile.release]\nopt-level = 3")).is_empty());
        assert_eq!(
            profile(&table("[profile.release]\nopt-level = \"s\"")).len(),
            1
        );
        let lowered =
            "[profile.release]\nopt-level = 3\n[profile.release.package.a]\nopt-level = 1";
        assert_eq!(profile(&table(lowered)).len(), 1);
    }

    #[test]
    fn the_plugins_are_compiled_with_simd() {
        let flags = "[target.wasm32-wasip2]\nrustflags = [\"-C\", \"target-feature=+simd128\"]";
        assert!(target(&table(flags)).is_none());
        assert!(target(&table("[target.wasm32-wasip2]\nrustflags = []")).is_some());
        assert!(target(&table("")).is_some());
    }

    #[test]
    fn a_readme_builds_for_release() {
        assert!(commands("", "`cargo orewyn build --release` writes").is_empty());
        assert_eq!(
            commands("", "`cargo orewyn build` writes, `--release`").len(),
            1
        );
    }
}
