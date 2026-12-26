//! One world in a fresh instance: its config, the `pregenerate` run over the
//! console and what the process used, read from `/proc`.
#![allow(
    clippy::disallowed_types,
    reason = "a native developer tool that times a process, not a plugin"
)]

use std::fs::{self, File};
use std::io::{BufRead as _, BufReader, Lines, Write as _};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::Instant;

use anyhow::{Context, Result, bail, ensure};

use super::report::Sample;
use super::{Built, FALLOW};

/// The clock ticks of `/proc/<pid>/stat` in a second, fixed by the Linux ABI.
const TICKS_PER_SECOND: f64 = 100.0;

/// A running instance. Dropping it stops the process.
struct Instance {
    child: Child,
    console: ChildStdin,
    output: Lines<BufReader<ChildStdout>>,
    log: File,
}

impl Drop for Instance {
    fn drop(&mut self) {
        drop(self.child.kill());
        drop(self.child.wait());
    }
}

impl Instance {
    fn start(built: &Built, folder: &Path) -> Result<Self> {
        let log = File::create(folder.join("instance.log"))?;
        let mut child = Command::new(&built.instance)
            .current_dir(folder)
            .args(["--config", "orewyn.toml"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(log.try_clone()?)
            .spawn()
            .context("starting the instance")?;
        let console = child.stdin.take().context("no console")?;
        let output = child.stdout.take().context("no output")?;
        Ok(Self {
            child,
            console,
            output: BufReader::new(output).lines(),
            log,
        })
    }

    /// The next line of the log that holds `wanted`.
    fn wait_for(&mut self, wanted: &str) -> Result<String> {
        for line in &mut self.output {
            let line = line?;
            writeln!(self.log, "{line}")?;
            if line.contains(wanted) {
                return Ok(line);
            }
            // A generator that traps too often is turned off, and no chunk follows.
            ensure!(!line.contains("a chunk step failed"), "{line}");
        }
        bail!("the instance ended before it said {wanted:?}")
    }

    fn command(&mut self, line: &str) -> Result<()> {
        writeln!(self.console, "{line}")?;
        Ok(())
    }

    /// A file of `/proc` about the instance.
    fn proc(&self, name: &str) -> Result<String> {
        let path = format!("/proc/{}/{name}", self.child.id());
        fs::read_to_string(&path).context(path)
    }

    /// User and system time of every thread so far, in seconds.
    fn cpu_seconds(&self) -> Result<f64> {
        let stat = self.proc("stat")?;
        // The fields after the name, which may hold spaces: the state is the
        // third field of the file, the times are the 14th and 15th.
        let (_, fields) = stat.rsplit_once(')').context("stat has no name")?;
        let ticks: f64 = fields
            .split_whitespace()
            .skip(11)
            .take(2)
            .map(str::parse::<f64>)
            .sum::<Result<f64, _>>()?;
        Ok(ticks / TICKS_PER_SECOND)
    }

    fn peak_mib(&self) -> Result<f64> {
        let status = self.proc("status")?;
        let kib: f64 = status
            .lines()
            .find_map(|l| l.strip_prefix("VmHWM:"))
            .and_then(|v| v.split_whitespace().next())
            .context("status has no VmHWM")?
            .parse()?;
        Ok(kib / 1024.0)
    }
}

/// The world to generate: `size` by `size` chunks.
pub(super) struct World<'a> {
    pub(super) generator: &'a str,
    pub(super) seed: u64,
    pub(super) size: u32,
    pub(super) threads: u64,
}

fn config(data: &Path, world: &World) -> String {
    let World {
        generator,
        seed,
        threads,
        ..
    } = *world;
    let limits = if generator == FALLOW {
        concat!(
            "[plugins.\"fallow:world-gen\"]\nraise-limits = true\n",
            "permissions.approved = [\"host:cache/use\", \"host:old-chunks/read\", ",
            "\"host:vanilla-data/read\"]\n",
        )
    } else {
        ""
    };
    format!(
        r#"data-dir = "{}"
bind = "127.0.0.1"
port = 0
online-mode = false

[tick]
generation-threads = {threads}

[plugins]
dir = "plugins"

{limits}
[worlds."orewyn:world"]
generator = "{generator}"
lighting = "vanilla:lighting"
storage = "vanilla:anvil"
path = "world"
seed = "{seed}"
spawn = [0.5, 80.0, 0.5]
"#,
        data.display()
    )
}

/// Generates `world` in a new instance in `folder`, which is emptied first.
pub(super) fn measure(built: &Built, folder: &Path, world: &World) -> Result<Sample> {
    let World { seed, size, .. } = *world;
    if folder.exists() {
        fs::remove_dir_all(folder)?;
    }
    fs::create_dir_all(folder.join("plugins"))?;
    if world.generator == FALLOW {
        fs::copy(&built.package, folder.join("plugins/fallow-world-gen.wasm"))?;
    }
    fs::write(folder.join("orewyn.toml"), config(&built.data, world))?;
    let mut instance = Instance::start(built, folder)?;
    instance.wait_for("listening")?;
    // Around the block where four chunks meet, the square that ends one block
    // short on each side covers `size` chunks in each direction.
    let radius = size * 8 - 1;
    let centre = size * 8;
    let cpu_before = instance.cpu_seconds()?;
    let started = Instant::now();
    instance.command(&format!("pregenerate start {radius} {centre} {centre}"))?;
    let finished = instance.wait_for("Finished pregenerating")?;
    let seconds = started.elapsed().as_secs_f64();
    let cpu_seconds = instance.cpu_seconds()? - cpu_before;
    let peak_mib = instance.peak_mib()?;
    let chunks = u64::from(size) * u64::from(size);
    ensure!(
        finished.contains(&format!("{chunks} of {chunks} chunks")) && !finished.contains("failed"),
        "not every chunk was generated: {finished}"
    );
    let stopping = Instant::now();
    instance.command("stop")?;
    for line in &mut instance.output {
        writeln!(instance.log, "{}", line?)?;
    }
    ensure!(
        instance.child.wait()?.success(),
        "the instance did not stop cleanly"
    );
    Ok(Sample {
        seed,
        chunks,
        seconds,
        cpu_seconds,
        peak_mib,
        stop_seconds: stopping.elapsed().as_secs_f64(),
    })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{FALLOW, World, config};

    /// The instance did not start: a plugin stays off until the config approves what it asks for.
    #[test]
    fn the_config_approves_every_permission_of_the_plugin() {
        let manifest = include_str!("../../../plugins/fallow-world-gen/orewyn.toml");
        let request = manifest.lines().find(|line| line.starts_with("request = "));
        let asked = request.unwrap_or_default().split('"').skip(1).step_by(2);
        let written = config(
            Path::new("data"),
            &World {
                generator: FALLOW,
                seed: 1,
                size: 2,
                threads: 0,
            },
        );
        assert!(asked.clone().count() > 0);
        for permission in asked {
            assert!(written.contains(permission), "{permission}");
        }
    }
}
