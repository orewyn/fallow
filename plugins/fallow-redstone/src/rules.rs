//! The hooks of the claimed blocks, and what the plugin remembers between them.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;

use fallow_world_gen::features::flag;
use fallow_world_gen::fs::{PathBuf, read_to_string};
use orewyn::blocks::{BlockUse, Level, Strike};
use orewyn::chunks::BlockRegistry;
use orewyn::chunks::behaviour::{BlockView, Click, LiveBlocks, Pos, Side, TorchToggles};
use orewyn::prelude::*;

use crate::ground::{Ground, side, signals};
use crate::redstone::{RedstoneLive, Shape};

/// The vanilla data and the engine over it.
pub(crate) struct Engine {
    pub(crate) live: RedstoneLive,
    pub(crate) blocks: BlockRegistry,
}

/// What a block has no room for in its state.
// ponytail: gone on a reload, and kept for a world that was unloaded. Upgrade path: the block
// entities for the comparators, and `orewyn:world/unloaded`.
#[derive(Default)]
pub(crate) struct Memory {
    /// The positions with a scheduled tick.
    pub(crate) scheduled: BTreeSet<Pos>,
    /// The output of each comparator.
    pub(crate) comparators: BTreeMap<Pos, u8>,
    pub(crate) toggles: TorchToggles,
}

/// Vanilla's circuits. The data is read on the first call.
#[derive(Default)]
pub struct Rules {
    engine: Option<Engine>,
    /// The plugin runs in every world, and a position says nothing of which.
    memory: BTreeMap<WorldHandle, Memory>,
    /// Where a player is placing a block, until its hook runs.
    // ponytail: the event names no world. Upgrade path: the hook says who placed the block.
    by_hand: BTreeSet<Pos>,
}

/// The circuit rules over the vanilla data in `data`, a `data/vanilla/<version>` folder, for who
/// asks them without a world, such as a test.
///
/// # Errors
/// When the data is missing or malformed.
pub fn vanilla(data: &str) -> Result<(RedstoneLive, BlockRegistry), String> {
    let root = PathBuf::from(data);
    let report = read_to_string(root.join("reports/blocks.json"))?;
    let blocks = BlockRegistry::from_report(&report).map_err(|e| format!("{e}"))?;
    load(&root, blocks).map(|engine| (engine.live, engine.blocks))
}

fn load(root: &PathBuf, blocks: BlockRegistry) -> Result<Engine, String> {
    let flags = read_to_string(root.join("reports/block_flags.json"))?;
    let flags: Vec<u64> = serde_json::from_str(&flags).map_err(|e| format!("{e}"))?;
    let live = RedstoneLive::new(&blocks, |state| {
        shape(flags.get(state as usize).copied().unwrap_or(0))
    })
    .with_signals(Some(signals()));
    Ok(Engine { live, blocks })
}

/// What Orewyn's `redstone_shape` and `instrument` answer for the flags of a state.
fn shape(flags: u64) -> Shape {
    let sturdy = [flag::STURDY_SHIFT, flag::RIGID_SHIFT, flag::CENTER_SHIFT]
        .into_iter()
        .zip([0, 6, 12])
        .fold(0, |bits, (shift, row)| {
            bits | (u32::try_from((flags >> shift) & 0x3f).unwrap_or(0) << row)
        });
    let instrument = u8::try_from((flags >> flag::INSTRUMENT_SHIFT) & 0x1f).unwrap_or(0);
    Shape {
        conductor: flags & flag::CONDUCTOR != 0,
        sturdy,
        instrument,
        ..Shape::default()
    }
}

impl Rules {
    /// Reads the vanilla data, which takes longer than a hook may.
    ///
    /// # Errors
    /// When the data is missing or malformed.
    pub fn start(&mut self) -> Result<(), Error> {
        // The instance holds the registry: parsing the block report takes ten times as long.
        let blocks =
            orewyn::vanilla_data::block_registry().map_err(|e| Error::new(format!("{e}")))?;
        self.engine = Some(load(&PathBuf::from(""), blocks).map_err(Error::new)?);
        Ok(())
    }

