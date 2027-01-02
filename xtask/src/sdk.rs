//! The SDK's checkout of orewyn/orewyn. The test harness of the SDK reads
//! Minecraft's data from it, where git does not have it, so it is extracted
//! there first.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::check::cargo;

/// Extracts `data/vanilla/` into the SDK's checkout when it has no finished
/// extraction. It needs Java 25 or newer (`$JAVA` picks the binary) and the
/// network.
pub(crate) fn vanilla_data(root: &Path) -> Result<()> {
    let sdk = sdk_checkout(root)?;
    extract(&sdk)?;
    link_data(root, &sdk)
}

/// Extracts `data/vanilla/` into the Orewyn checkout `sdk` when it has none that is finished.
pub(crate) fn extract(sdk: &Path) -> Result<()> {
    if extracted(sdk) {
        return Ok(());
    }
    cargo(
        sdk,
        "vanilla data of Orewyn (once for each commit)",
        &["xtask", "extract-data"],
    )
}

/// Whether the SDK's checkout holds a finished extraction. `extract-data` writes
/// `extraction.sha256` last, so a folder without it stopped half way.
fn extracted(sdk: &Path) -> bool {
    fs::read_dir(sdk.join("data/vanilla")).is_ok_and(|entries| {
        entries
            .flatten()
            .any(|e| e.path().join("extraction.sha256").is_file())
    })
}

/// Gives the tests of a library, which read `data/` of this checkout, the data of the SDK.
/// The link is made again, so that it follows the SDK.
fn link_data(root: &Path, sdk: &Path) -> Result<()> {
    let link = root.join("data");
    if link.is_symlink() {
        fs::remove_file(&link)?;
    } else if link.exists() {
        return Ok(());
    }
    std::os::unix::fs::symlink(sdk.join("data"), link).context("linking data/")
}

/// The root of the orewyn/orewyn checkout that `orewyn-sdk` comes from.
pub(crate) fn sdk_checkout(root: &Path) -> Result<PathBuf> {
    let output = Command::new(env!("CARGO"))
        .current_dir(root)
        .args(["metadata", "--format-version", "1"])
        .output()
        .context("running cargo metadata")?;
    ensure!(output.status.success(), "cargo metadata failed");
    let metadata: Value = serde_json::from_slice(&output.stdout)?;
    let manifest = metadata
        .get("packages")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|p| p.get("name").and_then(Value::as_str) == Some("orewyn-sdk"))
        .and_then(|p| p.get("manifest_path")?.as_str())
        .context("no crate depends on orewyn-sdk")?;
    Path::new(manifest)
        .ancestors()
        .nth(3)
        .map(Path::to_path_buf)
        .context("orewyn-sdk is not in a crates/ folder")
}

#[cfg(test)]
mod script_tests;
#[cfg(test)]
mod workflow_tests;

#[cfg(test)]
mod tests {
    use super::*;

    /// What [`extracted`] says of an extraction before and after its stamp.
    fn before_and_after_the_stamp(sdk: &Path) -> Result<(bool, bool)> {
        let version = sdk.join("data/vanilla/1.0");
        fs::create_dir_all(&version)?;
        fs::write(version.join("version.json"), "{}")?;
        let before = extracted(sdk);
        fs::write(version.join("extraction.sha256"), "hash")?;
        let after = extracted(sdk);
        fs::remove_dir_all(sdk)?;
        Ok((before, after))
    }

    #[test]
    fn a_half_written_extraction_is_not_done() {
        let sdk = std::env::temp_dir().join(format!("fallow-sdk-{}", std::process::id()));
        assert_eq!(before_and_after_the_stamp(&sdk).ok(), Some((false, true)));
    }
}
