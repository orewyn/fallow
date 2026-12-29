//! Pumpkin, built from a pinned commit, and its config for one world.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};

/// The pinned commit of Pumpkin.
const COMMIT: &str = "ecc07101cd10d38aa9b6e303f0c3924eca0298fa";
/// The version of Minecraft that commit serves.
pub(crate) const VERSION: &str = "26.4.1";

/// The name of the build in the results files.
pub(crate) fn build_name() -> String {
    format!("pumpkin-{}", &COMMIT[..10])
}

/// The path of the pinned Pumpkin, built in `folder` if it is not there.
pub(crate) fn fetch(folder: &Path) -> Result<PathBuf> {
    let root = folder.join(build_name());
    let program = root.join("bin/pumpkin");
    if program.exists() {
        return Ok(program);
    }
    eprintln!("building Pumpkin, which takes a while");
    // Pumpkin is built with the latest stable Rust, not with Fallow's toolchain.
    let status = Command::new("rustup")
        .args(["run", "stable", "cargo", "install", "--locked"])
        .args(["--git", "https://github.com/Pumpkin-MC/Pumpkin"])
        .args(["--rev", COMMIT, "pumpkin", "--root"])
        .arg(&root)
        .env_remove("CARGO")
        .env_remove("RUSTC")
        .env_remove("RUSTDOC")
        .status()
        .context("running rustup")?;
    ensure!(status.success(), "building Pumpkin failed");
    Ok(program)
}

/// `pumpkin.toml` for the world of `seed`: offline, on a free port, saved as Anvil with zlib,
/// the overworld alone, and nothing sent anywhere.
pub(super) fn config(seed: u64) -> String {
    format!(
        r#"seed = "{seed}"
allow_nether = false
allow_end = false

[networking.java]
address = "127.0.0.1:0"
online_mode = false
encryption = false

[networking.bedrock]
enabled = false

[telemetry]
enabled = false

[update_checker]
enabled = false

[world.chunk]
type = "anvil"

[world.chunk.compression]
algorithm = "ZLib"
level = 6
"#
    )
}
