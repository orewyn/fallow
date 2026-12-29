//! The vanilla server, on a flat world of its own, driven over its console.

use std::fs;
use std::net::{SocketAddr, TcpListener};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use anyhow::{Context, Result, ensure};

use crate::bench_world_gen::process::Process;

/// A flat world, offline, on a free port, that does not pause while nobody is on it.
const PROPERTIES: &str = "level-type=minecraft\\:flat\nlevel-seed=1\nonline-mode=false\n\
    server-ip=127.0.0.1\nwhite-list=false\npause-when-empty-seconds=-1\n\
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
    process: Process,
    world: PathBuf,
    address: SocketAddr,
    sent: u64,
}

impl Server {
    pub(super) fn start(java: &str, jar: &Path, folder: &Path) -> Result<Self> {
        if folder.exists() {
            fs::remove_dir_all(folder)?;
        }
        fs::create_dir_all(folder)?;
        fs::write(folder.join("eula.txt"), "eula=true\n")?;
        // The server does not say which port it took for 0, so one is found for it.
        let address = TcpListener::bind(("127.0.0.1", 0))?.local_addr()?;
        let properties = format!("{PROPERTIES}server-port={}\n", address.port());
        fs::write(folder.join("server.properties"), properties)?;
        let child = Command::new(java)
            .current_dir(folder)
            .arg("-jar")
            .arg(jar)
            .arg("nogui")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .with_context(|| format!("running {java}"))?;
        let mut server = Self {
            process: Process::new(child, None)?,
            world: folder.join("world"),
            address,
            sent: 0,
        };
        server.wait_for("Done (")?;
        Ok(server)
    }

    /// Reads the log up to the line that holds `wanted`, and returns the lines before it.
    fn wait_for(&mut self, wanted: &str) -> Result<Vec<String>> {
        let mut before = Vec::new();
        let found = self.process.next_where(|line| {
            let hit = line.contains(wanted);
            if !hit {
                before.push(line.to_owned());
            }
            Ok(hit)
        })?;
        ensure!(
            found.is_some(),
            "the server ended before it said {wanted:?}:\n{}",
            before.join("\n")
        );
        Ok(before)
    }

    /// Runs a command and returns once the server has done it; fails when it refused it.
    pub(super) fn run(&mut self, command: &str) -> Result<()> {
        self.ask(command).map(drop)
    }

    /// As [`Self::run`], and returns what the server said meanwhile.
    pub(super) fn ask(&mut self, command: &str) -> Result<Vec<String>> {
        self.sent += 1;
        let marker = format!("recorded-{}", self.sent);
        self.process.command(&format!("{command}\nsay {marker}"))?;
        let said = self.wait_for(&marker)?;
        let refused = said
            .iter()
            .find(|line| REFUSALS.iter().any(|r| line.contains(r)));
        ensure!(refused.is_none(), "{command}: {refused:?}");
        Ok(said)
    }

    pub(super) fn address(&self) -> SocketAddr {
        self.address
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
        self.process.stop("the server did not exit cleanly")
    }
}
