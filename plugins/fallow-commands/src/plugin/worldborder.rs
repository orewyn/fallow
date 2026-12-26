//! `/worldborder`.

use core::time::Duration;

use fallow_commands::{BorderChange, ask_world_border, change_world_border};
use orewyn::prelude::*;

/// `/worldborder`.
#[orewyn::plugin(id = "fallow:commands/worldborder")]
pub(crate) struct WorldBorderCommand;

#[orewyn::handlers(id = "fallow:commands/worldborder")]
impl WorldBorderCommand {
    /// Sets or asks the world border
    #[orewyn::command("worldborder get", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn get(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<Text, Error> {
        ask_world_border(ctx, cmd.world())
    }

    #[orewyn::command("worldborder add <distance:decimal> [time:duration]", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn add(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        distance: f64,
        time: Option<Duration>,
    ) -> Result<(), Error> {
        let change = BorderChange::Add(distance, time.unwrap_or_default());
        let said = change_world_border(ctx, cmd.world(), change)?;
        cmd.succeed(ctx, said);
        Ok(())
    }

    #[orewyn::command("worldborder set <distance:decimal> [time:duration]", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn set(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        distance: f64,
        time: Option<Duration>,
    ) -> Result<(), Error> {
        let change = BorderChange::Set(distance, time.unwrap_or_default());
        let said = change_world_border(ctx, cmd.world(), change)?;
        cmd.succeed(ctx, said);
        Ok(())
    }

    #[orewyn::command("worldborder center <pos:vec2>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn center(&mut self, ctx: &mut Ctx, cmd: &Command, pos: [f64; 2]) -> Result<(), Error> {
        let said = change_world_border(ctx, cmd.world(), BorderChange::Center(pos))?;
        cmd.succeed(ctx, said);
        Ok(())
    }

    #[orewyn::command("worldborder damage amount <damage:decimal>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn damage(&mut self, ctx: &mut Ctx, cmd: &Command, damage: f64) -> Result<(), Error> {
        let said = change_world_border(ctx, cmd.world(), BorderChange::Damage(damage))?;
        cmd.succeed(ctx, said);
        Ok(())
    }

    #[orewyn::command("worldborder damage buffer <distance:decimal>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn buffer(&mut self, ctx: &mut Ctx, cmd: &Command, distance: f64) -> Result<(), Error> {
        let said = change_world_border(ctx, cmd.world(), BorderChange::Buffer(distance))?;
        cmd.succeed(ctx, said);
        Ok(())
    }

    #[orewyn::command("worldborder warning distance <blocks:int(0..2147483647)>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn warn_distance(&mut self, ctx: &mut Ctx, cmd: &Command, blocks: i64) -> Result<(), Error> {
        let blocks = u32::try_from(blocks).unwrap_or(0);
        let said = change_world_border(ctx, cmd.world(), BorderChange::WarningBlocks(blocks))?;
        cmd.succeed(ctx, said);
        Ok(())
    }

    #[orewyn::command("worldborder warning time <time:duration>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn warn_time(&mut self, ctx: &mut Ctx, cmd: &Command, time: Duration) -> Result<(), Error> {
        let said = change_world_border(ctx, cmd.world(), BorderChange::WarningTime(time))?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}
