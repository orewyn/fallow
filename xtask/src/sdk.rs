//! The SDK's checkout of orewyn/orewyn. The test harness of the SDK reads
//! Minecraft's data from it, where git does not have it, so it is extracted
//! there first.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::check::cargo;

/// Extracts `data/vanilla/` into the SDK's checkout when it has none. It needs
/// Java 25 or newer (`$JAVA` picks the binary) and the network.
pub(crate) fn vanilla_data(root: &Path) -> Result<()> {
    let sdk = sdk_checkout(root)?;
    let extracted = fs::read_dir(sdk.join("data/vanilla"))
        .is_ok_and(|entries| entries.flatten().any(|e| e.path().is_dir()));
    if !extracted {
        cargo(
            &sdk,
            "vanilla data of the SDK (once for each SDK commit)",
            &["xtask", "extract-data"],
        )?;
    }
    link_data(root, &sdk)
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
