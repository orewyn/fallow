//! The player in a case: letting it in, its steps and its effects.

use anyhow::{Result, bail};
use serde_json::Value;

use super::super::act::act;
use super::super::play::{position, text, world};
use super::super::server::Server;
use super::{NAME, Player};

/// Lets the player of a case in, where the tests put theirs.
pub(in super::super) fn join(server: &mut Server, player: &Value) -> Result<Player> {
    let joined = Player::join(server.address())?;
    let mode = player["gamemode"].as_str().unwrap_or("survival");
    let name = NAME;
    server.run(&format!("gamemode {mode} {name}"))?;
    // Ground to stand on, or vanilla takes the player for one that flies and kicks it.
    server.run("setblock 0 63 -4 stone strict")?;
    server.run(&format!("tp {name} 0.5 64 -3.5"))?;
    if let Some(levels) = player["levels"].as_u64() {
        server.run(&format!("experience add {name} {levels} levels"))?;
    }
    server.step(5)?;
    Ok(joined)
}

/// One step of a case with a player. The server takes what the player sends while it steps.
pub(in super::super) fn act_as(
    server: &mut Server,
    player: &mut Player,
    step: &Value,
) -> Result<()> {
    let name = NAME;
    match text(step, "do")? {
        "clear" => server.run(&format!("clear {name}"))?,
        "give" => server.run(&format!("give {name} {}", text(step, "item")?))?,
        "tp" => {
            let [x, y, z] = world(position(step, "to")?);
            let [x, z] = [x, z].map(|v| f64::from(v) + 0.5);
            server.run(&format!("tp {name} {x} {y} {z}"))?;
        }
        "use" => bail!("a case with a player gives it the item and clicks the block with it"),
        _ => {
            if !player.act(step, || Ok(world(position(step, "at")?)))? {
                return act(server, step);
            }
        }
    }
    server.step(5)
}

/// Which of `effects` the player has.
pub(in super::super) fn effects(server: &mut Server, effects: Vec<String>) -> Result<Vec<String>> {
    let name = NAME;
    let said = server.ask(&format!("data get entity {name} active_effects"))?;
    let said = said.join("\n");
    Ok(effects
        .into_iter()
        .filter(|effect| said.contains(&format!("\"minecraft:{effect}\"")))
        .collect())
}
