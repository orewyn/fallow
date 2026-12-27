//! `cargo xtask bench-world-gen`: how fast `fallow:world-gen` generates the
//! overworld in a release instance, over many seeds, and how that and its world compare
//! with vanilla, Paper and Pumpkin. It builds the instance of the SDK commit in `Cargo.lock`, so
//! instance and package match, unless `--orewyn` names another checkout.

use std::fs;
use std::io::Write as _;
use std::path::Path;

use anyhow::Result;

use crate::workspace_root;
use compare::Comparison;
use options::{Options, Server};
use plan::Timed;
use report::Sample;

mod build;
mod compare;
mod instance;
mod jars;
mod options;
mod parity;
mod plan;
mod process;
mod report;
mod rival;

/// The generator of fallow. Any other ID names one that the instance holds itself.
const FALLOW: &str = "fallow:world-gen";

pub(crate) fn run(args: &[String]) -> Result<()> {
    let options = Options::parse(args)?;
    let root = workspace_root();
    let (mut timed, folder) = plan::prepare(&root, &options)?;
    let mut comparisons = comparisons(&options, &timed)?;
    let seeds: Vec<u64> = (options.first_seed..options.first_seed + options.seeds).collect();
    let run = folder.join("run");
    let defaults = options
        .parity
        .then(|| compare::defaults(&root))
        .transpose()?;
    for &seed in &seeds {
        // A comparison needs the worlds of both sides, so a missing one times them again.
        let missing: Vec<Server> = comparisons
            .iter()
            .filter(|c| !c.has(seed))
            .map(|c| c.server)
            .collect();
        for server in &mut timed {
            let compared = missing.contains(&server.server)
                || (server.server == Server::Fallow && !missing.is_empty());
            time(&options, server, &run, seed, compared)?;
        }
        if let Some(defaults) = &defaults {
            for comparison in comparisons
                .iter_mut()
                .filter(|c| missing.contains(&c.server))
            {
                comparison.add(&run, defaults, seed, options.size)?;
            }
        }
    }
    summarise(&timed, &comparisons, &seeds);
    Ok(())
}

fn comparisons(options: &Options, timed: &[Timed]) -> Result<Vec<Comparison>> {
    let ours = timed.iter().find(|t| t.server == Server::Fallow);
    let Some(ours) = ours.filter(|_| options.parity) else {
        return Ok(Vec::new());
    };
    timed
        .iter()
        .filter(|t| t.server != Server::Fallow)
        .map(|t| Comparison::read(&ours.results, &t.results, t.server))
        .collect()
}

/// Times one seed on one server, unless an earlier run did and its world is not needed.
/// A run that was stopped goes on: a seed in the file is not counted again.
fn time(
    options: &Options,
    server: &mut Timed,
    run: &Path,
    seed: u64,
    world_needed: bool,
) -> Result<()> {
    let name = server.server.name();
    let known = server.samples.iter().any(|s| s.seed == seed);
    if known && !world_needed {
        eprintln!("{name} seed {seed}: measured by an earlier run");
        return Ok(());
    }
    let sample = server.measure(options, &run.join(name), seed)?;
    if !known {
        eprintln!("{name} {sample}");
        append(&server.results, &sample)?;
        server.samples.push(sample);
    }
    Ok(())
}

fn summarise(timed: &[Timed], comparisons: &[Comparison], seeds: &[u64]) {
    for server in timed {
        eprintln!(
            "\n{}\n{}\neach seed: {}",
            server.server.name(),
            report::summary(&server.samples),
            server.results.display()
        );
    }
    let speed = |server: &Timed| report::mean_speed(&server.samples, seeds);
    let ours = timed.iter().find(|t| t.server == Server::Fallow);
    let others = timed.iter().filter(|t| t.server != Server::Fallow);
    for server in others {
        if let Some((ours, theirs)) = ours.and_then(speed).zip(speed(server)) {
            eprintln!(
                "\nfallow makes {:.2} times the chunks/s with save of {}",
                ours / theirs,
                server.server.name()
            );
        }
    }
    for comparison in comparisons {
        eprintln!(
            "against {}: {}",
            comparison.server.name(),
            comparison.total(seeds)
        );
    }
}

fn append(results: &Path, sample: &Sample) -> Result<()> {
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(results)?;
    writeln!(file, "{}", sample.json())?;
    Ok(())
}
