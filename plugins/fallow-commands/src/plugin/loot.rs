//! `/loot`.

use fallow_commands::{LootJob, LootRequest, LootSource, LootTarget};
use orewyn::cmd::Entity;
use orewyn::nbt_data::Tag;
use orewyn::prelude::*;

/// `/loot`.
#[orewyn::plugin(id = "fallow:commands/loot")]
#[derive(Default)]
pub(crate) struct LootCommand {
    /// The commands that wait for the data of a mob, each with the player who sent it.
    waiting: Vec<(LootJob, Option<PlayerHandle>)>,
}

impl LootCommand {
    /// Runs the command, at once or when the data of its mob arrives.
    fn run(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        target: LootTarget,
        source: LootSource,
    ) -> Result<(), Error> {
        let request = LootRequest {
            world: cmd.world().into(),
            at: cmd.position(),
            executor: cmd.executor().cloned(),
            source,
            target,
        };
        let job = LootJob::new(ctx, request)?;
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

fn count(count: i64) -> Option<u32> {
    u32::try_from(count).ok()
}

/// Every target with every source: a command pattern is a tree of the client, so each pair
/// is a method of its own.
macro_rules! loot_commands {
    ($($name:ident $pattern:literal ($($arg:ident: $type:ty),*) => $target:expr, $source:expr;)*) => {
        #[orewyn::handlers(id = "fallow:commands/loot")]
        impl LootCommand {
            $(
                /// Rolls a loot table
                #[orewyn::command($pattern, level = 2)]
                #[allow(clippy::too_many_arguments, reason = "one for each argument")]
                fn $name(&mut self, ctx: &mut Ctx, cmd: &Command, $($arg: $type),*) -> Result<(), Error> {
                    self.run(ctx, cmd, $target, $source)
                }
            )*

            /// Finishes the commands whose mob has been read. Their answer goes to the
            /// player who sent them, and else to the log: the console's answer has gone
            /// out already.
            #[orewyn::data_read]
            fn read(&mut self, ctx: &mut Ctx, reply: &Answer<Vec<Tag>>) {
                let Some(at) = self.waiting.iter_mut().position(|w| w.0.answer(reply)) else {
                    return;
                };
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
    };
}

loot_commands! {
    give_table "loot give <players:players> loot <table:id>"
        (players: Vec<PlayerHandle>, table: &str)
        => LootTarget::Give(players),
        LootSource::Table(table.into());
    give_kill "loot give <players:players> kill <target:entity>"
        (players: Vec<PlayerHandle>, target: Entity)
        => LootTarget::Give(players),
        LootSource::Kill(target);
    give_mine "loot give <players:players> mine <pos:block_pos> [tool:text]"
        (players: Vec<PlayerHandle>, pos: BlockPos, tool: Option<&str>)
        => LootTarget::Give(players),
        LootSource::Mine { at: pos, tool: tool.map(Into::into) };
    give_fish "loot give <players:players> fish <table:id> <pos:block_pos> [tool:text]"
        (players: Vec<PlayerHandle>, table: &str, pos: BlockPos, tool: Option<&str>)
        => LootTarget::Give(players),
        LootSource::Fish { table: table.into(), at: pos, tool: tool.map(Into::into) };
    insert_table "loot insert <to:block_pos> loot <table:id>"
        (to: BlockPos, table: &str)
        => LootTarget::Insert(to),
        LootSource::Table(table.into());
    insert_kill "loot insert <to:block_pos> kill <target:entity>"
        (to: BlockPos, target: Entity)
        => LootTarget::Insert(to),
        LootSource::Kill(target);
    insert_mine "loot insert <to:block_pos> mine <pos:block_pos> [tool:text]"
        (to: BlockPos, pos: BlockPos, tool: Option<&str>)
        => LootTarget::Insert(to),
        LootSource::Mine { at: pos, tool: tool.map(Into::into) };
    insert_fish "loot insert <to:block_pos> fish <table:id> <pos:block_pos> [tool:text]"
        (to: BlockPos, table: &str, pos: BlockPos, tool: Option<&str>)
        => LootTarget::Insert(to),
        LootSource::Fish { table: table.into(), at: pos, tool: tool.map(Into::into) };
    spawn_table "loot spawn <to:position> loot <table:id>"
        (to: Vec3, table: &str)
        => LootTarget::Spawn(to),
        LootSource::Table(table.into());
    spawn_kill "loot spawn <to:position> kill <target:entity>"
        (to: Vec3, target: Entity)
        => LootTarget::Spawn(to),
        LootSource::Kill(target);
    spawn_mine "loot spawn <to:position> mine <pos:block_pos> [tool:text]"
        (to: Vec3, pos: BlockPos, tool: Option<&str>)
        => LootTarget::Spawn(to),
        LootSource::Mine { at: pos, tool: tool.map(Into::into) };
    spawn_fish "loot spawn <to:position> fish <table:id> <pos:block_pos> [tool:text]"
        (to: Vec3, table: &str, pos: BlockPos, tool: Option<&str>)
        => LootTarget::Spawn(to),
        LootSource::Fish { table: table.into(), at: pos, tool: tool.map(Into::into) };
    block_table "loot replace block <to:block_pos> <slot:slot> loot <table:id>"
        (to: BlockPos, slot: &str, table: &str)
        => LootTarget::ReplaceBlock { at: to, slot: slot.into(), count: None },
        LootSource::Table(table.into());
    block_kill "loot replace block <to:block_pos> <slot:slot> kill <target:entity>"
        (to: BlockPos, slot: &str, target: Entity)
        => LootTarget::ReplaceBlock { at: to, slot: slot.into(), count: None },
        LootSource::Kill(target);
    block_mine "loot replace block <to:block_pos> <slot:slot> mine <pos:block_pos> [tool:text]"
        (to: BlockPos, slot: &str, pos: BlockPos, tool: Option<&str>)
        => LootTarget::ReplaceBlock { at: to, slot: slot.into(), count: None },
        LootSource::Mine { at: pos, tool: tool.map(Into::into) };
    block_fish "loot replace block <to:block_pos> <slot:slot> fish <table:id> <pos:block_pos> [tool:text]"
        (to: BlockPos, slot: &str, table: &str, pos: BlockPos, tool: Option<&str>)
        => LootTarget::ReplaceBlock { at: to, slot: slot.into(), count: None },
        LootSource::Fish { table: table.into(), at: pos, tool: tool.map(Into::into) };
    block_count_table "loot replace block <to:block_pos> <slot:slot> <count:int(0..2147483647)> loot <table:id>"
        (to: BlockPos, slot: &str, number: i64, table: &str)
        => LootTarget::ReplaceBlock { at: to, slot: slot.into(), count: count(number) },
        LootSource::Table(table.into());
    block_count_kill "loot replace block <to:block_pos> <slot:slot> <count:int(0..2147483647)> kill <target:entity>"
        (to: BlockPos, slot: &str, number: i64, target: Entity)
        => LootTarget::ReplaceBlock { at: to, slot: slot.into(), count: count(number) },
        LootSource::Kill(target);
    block_count_mine "loot replace block <to:block_pos> <slot:slot> <count:int(0..2147483647)> mine <pos:block_pos> [tool:text]"
        (to: BlockPos, slot: &str, number: i64, pos: BlockPos, tool: Option<&str>)
        => LootTarget::ReplaceBlock { at: to, slot: slot.into(), count: count(number) },
        LootSource::Mine { at: pos, tool: tool.map(Into::into) };
    block_count_fish "loot replace block <to:block_pos> <slot:slot> <count:int(0..2147483647)> fish <table:id> <pos:block_pos> [tool:text]"
        (to: BlockPos, slot: &str, number: i64, table: &str, pos: BlockPos, tool: Option<&str>)
        => LootTarget::ReplaceBlock { at: to, slot: slot.into(), count: count(number) },
        LootSource::Fish { table: table.into(), at: pos, tool: tool.map(Into::into) };
    entity_table "loot replace entity <targets:entities> <slot:slot> loot <table:id>"
        (targets: Vec<Entity>, slot: &str, table: &str)
        => LootTarget::ReplaceEntity { targets, slot: slot.into(), count: None },
        LootSource::Table(table.into());
    entity_kill "loot replace entity <targets:entities> <slot:slot> kill <target:entity>"
        (targets: Vec<Entity>, slot: &str, target: Entity)
        => LootTarget::ReplaceEntity { targets, slot: slot.into(), count: None },
        LootSource::Kill(target);
    entity_mine "loot replace entity <targets:entities> <slot:slot> mine <pos:block_pos> [tool:text]"
        (targets: Vec<Entity>, slot: &str, pos: BlockPos, tool: Option<&str>)
        => LootTarget::ReplaceEntity { targets, slot: slot.into(), count: None },
        LootSource::Mine { at: pos, tool: tool.map(Into::into) };
    entity_fish "loot replace entity <targets:entities> <slot:slot> fish <table:id> <pos:block_pos> [tool:text]"
        (targets: Vec<Entity>, slot: &str, table: &str, pos: BlockPos, tool: Option<&str>)
        => LootTarget::ReplaceEntity { targets, slot: slot.into(), count: None },
        LootSource::Fish { table: table.into(), at: pos, tool: tool.map(Into::into) };
    entity_count_table "loot replace entity <targets:entities> <slot:slot> <count:int(0..2147483647)> loot <table:id>"
        (targets: Vec<Entity>, slot: &str, number: i64, table: &str)
        => LootTarget::ReplaceEntity { targets, slot: slot.into(), count: count(number) },
        LootSource::Table(table.into());
    entity_count_kill "loot replace entity <targets:entities> <slot:slot> <count:int(0..2147483647)> kill <target:entity>"
        (targets: Vec<Entity>, slot: &str, number: i64, target: Entity)
        => LootTarget::ReplaceEntity { targets, slot: slot.into(), count: count(number) },
        LootSource::Kill(target);
    entity_count_mine "loot replace entity <targets:entities> <slot:slot> <count:int(0..2147483647)> mine <pos:block_pos> [tool:text]"
        (targets: Vec<Entity>, slot: &str, number: i64, pos: BlockPos, tool: Option<&str>)
        => LootTarget::ReplaceEntity { targets, slot: slot.into(), count: count(number) },
        LootSource::Mine { at: pos, tool: tool.map(Into::into) };
    entity_count_fish "loot replace entity <targets:entities> <slot:slot> <count:int(0..2147483647)> fish <table:id> <pos:block_pos> [tool:text]"
        (targets: Vec<Entity>, slot: &str, number: i64, table: &str, pos: BlockPos, tool: Option<&str>)
        => LootTarget::ReplaceEntity { targets, slot: slot.into(), count: count(number) },
        LootSource::Fish { table: table.into(), at: pos, tool: tool.map(Into::into) };
}
