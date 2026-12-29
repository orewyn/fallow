//! The virtual display that the client draws on, its pictures and the processes on it.

use std::cell::RefCell;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use anyhow::{Context, Result, ensure};

/// A process that is killed when it is dropped.
pub(super) struct Running(RefCell<Child>);

impl Running {
    pub(super) fn new(child: Child) -> Self {
        Self(RefCell::new(child))
    }

    pub(super) fn alive(&self) -> Result<()> {
        let ended = self.0.borrow_mut().try_wait()?;
        ensure!(ended.is_none(), "the client ended, see client.log");
        Ok(())
    }

    pub(super) fn stop(self) {
        drop(self);
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        let child = self.0.get_mut();
        drop(child.kill());
        drop(child.wait());
    }
}

pub(super) struct Display {
    name: String,
    runtime_dir: PathBuf,
    _server: Running,
}

impl Display {
    pub(super) fn start(folder: &Path) -> Result<Self> {
        let runtime_dir = folder.join("xdg");
        fs::create_dir_all(&runtime_dir)?;
        fs::set_permissions(&runtime_dir, fs::Permissions::from_mode(0o700))?;
        // A number that a desktop or an earlier run of another checkout is unlikely to hold.
        let name = format!(":{}", 100 + std::process::id() % 900);
        let server = Command::new("Xvfb")
            .args([&name, "-screen", "0", "1280x720x24", "-nolisten", "tcp"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .context("running Xvfb (package xvfb)")?;
        let server = Running::new(server);
        std::thread::sleep(Duration::from_secs(2));
        server.alive().context("Xvfb did not start")?;
        Ok(Self {
            name,
            runtime_dir,
            _server: server,
        })
    }

    pub(super) fn name(&self) -> &str {
        &self.name
    }

    pub(super) fn runtime_dir(&self) -> &Path {
        &self.runtime_dir
    }

    pub(super) fn screenshot(&self, path: &Path) -> Result<()> {
        let status = Command::new("import")
            .env("DISPLAY", &self.name)
            .args(["-window", "root"])
            .arg(path)
            .status()
            .context("running import (package imagemagick)")?;
        ensure!(status.success(), "no screenshot");
        Ok(())
    }
}
