//! One world in a fresh Java server: vanilla with `/forceload`, or Paper with Chunky.
#![allow(
    clippy::disallowed_types,
    reason = "a native developer tool that times a process, not a plugin"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};

use super::process::Process;
use super::report::Sample;

mod forceload;

/// A Java server and how it is run.
pub(super) struct Java {
    pub(super) program: String,
    /// The server jar.
    pub(super) jar: PathBuf,
    /// The Chunky plugin of a Paper server; vanilla has none.
    pub(super) chunky: Option<PathBuf>,
    /// The chunk worker threads of a Paper server.
    pub(super) workers: u64,
}

impl Java {
    /// An empty server in `folder` for the world of `seed`.
    fn prepare(&self, folder: &Path, seed: u64) -> Result<()> {
        if folder.exists() {
            fs::remove_dir_all(folder)?;
        }
        fs::create_dir_all(folder.join("plugins"))?;
        fs::create_dir_all(folder.join("config"))?;
        fs::write(folder.join("eula.txt"), "eula=true\n")?;
        fs::write(folder.join("server.properties"), properties(seed))?;
        if let Some(chunky) = &self.chunky {
            fs::copy(chunky, folder.join("plugins/chunky.jar"))?;
            let paper = format!("chunk-system:\n  worker-threads: {}\n", self.workers);
            fs::write(folder.join("config/paper-global.yml"), paper)?;
        }
        Ok(())
    }

    /// Generates the `size` by `size` chunks from the origin of a new world in `folder`.
    pub(super) fn measure(&self, folder: &Path, seed: u64, size: u32) -> Result<Sample> {
        self.prepare(folder, seed)?;
        let mut command = Command::new(&self.program);
        command
            .current_dir(folder)
            .args(["-Xms4G", "-Xmx4G", "-jar"])
            .arg(&self.jar)
            .arg("nogui");
        let mut server = Process::start(&mut command, &folder.join("console.log"))?;
        server.wait_for("Done (")?;
        // The work after the start is not part of the run.
        thread::sleep(Duration::from_secs(10));
        let cpu_before = server.cpu_seconds()?;
        let started = Instant::now();
        let chunks = if self.chunky.is_some() {
            chunky(&mut server, size)?
        } else {
            forceload::generate(&mut server, size)?
        };
        let seconds = started.elapsed().as_secs_f64();
        let cpu_seconds = server.cpu_seconds()? - cpu_before;
        let peak_mib = server.peak_mib()?;
        let stopping = Instant::now();
        server.stop()?;
        Ok(Sample {
            seed,
            chunks,
            seconds,
            cpu_seconds,
            peak_mib,
            stop_seconds: stopping.elapsed().as_secs_f64(),
        })
    }
}

fn properties(seed: u64) -> String {
    format!(
        "level-seed={seed}\nonline-mode=false\nserver-ip=127.0.0.1\nserver-port=0\n\
         pause-when-empty-seconds=-1\nmax-tick-time=-1\n"
    )
}

/// Has Chunky generate the square and says how many chunks it made: one more row and
/// column than asked for, as its square has an odd side.
fn chunky(server: &mut Process, size: u32) -> Result<u64> {
    let (centre, radius) = (size * 8, size * 8 - 1);
    server.command("chunky shape square")?;
    server.command(&format!("chunky center {centre} {centre}"))?;
    server.command(&format!("chunky radius {radius}"))?;
    server.command("chunky start")?;
    let done = server.wait_for("Task finished")?;
    processed(&done).with_context(|| format!("no chunk count in {done:?}"))
}

fn processed(line: &str) -> Option<u64> {
    let (_, after) = line.split_once("Processed: ")?;
    after.split_whitespace().next()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::processed;

    #[test]
    fn the_chunk_count_of_chunky_is_read() {
        let line =
            "[Chunky] Task finished for minecraft:overworld. Processed: 4225 chunks (100.00%)";
        assert_eq!(processed(line), Some(4225));
        assert_eq!(processed("Task finished"), None);
    }
}
