//! `--parity`: the worlds of each seed compared, and the counts kept beside the samples.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::{Value, json};

use super::options::Server;
use super::parity::{self, Parity};
use crate::record::region::Defaults;
use crate::record::version;
use crate::sdk::sdk_checkout;

/// The comparison of Fallow with one other server.
pub(super) struct Comparison {
    pub(super) server: Server,
    results: PathBuf,
    done: Vec<(u64, Parity)>,
}

impl Comparison {
    /// Reads what was compared before, from a file named after both sides.
    pub(super) fn read(ours: &Path, theirs: &Path, server: Server) -> Result<Self> {
        let stem = |path: &Path| {
            path.file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        };
        let name = format!("parity-{}-{}.jsonl", stem(ours), stem(theirs));
        let results = ours.with_file_name(name);
        let text = fs::read_to_string(&results).unwrap_or_default();
        let done = text.lines().map(parse).collect::<Result<_>>()?;
        Ok(Self {
            server,
            results,
            done,
        })
    }

    pub(super) fn has(&self, seed: u64) -> bool {
        self.done.iter().any(|(done, _)| *done == seed)
    }

    /// Compares the worlds that the two servers left in `run`.
    pub(super) fn add(
        &mut self,
        run: &Path,
        defaults: &Defaults,
        seed: u64,
        size: u32,
    ) -> Result<()> {
        let world = |server: Server| run.join(server.name()).join("world");
        let parity =
            parity::compare(&world(Server::Fallow), &world(self.server), defaults, size)
                .with_context(|| format!("seed {seed}, comparing with {}", self.server.name()))?;
        eprintln!("seed {seed} against {}: {parity}", self.server.name());
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.results)?;
        let line = json!({
            "seed": seed,
            "blocks": parity.blocks,
            "same_block": parity.same_block,
            "same_state": parity.same_state,
            "biomes": parity.biomes,
            "same_biome": parity.same_biome,
        });
        writeln!(file, "{line}")?;
        self.done.push((seed, parity));
        Ok(())
    }

    /// The counts of these seeds added up.
    pub(super) fn total(&self, seeds: &[u64]) -> Parity {
        let of_run = self.done.iter().filter(|(seed, _)| seeds.contains(seed));
        of_run.fold(Parity::default(), |mut total, (_, parity)| {
            total.merge(parity);
            total
        })
    }
}

fn parse(line: &str) -> Result<(u64, Parity)> {
    let value: Value = serde_json::from_str(line)?;
    let count = |key: &str| {
        let found = value.get(key).and_then(Value::as_u64);
        found.with_context(|| format!("not a comparison: {line}"))
    };
    let parity = Parity {
        blocks: count("blocks")?,
        same_block: count("same_block")?,
        same_state: count("same_state")?,
        biomes: count("biomes")?,
        same_biome: count("same_biome")?,
    };
    Ok((count("seed")?, parity))
}

/// The default block states of the version that the servers run.
pub(super) fn defaults(root: &Path) -> Result<Defaults> {
    let sdk = sdk_checkout(root)?;
    let report = format!("data/vanilla/{}/reports/blocks.json", version(&sdk)?);
    Defaults::read(&sdk.join(report))
}
