//! The commands that set where players appear: `/setworldspawn` and `/spawnpoint`.

use fallow_commands::{set_spawn_point, set_world_spawn};
use orewyn::prelude::*;

use super::players::targets;

/// `/setworldspawn`.
#[orewyn::plugin(id = "fallow:commands/setworldspawn")]
pub(crate) struct SetWorldSpawnCommand;

#[orewyn::handlers(id = "fallow:commands/setworldspawn")]
impl SetWorldSpawnCommand {
    /// Sets where players appear
    #[orewyn::command("setworldspawn [location:block_pos]", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn set_spawn(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        location: Option<[i32; 3]>,
    ) -> Result<(), Error> {
        let at = location.unwrap_or_else(|| standing(cmd));
        let said = set_world_spawn(ctx, cmd.world(), at)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}

/// `/spawnpoint`.
#[orewyn::plugin(id = "fallow:commands/spawnpoint")]
pub(crate) struct SpawnPointCommand;

#[orewyn::handlers(id = "fallow:commands/spawnpoint")]
impl SpawnPointCommand {
    /// Sets where players respawn
    #[orewyn::command(
        "spawnpoint [targets:players] [location:block_pos] [rotation:rotation]",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn set_spawn(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        who: Option<Vec<PlayerHandle>>,
        location: Option<[i32; 3]>,
        rotation: Option<[f32; 2]>,
    ) -> Result<(), Error> {
        let who = targets(cmd, who)?;
        let at = location.unwrap_or_else(|| standing(cmd));
        let [yaw, _pitch] = rotation.unwrap_or_default();
        let said = set_spawn_point(ctx, &who, cmd.world(), at, yaw)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}

/// The block that the source of a command is in.
fn standing(cmd: &Command) -> [i32; 3] {
    cmd.position().map(floored)
}

/// The block that holds a coordinate.
#[allow(
    clippy::cast_possible_truncation,
    reason = "a world is smaller than an i32"
)]
fn floored(at: f64) -> i32 {
    let block = at as i32;
    if f64::from(block) > at {
        block - 1
    } else {
        block
    }
}
