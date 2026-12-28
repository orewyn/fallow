//! `/data`.

#[path = "data/args.rs"]
mod args;
#[macro_use]
#[path = "data/block.rs"]
mod block;
#[macro_use]
#[path = "data/entity.rs"]
mod entity;
#[macro_use]
#[path = "data/storage.rs"]
mod storage;

use args::{Args, edit, from, value};
use fallow_commands::{DataDone, DataEdit, DataJob, DataJobs};
use orewyn::cmd::{Entity, Later};
use orewyn::nbt_data::Tag;
use orewyn::prelude::*;

/// `/data`.
#[orewyn::plugin(id = "fallow:commands/data")]
#[derive(Default)]
pub(crate) struct DataCommand {
    /// The commands that wait, each with who it answers.
    jobs: DataJobs<Later>,
}

impl DataCommand {
    /// Runs a command, at once or when its data arrives.
    fn start(&mut self, ctx: &mut Ctx, cmd: &Command, job: DataJob) -> Result<(), Error> {
        if !self.jobs.waits(&job) {
            let done = self.jobs.run(ctx, &job)?;
            cmd.set_result(ctx, done.result);
            if done.changed {
                cmd.succeed(ctx, done.said);
            } else {
                cmd.reply(ctx, done.said);
            }
            return Ok(());
        }
        let later = cmd.later(ctx);
        let done = self.jobs.push(ctx, job, later);
        finish(ctx, done);
        Ok(())
    }
}

/// Answers the commands that waited.
fn finish(ctx: &mut Ctx, done: Vec<(Later, Result<DataDone, Error>)>) {
    for (later, result) in done {
        match result {
            Ok(done) => {
                later.set_result(ctx, done.result);
                later.reply(ctx, done.said);
            }
            Err(why) => later.reply(ctx, Text::plain(why.to_string()).color("red")),
        }
        later.done(ctx);
    }
}

/// The commands, one line of vanilla's syntax each: a handler takes one shape of arguments,
/// and a target and a source each have their own. The `modify` lines of each target come from
/// their own file, chained into this list.
macro_rules! data_commands {
    (; $($name:ident $pattern:tt ($ctx:ident $cmd:ident $($params:tt)*) => $job:expr;)*) => {
        #[orewyn::handlers(id = "fallow:commands/data")]
        impl DataCommand {
            $(
                /// Reads and changes the data of blocks, entities and storages
                #[orewyn::command($pattern, level = 2)]
                #[allow(clippy::too_many_arguments, reason = "one for each argument")]
                fn $name(&mut self, $ctx: &mut Ctx, $cmd: &Command $($params)*) -> Result<(), Error> {
                    let job = $job;
                    self.start($ctx, $cmd, job)
                }
            )*

            #[orewyn::data_read]
            fn read(&mut self, ctx: &mut Ctx, reply: &Answer<Vec<Tag>>) {
                let done = self.jobs.answer(ctx, reply);
                finish(ctx, done);
            }

            #[orewyn::timer]
            fn forget(&mut self, _ctx: &mut Ctx, _name: &str) {
                self.jobs.next_tick();
            }
        }
    };
}

block_modify! { entity_modify storage_modify data_commands ;
    get_block "data get block <pos:block_pos> [path:nbt_path] [scale:decimal]"
        (ctx cmd, pos: BlockPos, path: Option<&str>, scale: Option<f64>)
        => Args::block(ctx, cmd, pos)?.get(path, scale)?;
    get_entity "data get entity <target:entity> [path:nbt_path] [scale:decimal]"
        (ctx cmd, target: Entity, path: Option<&str>, scale: Option<f64>)
        => Args::entity(target).get(path, scale)?;
    get_storage "data get storage <id:id> [path:nbt_path] [scale:decimal]"
        (ctx cmd, id: &str, path: Option<&str>, scale: Option<f64>)
        => Args::storage(id).get(path, scale)?;

    merge_block "data merge block <pos:block_pos> <nbt:nbt>"
        (ctx cmd, pos: BlockPos, nbt: &str)
        => Args::block(ctx, cmd, pos)?.merge(ctx, nbt)?;
    merge_entity "data merge entity <target:entity> <nbt:nbt>"
        (ctx cmd, target: Entity, nbt: &str)
        => Args::entity(target).merge(ctx, nbt)?;
    merge_storage "data merge storage <id:id> <nbt:nbt>"
        (ctx cmd, id: &str, nbt: &str)
        => Args::storage(id).merge(ctx, nbt)?;

    remove_block "data remove block <pos:block_pos> <path:nbt_path>"
        (ctx cmd, pos: BlockPos, path: &str)
        => Args::block(ctx, cmd, pos)?.remove(path)?;
    remove_entity "data remove entity <target:entity> <path:nbt_path>"
        (ctx cmd, target: Entity, path: &str)
        => Args::entity(target).remove(path)?;
    remove_storage "data remove storage <id:id> <path:nbt_path>"
        (ctx cmd, id: &str, path: &str)
        => Args::storage(id).remove(path)?;
}
