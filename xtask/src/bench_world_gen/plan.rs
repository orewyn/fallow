//! The servers of one run, each with how it is started and where its samples go.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use super::build::{Built, build, commit};
use super::instance::{self, World};
use super::jars::{self, CHUNKY, PAPER, PAPER_BUILD, PAPER_VERSION};
use super::java::Java;
use super::options::{Options, Server};
use super::report::{self, Sample};
use crate::record::version;
use crate::sdk::{extract, sdk_checkout, vanilla_data};

enum Run {
    Fallow(Built),
    Java(Java),
}

/// One server of the run.
pub(super) struct Timed {
    pub(super) server: Server,
    run: Run,
    pub(super) results: PathBuf,
    pub(super) samples: Vec<Sample>,
}

impl Timed {
    /// Generates the world of `seed` in `folder`.
    pub(super) fn measure(&self, options: &Options, folder: &Path, seed: u64) -> Result<Sample> {
        match &self.run {
            Run::Fallow(built) => {
                let world = World {
                    generator: &options.generator,
                    seed,
                    size: options.size,
                    threads: options.threads,
                };
                instance::measure(built, folder, &world)
            }
            Run::Java(java) => java.measure(folder, seed, options.size),
        }
        .with_context(|| format!("seed {seed}, log in {}", folder.display()))
    }
}

/// Builds or downloads what each server needs, and reads the samples of earlier runs.
pub(super) fn prepare(root: &Path, options: &Options) -> Result<(Vec<Timed>, PathBuf)> {
    vanilla_data(root)?;
    let sdk = sdk_checkout(root)?;
    let orewyn = match &options.orewyn {
        Some(folder) => folder
            .canonicalize()
            .with_context(|| folder.display().to_string())?,
        None => sdk.clone(),
    };
    extract(&orewyn)?;
    let folder = root.join("target/bench-world-gen");
    std::fs::create_dir_all(&folder)?;
    let timed = options.servers.iter().map(|&server| {
        let (run, name) = match server {
            Server::Fallow => fallow(root, options, &sdk, &orewyn)?,
            Server::Vanilla | Server::Paper => java(&folder, options, server, &sdk)?,
        };
        let size = options.size;
        let results = folder.join(format!("{name}-{size}x{size}.jsonl"));
        let samples = report::read(&results)?;
        Ok(Timed {
            server,
            run,
            results,
            samples,
        })
    });
    Ok((timed.collect::<Result<_>>()?, folder))
}

fn fallow(root: &Path, options: &Options, sdk: &Path, orewyn: &Path) -> Result<(Run, String)> {
    let built = build(root, sdk, orewyn)?;
    let name = format!(
        "{}-{}-{}-{}t",
        commit(root)?,
        commit(orewyn)?,
        options.generator.replace([':', '/'], "-"),
        options.threads
    );
    Ok((Run::Fallow(built), name))
}

fn java(folder: &Path, options: &Options, server: Server, sdk: &Path) -> Result<(Run, String)> {
    let jars = folder.join("jars");
    let version = version(sdk)?;
    let (jar, chunky, name) = if server == Server::Paper {
        anyhow::ensure!(
            version == PAPER_VERSION,
            "the pinned Paper build serves Minecraft {PAPER_VERSION}, not {version}"
        );
        let chunky = jars::fetch(&CHUNKY, &jars)?;
        let workers = options.java_workers;
        let name = format!("paper-{version}-{PAPER_BUILD}-{workers}w");
        (jars::fetch(&PAPER, &jars)?, Some(chunky), name)
    } else {
        // Extracting the vanilla data downloads the server.
        let jar = sdk.join(format!(".cache/server-{version}.jar"));
        (jar, None, format!("vanilla-{version}"))
    };
    let java = Java {
        program: std::env::var("JAVA").unwrap_or_else(|_| "java".to_owned()),
        jar,
        chunky,
        workers: options.java_workers,
    };
    Ok((Run::Java(java), name))
}
