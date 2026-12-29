//! A server that is driven over its console, and what its process used, read from `/proc`.

use std::fs::{self, File};
use std::io::{BufRead as _, BufReader, Lines, Write as _};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use anyhow::{Context, Result, ensure};

/// The clock ticks of `/proc/<pid>/stat` in a second, fixed by the Linux ABI.
const TICKS_PER_SECOND: f64 = 100.0;

/// A running server. Dropping it kills the process.
pub(crate) struct Process {
    child: Child,
    console: ChildStdin,
    output: Lines<BufReader<ChildStdout>>,
    /// Where each line that is read goes.
    log: Option<File>,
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
        let child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(log.try_clone()?)
            .spawn()
            .with_context(|| format!("starting {}", command.get_program().display()))?;
        Self::new(child, Some(log))
    }

    /// Drives `child`, whose input and output are pipes.
    pub(crate) fn new(mut child: Child, log: Option<File>) -> Result<Self> {
        let console = child.stdin.take().context("no console")?;
        let output = child.stdout.take().context("no output")?;
        Ok(Self {
            child,
            console,
            output: BufReader::new(output).lines(),
            log,
        })
    }

    /// The next line of the log that `found` accepts, none when the server ended.
    pub(crate) fn next_where(
        &mut self,
        mut found: impl FnMut(&str) -> Result<bool>,
    ) -> Result<Option<String>> {
        for line in &mut self.output {
            let line = line?;
            if let Some(log) = &mut self.log {
                writeln!(log, "{line}")?;
            }
            if found(&line)? {
                return Ok(Some(line));
            }
        }
        Ok(None)
    }

    /// The next line of the log that holds one of `wanted`.
    pub(super) fn wait_for_any(&mut self, wanted: &[&str]) -> Result<String> {
        let found = self.next_where(|line| {
            let hit = wanted.iter().any(|w| line.contains(w));
            // A generator that traps too often is turned off, and no chunk follows.
            ensure!(hit || !line.contains("a chunk step failed"), "{line}");
            Ok(hit)
        })?;
        found.with_context(|| format!("the server ended before it said {wanted:?}"))
    }

    /// The next line of the log that holds `wanted`.
    pub(super) fn wait_for(&mut self, wanted: &str) -> Result<String> {
        self.wait_for_any(&[wanted])
    }

    pub(crate) fn command(&mut self, line: &str) -> Result<()> {
        writeln!(self.console, "{line}")?;
        Ok(())
    }

    /// Stops the server and waits until it has saved and ended; `unclean` is the error when
    /// it failed.
    pub(crate) fn stop(&mut self, unclean: &'static str) -> Result<()> {
        self.command("stop")?;
        self.next_where(|_| Ok(false))?;
        ensure!(self.child.wait()?.success(), unclean);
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
