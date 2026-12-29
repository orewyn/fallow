//! `cargo xtask client-check --accept-eula`: the real client visits the three dimensions
//! of a world that `fallow:world-gen` makes and keeps a screenshot of each step. The client
//! runs on a virtual display and is only watched: the instance moves it over its console,
//! so no program runs inside it (docs/guides/client-check.md).

use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::time::Duration;

use anyhow::{Result, bail, ensure};

use crate::bench_world_gen::build::build;
use crate::record::version;
use crate::sdk::{sdk_checkout, vanilla_data};
use crate::workspace_root;
use client::Client;
use display::Display;
use instance::Instance;

mod client;
mod display;
mod instance;
mod tour;

struct Options {
    /// How long the client gets to draw a place before its picture is taken.
    settle: Duration,
    /// The steps to take, by name; all when empty.
    only: Vec<String>,
}

fn options(args: &[String]) -> Result<Options> {
    let mut options = Options {
        settle: Duration::from_secs(60),
        only: Vec::new(),
    };
    let mut accepted = false;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--accept-eula" => accepted = true,
            "--settle" => match args.next() {
                Some(seconds) => options.settle = Duration::from_secs(seconds.parse()?),
                None => bail!("--settle needs seconds"),
            },
            name if !name.starts_with('-') => options.only.push(name.to_owned()),
            other => bail!("unknown option {other:?}"),
        }
    }
    ensure!(
        accepted,
        "the client needs the Minecraft EULA (https://aka.ms/MinecraftEULA); \
         pass --accept-eula to accept it"
    );
    Ok(options)
}

pub(crate) fn run(args: &[String]) -> Result<()> {
    let options = options(args)?;
    let steps = tour::steps(&options.only)?;
    let root = workspace_root();
    vanilla_data(&root)?;
    let sdk = sdk_checkout(&root)?;
    let built = build(&root, &sdk, &sdk)?;
    let java = std::env::var("JAVA").unwrap_or_else(|_| "java".to_owned());
    let client = Client::fetch(&root.join("target/client"), &version(&sdk)?)?;
    let folder = root.join("target/client-check");
    if folder.exists() {
        fs::remove_dir_all(&folder)?;
    }
    fs::create_dir_all(&folder)?;
    let mut instance = Instance::start(&built, &folder.join("instance"))?;
    let display = Display::start(&folder)?;
    let running = client.join(&java, &display, instance.port(), &folder)?;
    instance.joined()?;
    let mut results = Vec::new();
    for step in &steps {
        eprintln!("client-check: {}", step.name);
        let result = tour::visit(&mut instance, step).and_then(|()| {
            std::thread::sleep(options.settle);
            running.alive()?;
            display.screenshot(&folder.join(format!("{}.png", step.name)))
        });
        results.push((step.name, result.map_err(|e| format!("{e:#}"))));
    }
    running.stop();
    instance.stop()?;
    report(&folder, &results)
}

fn report(folder: &Path, results: &[(&str, Result<(), String>)]) -> Result<()> {
    let mut text = "# Client check\n\n| Step | Result | Screenshot |\n|---|---|---|\n".to_owned();
    for (name, result) in results {
        match result {
            Ok(()) => writeln!(text, "| {name} | taken | ![{name}]({name}.png) |")?,
            Err(why) => writeln!(text, "| {name} | **failed**: {why} | |")?,
        }
    }
    let path = folder.join("report.md");
    fs::write(&path, text)?;
    eprintln!("client-check: {}", path.display());
    let failed = results.iter().filter(|(_, r)| r.is_err()).count();
    ensure!(failed == 0, "{failed} of {} steps failed", results.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::options;

    #[test]
    fn the_client_runs_only_with_the_eula_accepted() {
        let args = ["spawn".to_owned()];
        assert!(options(&args).is_err());
        let args = ["--accept-eula".to_owned(), "spawn".to_owned()];
        assert!(options(&args).is_ok_and(|o| o.only == ["spawn"]));
    }
}
