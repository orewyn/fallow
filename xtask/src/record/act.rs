//! The steps of a case that need no player.

use anyhow::{Context, Result, bail};
use serde_json::Value;

use super::play::{position, text, world};
use super::server::Server;

pub(super) fn act(server: &mut Server, step: &Value) -> Result<()> {
    done(server, step)?;
    // The test's instance ticks on while it looks, so a case lets the game take the ticks
    // that an action asks for before it is read.
    step["then"]
        .as_u64()
        .map_or(Ok(()), |ticks| server.step(ticks))
}

fn done(server: &mut Server, step: &Value) -> Result<()> {
    match text(step, "do")? {
        "step" => server.step(step["ticks"].as_u64().context("no ticks")?),
        "break" => {
            let [x, y, z] = world(position(step, "at")?);
            server.run(&format!("setblock {x} {y} {z} air destroy"))
        }
        "use" => use_item(server, step),
        "command" => server.run(text(step, "run")?),
        "set" => {
            let [x, y, z] = world(position(step, "at")?);
            let state = text(step, "state")?;
            server.run(&format!("setblock {x} {y} {z} {state}"))
        }
        "time" => server.run(&format!(
            "time set {}",
            step["at_time"].as_u64().context("no at_time")?
        )),
        other => bail!("the recorder does not know the step {other}"),
    }
}

/// A use on a face of a block, without a player: bone meal comes from a dispenser, and a block
/// is set at the face.
fn use_item(server: &mut Server, step: &Value) -> Result<()> {
    let against = position(step, "against")?;
    let face = text(step, "face")?;
    let item = text(step, "item")?;
    if item != "minecraft:bone_meal" {
        let offset = match face {
            "up" => [0, 1, 0],
            "down" => [0, -1, 0],
            "north" => [0, 0, -1],
            "south" => [0, 0, 1],
            "west" => [-1, 0, 0],
            "east" => [1, 0, 0],
            other => bail!("no face {other}"),
        };
        let [x, y, z] = world([0, 1, 2].map(|i| against[i] + offset[i]));
        return server.run(&format!("setblock {x} {y} {z} {item}"));
    }
    let [x, y, z] = world(against);
    // Beside the block, and powered from above, so that neither replaces what the case placed.
    let (dispenser, power) = (x - 1, y + 1);
    server.run(&format!(
        "setblock {dispenser} {y} {z} dispenser[facing=east]\
         {{Items:[{{Slot:0b,id:\"{item}\",count:1}}]}} strict"
    ))?;
    server.run(&format!("setblock {dispenser} {power} {z} redstone_block"))?;
    server.step(8)?;
    for y in [power, y] {
        server.run(&format!("setblock {dispenser} {y} {z} air strict"))?;
    }
    Ok(())
}
