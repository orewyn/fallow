//! `/summon`.

use fallow_commands::summon;
use orewyn::prelude::*;

/// `/summon`.
#[orewyn::plugin(id = "fallow:commands/summon")]
pub(crate) struct SummonCommand;

#[orewyn::handlers(id = "fallow:commands/summon")]
impl SummonCommand {
    /// Summons a mob or a lightning bolt
    #[orewyn::command(
        "summon <entity:resource(entity_type)> [pos:position] [data:nbt]",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn summon(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        entity: &str,
        pos: Option<Vec3>,
        data: Option<&str>,
    ) -> Result<(), Error> {
        let at = pos.unwrap_or_else(|| cmd.position());
        let said = summon(ctx, cmd.world(), entity, at, data)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}
