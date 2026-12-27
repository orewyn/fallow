//! A server that is driven over its console, and what its process used, read from `/proc`.
#![allow(
    clippy::disallowed_types,
    reason = "a native developer tool that times a process, not a plugin"
)]

use std::fs::{self, File};
use std::io::{BufRead as _, BufReader, Lines, Write as _};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use anyhow::{Context, Result, bail, ensure};

/// The clock ticks of `/proc/<pid>/stat` in a second, fixed by the Linux ABI.
const TICKS_PER_SECOND: f64 = 100.0;

/// A running server. Dropping it kills the process.
pub(super) struct Process {
    child: Child,
    console: ChildStdin,
    output: Lines<BufReader<ChildStdout>>,
    log: File,
}

impl Drop for Process {
    fn drop(&mut self) {
        drop(self.child.kill());
        drop(self.child.wait());
    }
}

impl Process {
    /// Starts `command`, whose output goes to `log`.
    pub(super) fn start(command: &mut Command, log: &Path) -> Result<Self> {
        let log = File::create(log)?;
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(log.try_clone()?)
            .spawn()
            .with_context(|| format!("starting {}", command.get_program().display()))?;
        let console = child.stdin.take().context("no console")?;
        let output = child.stdout.take().context("no output")?;
        Ok(Self {
            child,
            console,
            output: BufReader::new(output).lines(),
            log,
        })
    }

    /// The next line of the log that holds one of `wanted`.
    pub(super) fn wait_for_any(&mut self, wanted: &[&str]) -> Result<String> {
        for line in &mut self.output {
            let line = line?;
            writeln!(self.log, "{line}")?;
            if wanted.iter().any(|w| line.contains(w)) {
                return Ok(line);
            }
            // A generator that traps too often is turned off, and no chunk follows.
            ensure!(!line.contains("a chunk step failed"), "{line}");
        }
        bail!("the server ended before it said {wanted:?}")
    }

    /// The next line of the log that holds `wanted`.
    pub(super) fn wait_for(&mut self, wanted: &str) -> Result<String> {
        self.wait_for_any(&[wanted])
    }

    pub(super) fn command(&mut self, line: &str) -> Result<()> {
        writeln!(self.console, "{line}")?;
        Ok(())
    }

    /// Stops the server and waits until it has saved and ended.
    pub(super) fn stop(&mut self) -> Result<()> {
        self.command("stop")?;
        for line in &mut self.output {
            writeln!(self.log, "{}", line?)?;
        }
        ensure!(
            self.child.wait()?.success(),
            "the server did not stop cleanly"
        );
        Ok(())
    }

    /// A file of `/proc` about the process.
    fn proc(&self, name: &str) -> Result<String> {
        let path = format!("/proc/{}/{name}", self.child.id());
        fs::read_to_string(&path).context(path)
    }

    /// User and system time of every thread so far, in seconds.
    pub(super) fn cpu_seconds(&self) -> Result<f64> {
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

    /// The largest resident memory of the process so far.
    pub(super) fn peak_mib(&self) -> Result<f64> {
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
