//! The vanilla server, on a flat world of its own, driven over its console.
#![allow(
    clippy::disallowed_types,
    reason = "a native developer tool that drives a process, not a plugin"
)]

use std::fs;
use std::io::{BufRead as _, BufReader, Lines, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};

/// A flat world, offline, on a free port, that does not pause while nobody is on it.
const PROPERTIES: &str = "level-type=minecraft\\:flat\nlevel-seed=1\nonline-mode=false\n\
    server-ip=127.0.0.1\nserver-port=0\npause-when-empty-seconds=-1\n\
    generate-structures=false\nview-distance=2\nsimulation-distance=2\n";

/// Lines that the console answers to a command that it did not understand or could not do.
const REFUSALS: [&str; 4] = [
    "Unknown or incomplete command",
    "Incorrect argument",
    "Expected ",
    "That position is not loaded",
];

/// A running server. Dropping it kills the process.
pub(super) struct Server {
    child: Child,
    console: ChildStdin,
    output: Lines<BufReader<ChildStdout>>,
    world: PathBuf,
    sent: u64,
}

impl Drop for Server {
    fn drop(&mut self) {
        drop(self.child.kill());
        drop(self.child.wait());
    }
}

impl Server {
    pub(super) fn start(java: &str, jar: &Path, folder: &Path) -> Result<Self> {
        if folder.exists() {
            fs::remove_dir_all(folder)?;
        }
        fs::create_dir_all(folder)?;
        fs::write(folder.join("eula.txt"), "eula=true\n")?;
        fs::write(folder.join("server.properties"), PROPERTIES)?;
        let mut child = Command::new(java)
            .current_dir(folder)
            .arg("-jar")
            .arg(jar)
            .arg("nogui")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .with_context(|| format!("running {java}"))?;
        let console = child.stdin.take().context("no console")?;
        let output = child.stdout.take().context("no output")?;
        let mut server = Self {
            child,
            console,
            output: BufReader::new(output).lines(),
            world: folder.join("world"),
            sent: 0,
        };
        server.wait_for("Done (")?;
        Ok(server)
    }

    /// Reads the log up to the line that holds `wanted`, and returns the lines before it.
    fn wait_for(&mut self, wanted: &str) -> Result<Vec<String>> {
        let mut before = Vec::new();
        for line in &mut self.output {
            let line = line?;
            if line.contains(wanted) {
                return Ok(before);
            }
            before.push(line);
        }
        bail!(
            "the server ended before it said {wanted:?}:\n{}",
            before.join("\n")
        )
    }

    /// Runs a command and returns once the server has done it; fails when it refused it.
    pub(super) fn run(&mut self, command: &str) -> Result<()> {
        self.sent += 1;
        let marker = format!("recorded-{}", self.sent);
        writeln!(self.console, "{command}\nsay {marker}")?;
        let said = self.wait_for(&marker)?;
        let refused = said
            .iter()
            .find(|line| REFUSALS.iter().any(|r| line.contains(r)));
        ensure!(refused.is_none(), "{command}: {refused:?}");
        Ok(())
    }

    /// Steps the frozen game by `ticks`.
    pub(super) fn step(&mut self, ticks: u64) -> Result<()> {
        self.run(&format!("tick step {ticks}"))?;
        // ponytail: waits well past the 50 ms of each tick. Upgrade path: poll `tick query`.
        std::thread::sleep(Duration::from_millis(200 + ticks * 60));
        Ok(())
    }

    /// Writes the world to disk and returns its folder.
    pub(super) fn saved(&mut self) -> Result<&Path> {
        self.run("save-all flush")?;
        Ok(&self.world)
    }

    pub(super) fn stop(mut self) -> Result<()> {
        writeln!(self.console, "stop")?;
        for line in &mut self.output {
            line?;
        }
        ensure!(
            self.child.wait()?.success(),
            "the server did not exit cleanly"
        );
        Ok(())
    }
}
