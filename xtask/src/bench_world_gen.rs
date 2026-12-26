//! `cargo xtask bench-world-gen`: how fast `fallow:world-gen` generates the
//! overworld in a release instance, over many seeds. It builds the instance of
//! the SDK commit in `Cargo.lock`, so instance and package always match.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};

use crate::check::cargo;
use crate::sdk::{sdk_checkout, vanilla_data};
use crate::workspace_root;
use report::Sample;

mod instance;
mod report;

/// The generator of fallow. Any other ID names one that the instance holds itself.
const FALLOW: &str = "fallow:world-gen";

/// What to measure.
struct Options {
    /// The generator of the world.
    generator: String,
    /// The first seed; the others follow it.
    first_seed: u64,
    /// How many seeds, one world each.
    seeds: u64,
    /// The side of the square of chunks of each world.
    size: u32,
    /// `tick.generation-threads` of the instance; 0 is its default.
    threads: u64,
}

impl Options {
    fn parse(args: &[String]) -> Result<Self> {
        let mut options = Self {
            generator: FALLOW.to_owned(),
            first_seed: 1,
            seeds: 50,
            size: 32,
            threads: 0,
        };
        for pair in args.chunks(2) {
            let [flag, value] = pair else {
                bail!("{pair:?} needs a value");
            };
            let number = || {
                value
                    .parse::<u64>()
                    .with_context(|| format!("{flag} {value}"))
            };
            match flag.as_str() {
                "--generator" => options.generator.clone_from(value),
                "--generation-threads" => options.threads = number()?,
                "--first-seed" => options.first_seed = number()?,
                "--seeds" => options.seeds = number()?,
                "--size" => options.size = u32::try_from(number()?)?,
                _ => bail!("unknown option {flag}"),
            }
        }
        // `pregenerate` names a square by a radius in blocks around a chunk
        // corner, so its side in chunks is even.
        ensure!(
            options.size >= 2 && options.size.is_multiple_of(2),
            "--size is an even number of chunks"
        );
        ensure!(options.seeds > 0, "--seeds is at least 1");
        Ok(options)
    }
}

/// The files that every run of an instance needs.
struct Built {
    instance: PathBuf,
    package: PathBuf,
    data: PathBuf,
}

pub(crate) fn run(args: &[String]) -> Result<()> {
    let options = Options::parse(args)?;
    let root = workspace_root();
    let built = build(&root)?;
    let folder = root.join("target/bench-world-gen");
    fs::create_dir_all(&folder)?;
    let results = folder.join(format!(
        "{}-{}-{}-{}x{}-{}t.jsonl",
        commit(&root)?,
        commit(&sdk_checkout(&root)?)?,
        options.generator.replace([':', '/'], "-"),
        options.size,
        options.size,
        options.threads
    ));
    // A run that was stopped goes on: a seed in the file is not measured again.
    let mut samples = report::read(&results)?;
    for seed in options.first_seed..options.first_seed + options.seeds {
        if samples.iter().any(|s| s.seed == seed) {
            continue;
        }
        let world = instance::World {
            generator: &options.generator,
            seed,
            size: options.size,
            threads: options.threads,
        };
        let sample = instance::measure(&built, &folder.join("run"), &world)
            .with_context(|| format!("seed {seed}, log in {}", folder.join("run").display()))?;
        eprintln!("{sample}");
        append(&results, &sample)?;
        samples.push(sample);
    }
    eprintln!("{}", report::summary(&samples));
    eprintln!("each seed: {}", results.display());
    Ok(())
}

fn append(results: &Path, sample: &Sample) -> Result<()> {
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(results)?;
    writeln!(file, "{}", sample.json())?;
    Ok(())
}

/// The release instance of the SDK's checkout, the release package of the
/// generator and the vanilla data.
fn build(root: &Path) -> Result<Built> {
    vanilla_data(root)?;
    let sdk = sdk_checkout(root)?;
    let target = root.join("target/bench-instance");
    let target_dir = target.display().to_string();
    let release = ["--release", "--locked", "--target-dir", &target_dir];
    let marker = target.join("sdk-commit");
    let sdk_commit = commit(&sdk)?;
    if built_from_another(&marker, &sdk_commit) {
        let mut clean = vec!["clean", "--release", "--target-dir", &target_dir];
        clean.extend(["-p", "orewyn", "-p", "orewyn-shared", "-p", "orewyn-macros"]);
        cargo(&sdk, "removing the build of another SDK commit", &clean)?;
    }
    let mut instance = vec!["build", "-p", "orewyn", "--bin", "orewyn"];
    instance.extend(release);
    cargo(&sdk, "instance", &instance)?;
    let mut tool = vec!["build", "-p", "orewyn", "--bin", "cargo-orewyn"];
    tool.extend(["--no-default-features", "--features", "cargo-orewyn"]);
    tool.extend(release);
    cargo(&sdk, "cargo orewyn", &tool)?;
    fs::write(&marker, &sdk_commit)?;
    let status = Command::new(target.join("release/cargo-orewyn"))
        .current_dir(root.join("plugins/fallow-world-gen"))
        .args(["orewyn", "build", "--release"])
        .status()
        .context("running cargo orewyn")?;
    ensure!(status.success(), "the package did not build");
    Ok(Built {
        instance: target.join("release/orewyn"),
        package: root.join("target/orewyn/fallow-world-gen.wasm"),
        data: sdk.join("data/vanilla"),
    })
}

/// Whether the target folder of `marker` may hold crates of another commit
/// than `commit`. Cargo takes the crates of a second checkout for those of the
/// first, as their paths in the workspace are the same, and can keep them.
fn built_from_another(marker: &Path, commit: &str) -> bool {
    let built = fs::read_to_string(marker).ok();
    built.as_deref() != Some(commit) && marker.parent().is_some_and(Path::exists)
}

/// The short commit of the checkout at `folder`.
fn commit(folder: &Path) -> Result<String> {
    let output = Command::new("git")
        .current_dir(folder)
        .args(["rev-parse", "--short=10", "HEAD"])
        .output()
        .context("running git rev-parse")?;
    ensure!(output.status.success(), "git rev-parse failed");
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::built_from_another;

    /// A build of an older SDK commit was reused for a newer one, which then
    /// did not compile.
    #[test]
    fn a_build_of_another_commit_is_removed() {
        let target = std::env::temp_dir().join("fallow-bench-world-gen-marker");
        let marker = target.join("sdk-commit");
        drop(std::fs::remove_dir_all(&target));
        assert!(!built_from_another(&marker, "new"), "nothing built yet");
        assert!(std::fs::create_dir_all(&target).is_ok());
        assert!(
            built_from_another(&marker, "new"),
            "built from an unknown one"
        );
        assert!(std::fs::write(&marker, "old").is_ok());
        assert!(built_from_another(&marker, "new"));
        assert!(!built_from_another(&marker, "old"));
        drop(std::fs::remove_dir_all(&target));
    }
}
