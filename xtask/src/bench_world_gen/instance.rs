//! One world in a fresh instance: its config and the `pregenerate` run over the
//! console.

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Result, ensure};

use super::FALLOW;
use super::build::Built;
use super::process::Process;
use super::report::Sample;
use super::square::Square;

/// The world to generate: the chunks of `square`.
pub(super) struct World<'a> {
    pub(super) generator: &'a str,
    pub(super) seed: u64,
    pub(super) square: Square,
    pub(super) threads: u64,
}

/// What a config approves for `fallow:world-gen`, so that the plugin starts.
pub(crate) const APPROVED: &str = "permissions.approved = [\"host:cache/use\", \
    \"host:old-chunks/read\", \"host:registry/read\", \"host:vanilla-data/read\"]";

fn config(data: &Path, world: &World) -> String {
    let World {
        generator,
        seed,
        square,
        threads,
    } = *world;
    let dimension = square.dimension.id();
    let limits = if generator == FALLOW {
        format!("[plugins.\"fallow:world-gen\"]\nraise-limits = true\n{APPROVED}\n")
    } else {
        String::new()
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
type = "{dimension}"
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
    let World { seed, square, .. } = *world;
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
    let (centre, radius, chunks) = (square.centre(), square.radius(), square.chunks());
    Sample::measure(&mut instance, seed, |instance| {
        instance.command(&format!("pregenerate start {radius} {centre} {centre}"))?;
        let finished = instance.wait_for("Finished pregenerating")?;
        ensure!(
            finished.contains(&format!("{chunks} of {chunks} chunks"))
                && !finished.contains("failed"),
            "not every chunk was generated: {finished}"
        );
        Ok(chunks)
    })
}

/// The permissions that the manifest of `fallow:world-gen` requests.
#[cfg(test)]
pub(crate) fn requested() -> Vec<String> {
    let manifest = include_str!("../../../plugins/fallow-world-gen/orewyn.toml");
    let manifest = toml::from_str::<toml::Table>(manifest).unwrap_or_default();
    let request = manifest.get("plugin").and_then(|plugins| {
        plugins
            .get(0)?
            .get("permissions")?
            .get("request")?
            .as_array()
    });
    let asked = request.into_iter().flatten();
    asked
        .filter_map(|permission| permission.as_str().map(String::from))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::super::square::Dimension;
    use super::{FALLOW, Square, World, config, requested};

    /// The instance did not start: a plugin stays off until the config approves what it asks for.
    #[test]
    fn the_config_approves_every_permission_of_the_plugin() {
        let asked = requested();
        let written = config(
            Path::new("data"),
            &World {
                generator: FALLOW,
                seed: 1,
                square: Square {
                    dimension: Dimension::Nether,
                    from: 0,
                    size: 2,
                },
                threads: 0,
            },
        );
        assert!(written.contains("type = \"minecraft:the_nether\""));
        assert!(!asked.is_empty());
        for permission in asked {
            assert!(written.contains(&permission), "{permission}");
        }
    }
}
