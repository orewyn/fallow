//! What a run of fallow needs: the release instance of an orewyn checkout, the release
//! package of the generator and the vanilla data.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};

use crate::check::cargo;

/// The files that every run of an instance needs.
pub(crate) struct Built {
    pub(crate) instance: PathBuf,
    pub(crate) package: PathBuf,
    pub(crate) data: PathBuf,
}

const INSTANCE: [&str; 2] = ["--bin", "orewyn"];
const CARGO_OREWYN: [&str; 5] = [
    "--bin",
    "cargo-orewyn",
    "--no-default-features",
    "--features",
    "cargo-orewyn",
];

/// Builds the instance of the orewyn checkout `orewyn`, and the package with the
/// `cargo orewyn` of `sdk`, the checkout that the generator is compiled against.
pub(crate) fn build(root: &Path, sdk: &Path, orewyn: &Path) -> Result<Built> {
    let pinned = root.join("target/bench-instance");
    let target = if sdk == orewyn {
        pinned.clone()
    } else {
        root.join("target/bench-orewyn")
    };
    release(orewyn, &target, "instance", &INSTANCE)?;
    release(sdk, &pinned, "cargo orewyn", &CARGO_OREWYN)?;
    let status = Command::new(pinned.join("release/cargo-orewyn"))
        .current_dir(root.join("plugins/fallow-world-gen"))
        .args(["orewyn", "build", "--release"])
        .status()
        .context("running cargo orewyn")?;
    ensure!(status.success(), "the package did not build");
    Ok(Built {
        instance: target.join("release/orewyn"),
        package: root.join("target/orewyn/fallow-world-gen.wasm"),
        data: orewyn.join("data/vanilla"),
    })
}

/// A release build of `checkout` in `target`, without what another commit left there.
fn release(checkout: &Path, target: &Path, what: &str, bins: &[&str]) -> Result<()> {
    let target_dir = target.display().to_string();
    let marker = target.join("sdk-commit");
    let current = commit(checkout)?;
    if built_from_another(&marker, &current) {
        for package in workspace_crates(checkout)? {
            let clean = [
                "clean",
                "--release",
                "--target-dir",
                &target_dir,
                "-p",
                &package,
            ];
            cargo(
                checkout,
                "removing the build of another orewyn commit",
                &clean,
            )?;
        }
    }
    let mut args = vec!["build", "-p", "orewyn"];
    args.extend(bins);
    args.extend(["--release", "--locked", "--target-dir", &target_dir]);
    cargo(checkout, what, &args)?;
    fs::write(&marker, &current)?;
    Ok(())
}

/// The names of the crates of an orewyn checkout, which are those of their folders.
fn workspace_crates(checkout: &Path) -> Result<Vec<String>> {
    let folder = checkout.join("crates");
    fs::read_dir(&folder)
        .with_context(|| folder.display().to_string())?
        .map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()))
        .collect()
}

/// Whether the target folder of `marker` may hold crates of another commit
/// than `commit`. Cargo takes the crates of a second checkout for those of the
/// first, as their paths in the workspace are the same, and can keep them.
fn built_from_another(marker: &Path, commit: &str) -> bool {
    let built = fs::read_to_string(marker).ok();
    built.as_deref() != Some(commit) && marker.parent().is_some_and(Path::exists)
}

/// The short commit of the checkout at `folder`.
pub(super) fn commit(folder: &Path) -> Result<String> {
    let output = Command::new("git")
        .current_dir(folder)
        .args(["rev-parse", "--short=10", "HEAD"])
        .output()
        .context("running git rev-parse")?;
    ensure!(output.status.success(), "git rev-parse failed");
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::built_from_another;

    /// A build of an older SDK commit was reused for a newer one, which then
    /// did not compile.
    #[test]
    fn a_build_of_another_commit_is_removed() {
        let target = std::env::temp_dir().join("fallow-bench-world-gen-marker");
        let marker = target.join("sdk-commit");
        drop(std::fs::remove_dir_all(&target));
        assert!(!built_from_another(&marker, "new"), "nothing built yet");
        assert!(std::fs::create_dir_all(&target).is_ok());
        assert!(
            built_from_another(&marker, "new"),
            "built from an unknown one"
        );
        assert!(std::fs::write(&marker, "old").is_ok());
        assert!(built_from_another(&marker, "new"));
        assert!(!built_from_another(&marker, "old"));
        drop(std::fs::remove_dir_all(&target));
    }
}
