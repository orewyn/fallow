//! The instance that the client joins: three worlds of one folder, moved over the console.

use std::fs;
use std::net::TcpListener;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};

use crate::bench_world_gen::build::Built;
use crate::bench_world_gen::instance::APPROVED;
use crate::bench_world_gen::process::Process;

/// The name of the player that the client joins as.
pub(super) const PLAYER: &str = "Camera";

/// The seed of the world, so that every run visits the same places.
const SEED: u64 = 4242;

fn config(data: &Path, port: u16) -> String {
    let world = |name: &str, kind: &str| {
        format!(
            "[worlds.\"orewyn:{name}\"]\ntype = \"minecraft:{kind}\"\n\
             generator = \"fallow:world-gen\"\nlighting = \"vanilla:lighting\"\n\
             storage = \"vanilla:anvil\"\npath = \"world\"\nseed = \"{SEED}\"\n\
             game-mode = \"spectator\"\n\n"
        )
    };
    format!(
        "data-dir = \"{}\"\nbind = \"127.0.0.1\"\nport = {port}\nonline-mode = false\n\n\
         [plugins]\ndir = \"plugins\"\n\n\
         [plugins.\"fallow:world-gen\"]\nraise-limits = true\n\
         {APPROVED}\n\n\
         [worlds]\ndefault = \"orewyn:overworld\"\n\n{}{}{}",
        data.display(),
        world("overworld", "overworld"),
        world("nether", "the_nether"),
        world("end", "the_end"),
    )
}

pub(super) struct Instance {
    process: Process,
    port: u16,
}

impl Instance {
    pub(super) fn start(built: &Built, folder: &Path) -> Result<Self> {
        fs::create_dir_all(folder.join("plugins"))?;
        fs::copy(&built.package, folder.join("plugins/fallow-world-gen.wasm"))?;
        // A free port, as the client must be told where to join.
        let port = TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
        fs::write(folder.join("orewyn.toml"), config(&built.data, port))?;
        let mut command = Command::new(&built.instance);
        command
            .current_dir(folder)
            .args(["--config", "orewyn.toml"]);
        let mut process = Process::start(&mut command, &folder.join("instance.log"))?;
        process.wait_for("listening")?;
        Ok(Self { process, port })
    }

    pub(super) fn port(&self) -> u16 {
        self.port
    }

    pub(super) fn joined(&mut self) -> Result<()> {
        // ponytail: a client that never joins leaves this waiting. Upgrade path: read the
        // log on a thread and give up after some minutes.
        self.process.wait_for("logged in")?;
        Ok(())
    }

    /// Runs a command on the console and returns what it answered.
    pub(super) fn ask(&mut self, command: &str) -> Result<String> {
        self.process.command(command)?;
        self.process.wait_for("target=orewyn::console ")
    }

    /// Teleports the player, again for as long as the instance does not have them in a
    /// world yet: the client logs in some seconds before it is there.
    pub(super) fn teleport(&mut self, dimension: &str, to: &str) -> Result<()> {
        let command = format!("execute in minecraft:{dimension} run tp {PLAYER} {to}");
        for _ in 0..60 {
            let answer = self.ask(&command)?;
            if answer.contains("Teleported") {
                return Ok(());
            }
            ensure!(answer.contains("No entity"), "{command}: {answer}");
            std::thread::sleep(Duration::from_secs(2));
        }
        bail!("{PLAYER} did not get into the world")
    }

    /// Gives the player night vision, or takes it away. They must be in a world.
    pub(super) fn night_vision(&mut self, on: bool) -> Result<()> {
        let command = if on {
            format!("effect give {PLAYER} minecraft:night_vision infinite 0 true")
        } else {
            format!("effect clear {PLAYER}")
        };
        self.ask(&command)?;
        Ok(())
    }

    /// The position that `locate <what>` finds from the origin of `dimension`.
    pub(super) fn locate(&mut self, dimension: &str, what: &str) -> Result<[i32; 2]> {
        let answer = self.ask(&format!(
            "execute in minecraft:{dimension} positioned 0 64 0 run locate {what}"
        ))?;
        found(&answer).with_context(|| format!("locate {what}: {answer}"))
    }

    pub(super) fn stop(mut self) -> Result<()> {
        self.process.stop("the instance did not exit cleanly")
    }
}

/// The x and z of an answer of `locate`: `The nearest … is at [x, y, z] (…)`.
fn found(answer: &str) -> Result<[i32; 2]> {
    let (_, rest) = answer.split_once("is at [").context("nothing found")?;
    let (position, _) = rest.split_once(']').context("no position")?;
    let mut parts = position.split(", ");
    let (x, _, z) = (parts.next(), parts.next(), parts.next());
    let (x, z) = x.zip(z).context("no position")?;
    ensure!(parts.next().is_none(), "no position");
    Ok([x.parse()?, z.parse()?])
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{config, found};
    use crate::bench_world_gen::instance::requested;

    #[test]
    fn the_position_of_a_locate_answer_is_read() {
        let answer = "The nearest minecraft:village is at [-112, ~, 304] (324 blocks away)";
        assert_eq!(found(answer).ok(), Some([-112, 304]));
        assert!(found("Could not find a structure").is_err());
    }

    #[test]
    fn the_config_approves_every_permission_of_the_plugin() {
        let written = config(Path::new("data"), 1);
        let asked = requested();
        assert!(!asked.is_empty());
        for permission in asked {
            assert!(written.contains(&permission), "{permission}");
        }
    }

    #[test]
    fn the_config_has_the_three_dimensions() {
        let written = config(Path::new("data"), 1);
        for kind in ["overworld", "the_nether", "the_end"] {
            assert!(written.contains(&format!("type = \"minecraft:{kind}\"")));
        }
    }
}