    fn run<T>(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        hook: impl FnOnce(&Engine, &mut Ground<'_, '_>) -> T,
    ) -> Option<T> {
        let engine = self.engine.as_ref()?;
        let memory = self.memory.entry(level.world()).or_default();
        let mut ground = Ground::new(ctx, level, engine, memory);
        let answer = hook(engine, &mut ground);
        ground.drain();
        Some(answer)
    }

    /// A scheduled tick.
    pub fn scheduled_tick(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        if let Some(memory) = self.memory.get_mut(&level.world()) {
            memory.scheduled.remove(&Pos::from(at));
        }
        self.run(ctx, level, |e, g| e.live.tick(g, at.into()));
    }

    /// A neighbour changed, because of the block of `source`.
    pub fn neighbour_changed(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        source: BlockState,
    ) {
        self.run(ctx, level, |_, g| g.told(at.into(), source.0));
    }

    /// The shape of the neighbour on `side` changed.
    pub fn shape_changed(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        side: Side,
    ) {
        self.run(ctx, level, |_, g| g.reshape(at.into(), side));
    }

    /// A player is about to place a block at `at`.
    pub fn placing_by_hand(&mut self, at: BlockPos) {
        self.by_hand.insert(at.into());
    }

    /// The block was set in place of `old`.
    pub fn placed(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, old: BlockState) {
        let by_hand = self.by_hand.remove(&Pos::from(at));
        self.run(ctx, level, |e, g| g.placed(e, at.into(), old.0, by_hand));
    }

    /// The block of `old` is gone.
    pub fn removed(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, old: BlockState) {
        self.run(ctx, level, |_, g| g.gone(at.into(), old.0));
    }

    /// A player used the block with `item` in the hand. Counts what they did with a note
    /// block or a bell.
    pub fn use_block(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        used: BlockUse,
        item: &str,
    ) -> bool {
        let click = Click {
            face: side(used.face),
            height: used.cursor[1],
            // A head goes on top of a note block instead of tuning it.
            head: item.ends_with("_head") || item.ends_with("_skull"),
            ..Click::looking(0.0)
        };
        let stat = level.get(at).and_then(|state| {
            let name = self.engine.as_ref()?.blocks.block_name(state.0)?;
            match name {
                "minecraft:note_block" => Some("minecraft:tune_noteblock"),
                "minecraft:bell" => Some("minecraft:bell_ring"),
                _ => None,
            }
        });
        let taken = self.run(ctx, level, |e, g| e.live.use_block(g, at.into(), click));
        let taken = taken.unwrap_or(false);
        if let Some(stat) = stat.filter(|_| taken) {
            // Fails only where no plugin keeps statistics.
            let _ = ctx.add_statistic(used.player, StatKind::Custom, stat, 1);
        }
        taken
    }

    /// A projectile hit the block. Whether it rang a bell.
    pub fn struck(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        strike: &Strike,
    ) -> bool {
        #[allow(clippy::cast_possible_truncation, reason = "a height inside one block")]
        let click = Click {
            face: side(strike.face),
            height: (strike.point.y - f64::from(at.y)) as f32,
            ..Click::looking(0.0)
        };
        let rang = self.run(ctx, level, |e, g| {
            let bell = g.state(at.into()).and_then(|s| e.blocks.block_name(s));
            bell == Some("minecraft:bell") && e.live.use_block(g, at.into(), click)
        });
        rang.unwrap_or(false)
    }

    /// A block event of the block is due: a note plays or a bell swings.
    pub fn block_event(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        id: u8,
        param: u8,
    ) {
        self.run(ctx, level, |e, g| {
            if e.live.block_event(g, at.into(), id, param).is_some() {
                g.show_event(at.into(), id, param);
            }
        });
    }

    /// An entity is in the block.
    pub fn entity_inside(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.run(ctx, level, |e, g| e.live.entity_inside(g, at.into()));
    }
}
