//! `cargo xtask record <part> --accept-eula`: plays the cases in
//! `plugins/<part>/tests/vanilla/cases` in the vanilla server and writes what it did to
//! `recordings` beside them. The server is only driven over its console and its saved
//! world, so the recordings say what vanilla does as seen from outside.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::sdk::{sdk_checkout, vanilla_data};
use crate::workspace_root;
use server::Server;

mod act;
mod containers;
mod items;
mod play;
mod player;
pub(crate) mod region;
mod server;
mod write;

pub(crate) fn run(args: &[String]) -> Result<()> {
    let part = args
        .first()
        .filter(|a| !a.starts_with("--"))
        .context("usage: cargo xtask record <part> --accept-eula")?;
    ensure!(
        args.iter().any(|a| a == "--accept-eula"),
        "the vanilla server needs the Minecraft EULA (https://aka.ms/MinecraftEULA); \
         pass --accept-eula to accept it"
    );
    let root = workspace_root();
    let tests = root.join("plugins").join(part).join("tests/vanilla");
    let cases = cases(&tests.join("cases"))?;
    vanilla_data(&root)?;
    let sdk = sdk_checkout(&root)?;
    let version = version(&sdk)?;
    let jar = sdk.join(format!(".cache/server-{version}.jar"));
    let java = std::env::var("JAVA").unwrap_or_else(|_| "java".to_owned());
    let reports = play::Reports {
        defaults: region::Defaults::read(&sdk, &version)?,
        names: items::Names::read(&sdk, &version)?,
    };
    fs::create_dir_all(tests.join("recordings"))?;
    for path in cases {
        let name = path.file_name().context("a case without a name")?;
        eprintln!("record: {}", name.display());
        let case: Value = serde_json::from_str(&fs::read_to_string(&path)?)?;
        // A world of its own for each case, so that nothing of another is left in it.
        let folder = root.join("target/record");
        let mut server = Server::start(&java, &jar, &folder)?;
        let played = play::play(&mut server, &reports, &case)?;
        server.stop()?;
        let command = format!("cargo xtask record {part} --accept-eula");
        let text = write::recording(&version, &command, &played);
        fs::write(tests.join("recordings").join(name), text)?;
    }
    Ok(())
}

fn cases(folder: &Path) -> Result<Vec<PathBuf>> {
    let mut cases = fs::read_dir(folder)
        .with_context(|| format!("no cases in {}", folder.display()))?
        .map(|entry| Ok(entry?.path()))
        .collect::<Result<Vec<_>>>()?;
    cases.sort();
    Ok(cases)
}

/// The version whose data the SDK extracted, which is the one its instance runs.
pub(crate) fn version(sdk: &Path) -> Result<String> {
    fs::read_dir(sdk.join("data/vanilla"))?
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .max()
        .context("no vanilla data")
}
