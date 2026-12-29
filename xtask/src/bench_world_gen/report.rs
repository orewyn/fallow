//! What one world cost, and the spread of that over the worlds.
#![allow(
    clippy::disallowed_types,
    reason = "a native developer tool that times a process, not a plugin"
)]

use std::fmt;
use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::time::Instant;

use anyhow::{Context, Result};
use serde_json::{Value, json};

use super::process::Process;

/// The measurement of one seed.
#[derive(Debug, Default)]
pub(super) struct Sample {
    pub(super) seed: u64,
    pub(super) chunks: u64,
    /// From the command until every chunk was generated.
    pub(super) seconds: f64,
    /// CPU time of the whole instance in that time.
    pub(super) cpu_seconds: f64,
    /// The largest resident memory of the instance.
    pub(super) peak_mib: f64,
    /// From `stop` until the process ended, which saves what is not saved yet.
    pub(super) stop_seconds: f64,
}

/// One number of a sample: its name and how it is read.
type Metric = (&'static str, fn(&Sample) -> f64);

const METRICS: [Metric; 6] = [
    ("chunks/s", Sample::speed),
    ("chunks/s with save", Sample::speed_with_save),
    ("CPU ms/chunk", Sample::cpu_ms),
    ("seconds", |s| s.seconds),
    ("peak MiB", |s| s.peak_mib),
    ("stop seconds", |s| s.stop_seconds),
];

impl Sample {
    /// Times `work`, which says how many chunks it made, on a server that is ready, and
    /// stops the server.
    pub(super) fn measure(
        server: &mut Process,
        seed: u64,
        work: impl FnOnce(&mut Process) -> Result<u64>,
    ) -> Result<Self> {
        let cpu_before = server.cpu_seconds()?;
        let started = Instant::now();
        let chunks = work(server)?;
        let seconds = started.elapsed().as_secs_f64();
        let cpu_seconds = server.cpu_seconds()? - cpu_before;
        let peak_mib = server.peak_mib()?;
        let stopping = Instant::now();
        server.stop("the server did not stop cleanly")?;
        Ok(Self {
            seed,
            chunks,
            seconds,
            cpu_seconds,
            peak_mib,
            stop_seconds: stopping.elapsed().as_secs_f64(),
        })
    }

    #[allow(
        clippy::cast_precision_loss,
        reason = "a world has far fewer than 2^52 chunks"
    )]
    fn count(&self) -> f64 {
        self.chunks as f64
    }

    fn speed(&self) -> f64 {
        self.count() / self.seconds
    }

    /// Chunks over the time until they were generated and the server had stopped.
    pub(super) fn speed_with_save(&self) -> f64 {
        self.count() / (self.seconds + self.stop_seconds)
    }

    fn cpu_ms(&self) -> f64 {
        self.cpu_seconds * 1000.0 / self.count()
    }

    pub(super) fn json(&self) -> Value {
        json!({
            "seed": self.seed,
            "chunks": self.chunks,
            "seconds": self.seconds,
            "cpu_seconds": self.cpu_seconds,
            "peak_mib": self.peak_mib,
            "stop_seconds": self.stop_seconds,
        })
    }

    fn parse(line: &str) -> Result<Self> {
        let value: Value = serde_json::from_str(line)?;
        let whole = |key: &str| value.get(key).and_then(Value::as_u64);
        let real = |key: &str| value.get(key).and_then(Value::as_f64);
        let parsed = || {
            Some(Self {
                seed: whole("seed")?,
                chunks: whole("chunks")?,
                seconds: real("seconds")?,
                cpu_seconds: real("cpu_seconds")?,
                peak_mib: real("peak_mib")?,
                stop_seconds: real("stop_seconds")?,
            })
        };
        parsed().with_context(|| format!("not a sample: {line}"))
    }
}

impl fmt::Display for Sample {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "seed {}:", self.seed)?;
        for (name, read) in METRICS {
            write!(f, " {:.1} {name},", read(self))?;
        }
        write!(f, " {} chunks", self.chunks)
    }
}

/// The samples of an earlier run, none when there was none.
pub(super) fn read(results: &Path) -> Result<Vec<Sample>> {
    if !results.exists() {
        return Ok(Vec::new());
    }
    fs::read_to_string(results)?
        .lines()
        .map(Sample::parse)
        .collect()
}

/// Adds `line` to the end of a results file.
pub(super) fn append(results: &Path, line: &Value) -> Result<()> {
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(results)?;
    writeln!(file, "{line}")?;
    Ok(())
}

/// The minimum, median, mean and maximum of each metric, as a Markdown table.
pub(super) fn summary(samples: &[Sample]) -> String {
    let mut lines = vec![
        format!("{} worlds", samples.len()),
        "| metric | min | median | mean | max |".to_owned(),
        "|---|---|---|---|---|".to_owned(),
    ];
    for (name, read) in METRICS {
        let mut values: Vec<f64> = samples.iter().map(read).collect();
        values.sort_by(f64::total_cmp);
        let [Some(min), Some(max)] = [values.first(), values.last()] else {
            continue;
        };
        let median = mean(&values[(values.len() - 1) / 2..=values.len() / 2]);
        let mean = mean(&values);
        lines.push(format!(
            "| {name} | {min:.1} | {median:.1} | {mean:.1} | {max:.1} |"
        ));
    }
    lines.join("\n")
}

/// The mean speed with save of the samples of these seeds.
pub(super) fn mean_speed(samples: &[Sample], seeds: &[u64]) -> Option<f64> {
    let of_seeds: Vec<f64> = samples
        .iter()
        .filter(|s| seeds.contains(&s.seed))
        .map(Sample::speed_with_save)
        .collect();
    (!of_seeds.is_empty()).then(|| mean(&of_seeds))
}

fn mean(values: &[f64]) -> f64 {
    #[allow(clippy::cast_precision_loss, reason = "a handful of values")]
    let count = values.len() as f64;
    values.iter().sum::<f64>() / count
}
