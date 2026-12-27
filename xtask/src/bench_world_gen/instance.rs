//! One world in a fresh instance: its config and the `pregenerate` run over the
//! console.
#![allow(
    clippy::disallowed_types,
    reason = "a native developer tool that times a process, not a plugin"
)]

use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

use anyhow::{Result, ensure};

use super::FALLOW;
use super::build::Built;
use super::process::Process;
use super::report::Sample;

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
    let mut command = Command::new(&built.instance);
    command
        .current_dir(folder)
        .args(["--config", "orewyn.toml"]);
    let mut instance = Process::start(&mut command, &folder.join("instance.log"))?;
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
    instance.stop()?;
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
