//! One world in a fresh server that fallow is compared with: vanilla with `/forceload`,
//! Paper with Chunky, or Pumpkin with `/forceload`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result};

use super::process::Process;
use super::report::Sample;
use super::square::Square;

mod forceload;
pub(super) mod pumpkin;

/// A server to compare with, and how it is run.
pub(super) enum Rival {
    Vanilla {
        /// The `java` that runs it.
        java: String,
        jar: PathBuf,
    },
    Paper {
        java: String,
        jar: PathBuf,
        /// The plugin that generates the area.
        chunky: PathBuf,
        /// The chunk worker threads.
        workers: u64,
    },
    Pumpkin {
        program: PathBuf,
    },
}

impl Rival {
    /// An empty server in `folder` for the world of `seed`.
    fn prepare(&self, folder: &Path, seed: u64) -> Result<()> {
        if folder.exists() {
            fs::remove_dir_all(folder)?;
        }
        fs::create_dir_all(folder)?;
        match self {
            Self::Vanilla { .. } => java_files(folder, seed)?,
            Self::Paper {
                chunky, workers, ..
            } => {
                java_files(folder, seed)?;
                fs::create_dir_all(folder.join("plugins"))?;
                fs::create_dir_all(folder.join("config"))?;
                fs::copy(chunky, folder.join("plugins/chunky.jar"))?;
                let paper = format!("chunk-system:\n  worker-threads: {workers}\n");
                fs::write(folder.join("config/paper-global.yml"), paper)?;
            }
            Self::Pumpkin { .. } => {
                fs::write(folder.join("pumpkin.toml"), pumpkin::config(seed))?;
            }
        }
        Ok(())
    }

    fn command(&self) -> Command {
        match self {
            Self::Vanilla { java, jar } | Self::Paper { java, jar, .. } => {
                let mut command = Command::new(java);
                command
                    .args(["-Xms4G", "-Xmx4G", "-jar"])
                    .arg(jar)
                    .arg("nogui");
                command
            }
            Self::Pumpkin { program } => Command::new(program),
        }
    }

    /// What the log says when the server takes commands.
    fn ready(&self) -> &'static str {
        match self {
            Self::Vanilla { .. } | Self::Paper { .. } => "Done (",
            Self::Pumpkin { .. } => "Started server; took",
        }
    }

    /// Generates the chunks of `square` of a new world in `folder`.
    pub(super) fn measure(&self, folder: &Path, seed: u64, square: Square) -> Result<Sample> {
        self.prepare(folder, seed)?;
        let mut command = self.command();
        command.current_dir(folder);
        let mut server = Process::start(&mut command, &folder.join("console.log"))?;
        server.wait_for(self.ready())?;
        // The work after the start is not part of the run.
        thread::sleep(Duration::from_secs(10));
        Sample::measure(&mut server, seed, |server| {
            if matches!(self, Self::Paper { .. }) {
                chunky(server, square)
            } else {
                forceload::generate(server, square)
            }
        })
    }
}

/// What vanilla and Paper read before they start.
fn java_files(folder: &Path, seed: u64) -> Result<()> {
    fs::write(folder.join("eula.txt"), "eula=true\n")?;
    fs::write(folder.join("server.properties"), properties(seed))?;
    Ok(())
}

fn properties(seed: u64) -> String {
    format!(
        "level-seed={seed}\nonline-mode=false\nserver-ip=127.0.0.1\nserver-port=0\n\
         pause-when-empty-seconds=-1\nmax-tick-time=-1\n"
    )
}

/// Has Chunky generate the square and says how many chunks it made: one more row and
/// column than asked for, as its square has an odd side.
fn chunky(server: &mut Process, square: Square) -> Result<u64> {
    let (centre, radius) = (square.centre(), square.radius());
    server.command(&format!("chunky world {}", square.dimension.id()))?;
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
