//! `.github/sdk.sh`, which gives the jobs of CI Minecraft's data, run against
//! a made-up SDK and a `cargo` that only notes what it was asked.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Result, ensure};

/// Answers `cargo metadata` with the SDK of the run, and `cargo xtask
/// extract-data` as the SDK does: it records a hash of the extraction.
const CARGO: &str = r#"#!/bin/sh
if [ "$1" = metadata ]; then
    printf '{"packages":[{"name":"orewyn-sdk","manifest_path":"%s"}]}\n' "$FAKE_SDK/crates/orewyn-sdk/Cargo.toml"
    exit
fi
mkdir -p data/vanilla/1.0
cat extract.rs | sha256sum | cut -d ' ' -f 1 > data/vanilla/1.0/extraction.sha256
"#;

fn write(path: &Path, text: &str) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    Ok(fs::write(path, text)?)
}

/// A checkout of the SDK whose extraction is `extraction`, for one Minecraft version.
fn sdk(dir: &Path, extraction: &str) -> Result<PathBuf> {
    write(&dir.join("extract.rs"), extraction)?;
    write(
        &dir.join("crates/orewyn-model/src/version.rs"),
        "pub const VERSION_NAME: &str = \"1.0\";\n",
    )?;
    write(
        &dir.join("crates/orewyn-model/src/extraction.rs"),
        "const SOURCES = sources![\n    \"../../../extract.rs\",\n];\n",
    )?;
    Ok(dir.to_path_buf())
}

/// Runs the script in `root` for the SDK commit `commit`, whose tool is kept
/// already, and gives the stamp of the data in the SDK's checkout.
fn run(root: &Path, commit: &str, sdk: &Path) -> Result<String> {
    write(&root.join(".cache/sdk/tool"), commit)?;
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/sdk.sh");
    let path = std::env::var("PATH")?;
    let status = Command::new("sh")
        .arg(script)
        .current_dir(root)
        .env("PATH", format!("{}:{path}", root.join("bin").display()))
        .env("SDK_COMMIT", commit)
        .env("GITHUB_PATH", root.join("github-path"))
        .env("FAKE_SDK", sdk)
        .status()?;
    ensure!(status.success(), "sdk.sh failed");
    Ok(fs::read_to_string(
        sdk.join("data/vanilla/1.0/extraction.sha256"),
    )?)
}

/// The stamps after three SDK commits, of which the last changes the extraction.
fn three_commits(root: &Path) -> Result<[String; 3]> {
    write(&root.join("bin/cargo"), CARGO)?;
    fs::set_permissions(root.join("bin/cargo"), fs::Permissions::from_mode(0o755))?;
    Ok([
        run(root, "a", &sdk(&root.join("a"), "one")?)?,
        run(root, "b", &sdk(&root.join("b"), "one")?)?,
        run(root, "c", &sdk(&root.join("c"), "two")?)?,
    ])
}

#[test]
fn kept_data_is_extracted_again_when_the_extraction_changed() {
    let root = std::env::temp_dir().join(format!("fallow-sdk-script-{}", std::process::id()));
    let stamps = three_commits(&root);
    let removed = fs::remove_dir_all(&root);
    assert!(
        matches!(&stamps, Ok([first, same, changed]) if first == same && same != changed),
        "{stamps:?}"
    );
    assert!(removed.is_ok(), "{removed:?}");
}
