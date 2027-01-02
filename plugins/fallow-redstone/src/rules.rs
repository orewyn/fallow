//! The hooks of the claimed blocks, and what the plugin remembers between them.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;

use fallow_world_gen::features::flag;
use fallow_world_gen::fs::{PathBuf, read_to_string};
use orewyn::blocks::Level;
use orewyn::chunks::BlockRegistry;
use orewyn::chunks::behaviour::{Click, LiveBlocks, Pos, Side, TorchToggles};
use orewyn::prelude::*;

mod touch;

use crate::ground::Ground;
use crate::redstone::{RedstoneLive, Shape};
use crate::waiting::Waiting;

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
    /// The scheduled ticks.
    pub(crate) scheduled: Waiting,
    /// The output of each comparator.
    pub(crate) comparators: BTreeMap<Pos, u8>,
    /// The output of a powered comparator that is not remembered.
    pub(crate) unread: u8,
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
    /// Where a player is breaking a block with shears, until it is gone.
    sheared: BTreeSet<Pos>,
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
    });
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

    /// Whether a neighbour gives `at` a signal, for a plugin whose own block takes one. It
    /// has no memory of comparators, so a powered one counts as a full signal.
    pub fn powers(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> bool {
        let Some(engine) = self.engine.as_ref() else {
            return false;
        };
        let mut memory = Memory {
            unread: 15,
            ..Memory::default()
        };
        let mut ground = Ground::new(ctx, level, engine, &mut memory);
        engine.live.best_neighbor_signal(&mut ground, at.into()) > 0
    }

    /// A scheduled tick.
    pub fn scheduled_tick(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        if let Some(memory) = self.memory.get_mut(&level.world()) {
            memory.scheduled.ran(at.into());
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
        let sheared = self.sheared.remove(&Pos::from(at));
        self.run(ctx, level, |e, g| {
            let old = if sheared {
                e.live.disarmed(old.0)
            } else {
                old.0
            };
            g.gone(at.into(), old);
        });
    }

    /// A player used the block.
    pub fn use_block(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> bool {
        let taken = self.run(ctx, level, |e, g| {
            e.live.use_block(g, at.into(), Click::looking(0.0))
        });
        taken.unwrap_or(false)
    }

    /// An entity is in the block.
    pub fn entity_inside(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.run(ctx, level, |e, g| e.live.entity_inside(g, at.into()));
    }
}
