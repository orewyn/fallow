//! Command blocks.

use alloc::collections::BTreeSet;

use fallow_commands::{CommandBlockState, CommandBlocks, Outside, Site};
use fallow_redstone::Rules;
use orewyn::blocks::Level;
use orewyn::nbt::{self, Compound};
use orewyn::prelude::*;

/// The command blocks, through the level of a block hook.
struct Hook<'a, 'l> {
    ctx: &'a mut Ctx,
    level: &'a mut Level<'l>,
}

impl Site for Hook<'_, '_> {
    fn ctx(&mut self) -> &mut Ctx {
        self.ctx
    }

    fn world(&self) -> WorldHandle {
        self.level.world()
    }

    fn state(&mut self, at: BlockPos) -> Option<CommandBlockState> {
        let state = self.level.get(at)?;
        CommandBlockState::parse(&self.ctx.block_state_name(state).ok()?)
    }

    fn read(&mut self, at: BlockPos) -> Compound {
        let bytes = self.level.block_entity(at).ok().flatten();
        bytes
            .and_then(|b| nbt::read_unnamed(&b).ok())
            .unwrap_or_default()
    }

    fn schedule(&mut self, at: BlockPos) -> Result<(), Error> {
        self.level.schedule(at, 1, 0)
    }
}

/// `minecraft:command_block` and its two other kinds.
#[orewyn::plugin(id = "fallow:commands/command-blocks")]
#[derive(Default)]
pub(crate) struct CommandBlockPlugin {
    blocks: CommandBlocks,
    /// The worlds that loaded, to name the world of a block.
    worlds: BTreeSet<String>,
    /// Where a player is placing a command block, until its hook runs.
    // ponytail: the event names no world. Upgrade path: the hook says who placed the block.
    by_hand: BTreeSet<(i32, i32, i32)>,
    /// Whether a block has a signal, by vanilla's circuits. Its data is read when first asked.
    power: Option<Rules>,
}

impl CommandBlockPlugin {
    fn world_id(&self, ctx: &Ctx, world: WorldHandle) -> Result<String, Error> {
        let is_it = |id: &&String| ctx.world(id).is_ok_and(|w| w == world);
        match self.worlds.iter().find(is_it) {
            Some(id) => Ok(id.clone()),
            None => ctx.default_world(),
        }
    }

    fn check_power(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        placed: bool,
    ) -> Result<(), Error> {
        let rules = match &mut self.power {
            Some(rules) => rules,
            none => {
                let mut rules = Rules::default();
                rules.start()?;
                none.insert(rules)
            }
        };
        let powered = rules.powers(ctx, level, at);
        let mut site = Hook { ctx, level };
        if placed {
            let by_hand = self.by_hand.remove(&(at.x, at.y, at.z));
            self.blocks.placed(&mut site, at, powered, by_hand)
        } else {
            self.blocks.powered(&mut site, at, powered)
        }
    }
}

/// Reports what a hook could not do.
fn report(ctx: &mut Ctx, done: Result<(), Error>) {
    if let Err(e) = done {
        ctx.warn(alloc::format!("a command block: {e}"));
    }
}

#[orewyn::handlers(id = "fallow:commands/command-blocks")]
impl CommandBlockPlugin {
    #[orewyn::on_world("orewyn:world/loaded")]
    fn loaded(&mut self, _ctx: &mut Ctx, event: &WorldEvent) {
        self.worlds.insert(event.world.clone());
    }

    #[orewyn::on("orewyn:player/place-block")]
    fn placing(&mut self, ctx: &mut Ctx, event: &PlayerPlaceBlock) -> Decisions<PlayerPlaceBlock> {
        for update in &event.updates {
            let name = ctx.block_state_name(update.to);
            if name.is_ok_and(|n| CommandBlockState::parse(&n).is_some()) {
                let at = update.block;
                self.by_hand.insert((at.x, at.y, at.z));
            }
        }
        Decisions::default()
    }

    #[orewyn::placed]
    fn placed(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, _old: BlockState) {
        let done = self.check_power(ctx, level, at, true);
        report(ctx, done);
    }

    #[orewyn::neighbour_changed]
    fn neighbour(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        _source: BlockState,
    ) {
        let done = self.check_power(ctx, level, at, false);
        report(ctx, done);
    }

    #[orewyn::scheduled_tick]
    fn tick(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        let done = self.world_id(ctx, level.world()).and_then(|world| {
            tell_comparators(ctx, level, at);
            self.blocks.tick(&mut Hook { ctx, level }, &world, at)
        });
        report(ctx, done);
    }

    #[orewyn::react("orewyn:player/set-command")]
    fn set(&mut self, ctx: &mut Ctx, r: &Reaction<'_, PlayerSetCommand>) -> Result<(), Error> {
        let asked = r.event;
        self.worlds.insert(asked.world.clone());
        let world = ctx.world(&asked.world)?;
        let mut site = Outside::new(ctx, world);
        let line = self
            .blocks
            .set(&mut site, asked.holder, &asked.command, asked.track_output)?;
        if let Some(line) = line {
            let said = Text::translate("advMode.setCommand.success", [Text::plain(line)]);
            ctx.tell(asked.player, &said)?;
        }
        Ok(())
    }

    #[orewyn::command_ran]
    fn ran(&mut self, ctx: &mut Ctx, ran: &orewyn::cmd::Ran) -> Result<(), Error> {
        let Some(world) = self.blocks.world_of(ran.tag) else {
            return Ok(());
        };
        let world = ctx.world(world)?;
        self.blocks.ran(&mut Outside::new(ctx, world), ran)
    }

    #[orewyn::timer]
    fn resume(&mut self, ctx: &mut Ctx, _name: &str) -> Result<(), Error> {
        for id in self.blocks.waiting_worlds() {
            let world = ctx.world(&id)?;
            self.blocks.resume(&mut Outside::new(ctx, world), &id)?;
        }
        Ok(())
    }
}

/// Tells the comparators that read the block at `at` of its latest success count, as vanilla
/// does: those beside it, and those behind a block beside it.
fn tell_comparators(ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
    let Some(source) = level.get(at) else {
        return;
    };
    for (x, z) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        for far in [1, 2] {
            let beside = BlockPos {
                x: at.x + x * far,
                y: at.y,
                z: at.z + z * far,
            };
            let comparator = level
                .get(beside)
                .and_then(|state| ctx.block_state_name(state).ok())
                .is_some_and(|name| name.starts_with("minecraft:comparator"));
            if comparator && let Err(e) = level.notify(beside, source) {
                report(ctx, Err(e));
            }
        }
    }
}
