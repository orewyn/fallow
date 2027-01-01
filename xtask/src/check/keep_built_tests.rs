//! `.github/scripts/keep-built.sh`, which decides whether a job starts from the
//! build that it restored, run with a `du` that says the size.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

use anyhow::{Result, ensure};

fn succeeds(command: &mut Command) -> Result<()> {
    ensure!(command.status()?.success(), "{command:?} failed");
    Ok(())
}

/// Whether the restored build of `size` MB is still there after the script.
fn keeps(size: u64) -> Result<bool> {
    let root = std::env::temp_dir().join(format!("keep-built-{}-{size}", std::process::id()));
    let du = root.join("bin/du");
    fs::create_dir_all(root.join("bin"))?;
    fs::create_dir_all(root.join("target"))?;
    fs::write(&du, format!("#!/bin/sh\nprintf '{size}\\ttarget\\n'\n"))?;
    fs::set_permissions(&du, fs::Permissions::from_mode(0o755))?;
    fs::write(root.join("target/built"), "")?;
    succeeds(
        Command::new("git")
            .args(["init", "--quiet"])
            .current_dir(&root),
    )?;
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/scripts/keep-built.sh");
    let path = std::env::var("PATH")?;
    succeeds(
        Command::new("sh")
            .arg(script)
            .current_dir(&root)
            .env("PATH", format!("{}:{path}", root.join("bin").display())),
    )?;
    let kept = root.join("target/built").exists();
    fs::remove_dir_all(&root)?;
    Ok(kept)
}

/// 23,261 MB is what the build of main took when the script deleted every one.
#[test]
fn the_build_of_main_is_kept() {
    assert_eq!(keeps(23_261).ok(), Some(true));
}

#[test]
fn a_build_that_grew_too_large_is_deleted() {
    assert_eq!(keeps(40_000).ok(), Some(false));
}
