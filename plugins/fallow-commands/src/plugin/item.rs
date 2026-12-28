//! `/item`.

#[path = "item/args.rs"]
mod args;

use args::{block, entities, from, with};
use fallow_commands::{ItemChange, ItemJob, ItemRequest, ItemSlots};
use orewyn::cmd::Entity;
use orewyn::nbt_data::Tag;
use orewyn::prelude::*;

/// `/item`.
#[orewyn::plugin(id = "fallow:commands/item")]
#[derive(Default)]
pub(crate) struct ItemCommand {
    /// The commands that wait for what mobs wear, each with the player who sent it.
    waiting: Vec<(ItemJob, Option<PlayerHandle>)>,
}

impl ItemCommand {
    /// Runs the command, at once or when the data of its mobs arrives.
    fn run(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        target: ItemSlots,
        change: ItemChange,
    ) -> Result<(), Error> {
        let request = ItemRequest {
            world: cmd.world().into(),
            at: cmd.position(),
            target,
            change,
        };
        let job = ItemJob::new(ctx, request)?;
        if job.waits() {
            self.waiting.push((job, cmd.sender));
            return Ok(());
        }
        let (count, said) = job.finish(ctx)?;
        cmd.set_result(ctx, i32::try_from(count).unwrap_or(i32::MAX));
        cmd.succeed(ctx, said);
        Ok(())
    }
}

#[orewyn::handlers(id = "fallow:commands/item")]
impl ItemCommand {
    /// Puts an item in slots of a block
    #[orewyn::command(
        "item <mode:replace|fill|override> block <pos:block_pos> <slot:slots> with <item:item> [count:int(1..99)]",
        level = 2
    )]
    #[allow(clippy::too_many_arguments, reason = "one for each argument")]
    fn replace_block(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        mode: &str,
        pos: BlockPos,
        slot: &str,
        item: &str,
        count: Option<i64>,
    ) -> Result<(), Error> {
        let with = with(ctx, mode, item, count)?;
        self.run(ctx, cmd, block(pos, slot), with)
    }

    #[orewyn::command(
        "item <mode:replace|fill|override> entity <targets:entities> <slot:slots> with <item:item> [count:int(1..99)]",
        level = 2
    )]
    #[allow(clippy::too_many_arguments, reason = "one for each argument")]
    fn replace_entity(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        mode: &str,
        targets: Vec<Entity>,
        slot: &str,
        item: &str,
        count: Option<i64>,
    ) -> Result<(), Error> {
        let with = with(ctx, mode, item, count)?;
        self.run(ctx, cmd, entities(targets, slot), with)
    }

    #[orewyn::command(
        "item <mode:replace|fill|override> block <pos:block_pos> <slot:slots> from block <source:block_pos> \
         <source_slot:slots> [modifier:id]",
        level = 2
    )]
    #[allow(clippy::too_many_arguments, reason = "one for each argument")]
    fn block_from_block(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        mode: &str,
        pos: BlockPos,
        slot: &str,
        source: BlockPos,
        source_slot: &str,
        modifier: Option<&str>,
    ) -> Result<(), Error> {
        let change = from(mode, block(source, source_slot), modifier);
        self.run(ctx, cmd, block(pos, slot), change)
    }

    #[orewyn::command(
        "item <mode:replace|fill|override> block <pos:block_pos> <slot:slots> from entity <source:entities> \
         <source_slot:slots> [modifier:id]",
        level = 2
    )]
    #[allow(clippy::too_many_arguments, reason = "one for each argument")]
    fn block_from_entity(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        mode: &str,
        pos: BlockPos,
        slot: &str,
        source: Vec<Entity>,
        source_slot: &str,
        modifier: Option<&str>,
    ) -> Result<(), Error> {
        let change = from(mode, entities(source, source_slot), modifier);
        self.run(ctx, cmd, block(pos, slot), change)
    }

    #[orewyn::command(
        "item <mode:replace|fill|override> entity <targets:entities> <slot:slots> from block <source:block_pos> \
         <source_slot:slots> [modifier:id]",
        level = 2
    )]
    #[allow(clippy::too_many_arguments, reason = "one for each argument")]
    fn entity_from_block(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        mode: &str,
        targets: Vec<Entity>,
        slot: &str,
        source: BlockPos,
        source_slot: &str,
        modifier: Option<&str>,
    ) -> Result<(), Error> {
        let change = from(mode, block(source, source_slot), modifier);
        self.run(ctx, cmd, entities(targets, slot), change)
    }

    #[orewyn::command(
        "item <mode:replace|fill|override> entity <targets:entities> <slot:slots> from entity <source:entities> \
         <source_slot:slots> [modifier:id]",
        level = 2
    )]
    #[allow(clippy::too_many_arguments, reason = "one for each argument")]
    fn entity_from_entity(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        mode: &str,
        targets: Vec<Entity>,
        slot: &str,
        source: Vec<Entity>,
        source_slot: &str,
        modifier: Option<&str>,
    ) -> Result<(), Error> {
        let change = from(mode, entities(source, source_slot), modifier);
        self.run(ctx, cmd, entities(targets, slot), change)
    }

    #[orewyn::command(
        "item modify block <pos:block_pos> <slot:slots> <modifier:id>",
        level = 2
    )]
    fn modify_block(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        pos: BlockPos,
        slot: &str,
        modifier: &str,
    ) -> Result<(), Error> {
        let change = ItemChange::Modify(modifier.into());
        self.run(ctx, cmd, block(pos, slot), change)
    }

    #[orewyn::command(
        "item modify entity <targets:entities> <slot:slots> <modifier:id>",
        level = 2
    )]
    fn modify_entity(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        targets: Vec<Entity>,
        slot: &str,
        modifier: &str,
    ) -> Result<(), Error> {
        let change = ItemChange::Modify(modifier.into());
        self.run(ctx, cmd, entities(targets, slot), change)
    }

    /// Finishes the commands whose mobs have all been read. Their answer goes to the player
    /// who sent them, and else to the log: the console's answer has gone out already.
    #[orewyn::data_read]
    fn read(&mut self, ctx: &mut Ctx, reply: &Answer<Vec<Tag>>) {
        let Some(at) = self.waiting.iter_mut().position(|w| w.0.answer(reply)) else {
            return;
        };
        if self.waiting[at].0.waits() {
            return;
        }
        let (job, sender) = self.waiting.remove(at);
        let said = match job.finish(ctx) {
            Ok((_, said)) => said,
            Err(why) => Text::plain(why.to_string()).color("red"),
        };
        match sender {
            // The player can have left since.
            Some(player) => drop(ctx.tell_styled(player, &said)),
            None => ctx.info(said.plain_text()),
        }
    }
}
