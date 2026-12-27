//! The jars of the Java servers, each pinned by its SHA-256 and downloaded once.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};
use sha2::{Digest as _, Sha256};

/// The version of Minecraft that the pinned Paper build serves.
pub(super) const PAPER_VERSION: &str = "26.4.1";
/// The pinned Paper build.
pub(super) const PAPER_BUILD: u32 = 92;

/// A file to download.
pub(super) struct Jar {
    name: &'static str,
    url: &'static str,
    sha256: &'static str,
}

pub(super) const PAPER: Jar = Jar {
    name: "paper-26.4.1-92.jar",
    url: "https://fill-data.papermc.io/v1/objects/e8771bf0b351d6c88977b00e019ce9f3a1c0ccbb7b0f2b42afefd99917cdceda/paper-26.4.1-92.jar",
    sha256: "e8771bf0b351d6c88977b00e019ce9f3a1c0ccbb7b0f2b42afefd99917cdceda",
};

/// The plugin that has Paper generate an area.
pub(super) const CHUNKY: Jar = Jar {
    name: "Chunky-Paper-1.5.123.jar",
    url: "https://cdn.modrinth.com/data/fALzjamp/versions/OHR5NWjD/Chunky-Paper-1.5.123.jar",
    sha256: "3666cb5fe003a977db0d4acc3519584d3a08f3ddb2d0dd9f92e99ca54e58dc3b",
};

/// The path of `jar` in `folder`, downloaded if it is not there.
pub(super) fn fetch(jar: &Jar, folder: &Path) -> Result<PathBuf> {
    let path = folder.join(jar.name);
    if path.exists() && checksum(&path)? == jar.sha256 {
        return Ok(path);
    }
    fs::create_dir_all(folder)?;
    let status = Command::new("curl")
        .args(["-sSfL", "--user-agent", "bench-world-gen", "-o"])
        .arg(&path)
        .arg(jar.url)
        .status()
        .context("running curl")?;
    ensure!(status.success(), "downloading {} failed", jar.url);
    let found = checksum(&path)?;
    ensure!(
        found == jar.sha256,
        "{}: SHA-256 is {found}, not {}",
        jar.name,
        jar.sha256
    );
    Ok(path)
}

fn checksum(path: &Path) -> Result<String> {
    let digest = Sha256::digest(fs::read(path)?);
    let mut hex = String::new();
    for byte in digest {
        write!(hex, "{byte:02x}")?;
    }
    Ok(hex)
}
