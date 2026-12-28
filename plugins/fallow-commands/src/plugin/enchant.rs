//! `/enchant`.

use fallow_commands::{EnchantJob, EnchantRequest};
use orewyn::cmd::Entity;
use orewyn::nbt_data::Tag;
use orewyn::prelude::*;

use super::waiting::Waiting;

/// `/enchant`.
#[orewyn::plugin(id = "fallow:commands/enchant")]
#[derive(Default)]
pub(crate) struct EnchantCommand {
    waiting: Waiting<EnchantJob>,
}

#[orewyn::handlers(id = "fallow:commands/enchant")]
impl EnchantCommand {
    /// Enchants what players and mobs hold
    #[orewyn::command(
        "enchant <targets:entities> <enchantment:resource(enchantment)> [level:int(0..2147483647)]",
        level = 2
    )]
    fn enchant(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        targets: Vec<Entity>,
        enchantment: &str,
        level: Option<i64>,
    ) -> Result<(), Error> {
        let request = EnchantRequest {
            world: cmd.world().into(),
            targets,
            enchantment: enchantment.into(),
            level: level.and_then(|l| u32::try_from(l).ok()).unwrap_or(1),
        };
        let job = EnchantJob::new(ctx, request)?;
        self.waiting.run(ctx, cmd, job)
    }

    #[orewyn::data_read]
    fn read(&mut self, ctx: &mut Ctx, reply: &Answer<Vec<Tag>>) {
        self.waiting.read(ctx, reply);
    }
}
