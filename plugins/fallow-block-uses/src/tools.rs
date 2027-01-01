//! An axe strips wood, a hoe tills and uproots, and a shovel makes paths and puts out
//! campfires.
//!
//! The rules are those of vanilla's `block_transformer` files. Waxing, scraping and unwaxing
//! are the copper's and stay where they are.

use alloc::format;

use orewyn::blocks::{BlockUse, ItemCost};
use orewyn::prelude::*;

/// The level event of a fire that a shovel puts out.
const DOUSED: i32 = 1009;
/// The ticks before a player picks up what dropped.
const DELAY: u32 = 10;

/// A change that an axe, a hoe or a shovel makes to a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToolChange {
    at: BlockPos,
    state: BlockState,
    sound: &'static str,
    /// The face that was clicked, where the roots of rooted dirt drop.
    roots: Option<BlockFace>,
}

impl ToolChange {
    /// The block that changes.
    #[must_use]
    pub const fn at(&self) -> BlockPos {
        self.at
    }

    /// Changes the block, and lets others than `by`, whose client played it already, hear it.
    ///
    /// # Errors
    ///
    /// When the host refuses the change.
    pub fn apply(
        &self,
        ctx: &mut Ctx,
        world: WorldHandle,
        by: Option<PlayerHandle>,
    ) -> Result<(), Error> {
        ctx.set_blocks(world, &[(self.at, self.state)], true)?;
        let centre = [self.at.x, self.at.y, self.at.z].map(|v| f64::from(v) + 0.5);
        let sound = Sound::new(self.sound).category(SoundCategory::Block);
        fallow_nearby::hear_but(ctx, world, centre.into(), &sound, by)?;
        match self.roots {
            Some(face) if ctx.game_rule(world, "block_drops")? == "true" => {
                drop_roots(ctx, world, self.at, face)
            }
            _ => Ok(()),
        }
    }
}

/// What `item`, used on the `face` of the block at `at`, changes: `None` for another item or
/// a block that the item leaves alone. It changes nothing, so a decide handler can ask it.
/// [`ToolChange::apply`] makes the change.
///
/// # Errors
///
/// When the host refuses a read.
pub fn tool_change(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: BlockPos,
    face: BlockFace,
    item: &str,
) -> Result<Option<ToolChange>, Error> {
    let axe = item.ends_with("_axe");
    let hoe = item.ends_with("_hoe");
    let shovel = item.ends_with("_shovel");
    if !(axe || hoe || shovel) || (!axe && face == BlockFace::Down) {
        return Ok(None);
    }
    let Some(state) = ctx.block(world, at)? else {
        return Ok(None);
    };
    let full = ctx.block_state_name(state)?;
    let name = full.split('[').next().unwrap_or_default();
    let change = |state, sound, roots| {
        Ok(Some(ToolChange {
            at,
            state,
            sound,
            roots,
        }))
    };
    if axe {
        return match stripped(ctx, &full) {
            Some(state) => change(state, "item.axe.strip", None),
            None => Ok(None),
        };
    }
    if hoe && name == "minecraft:rooted_dirt" {
        let dirt = ctx.block_state("minecraft:dirt")?;
        return change(dirt, "item.hoe.till", Some(face));
    }
    let (tag, into, sound) = if shovel {
        (
            "turns_into_dirt_path",
            "minecraft:dirt_path",
            "item.shovel.flatten",
        )
    } else {
        ("turns_into_farmland", "minecraft:farmland", "item.hoe.till")
    };
    let into = if ctx.block_tagged(name, tag)? {
        into
    } else if hoe && name == "minecraft:coarse_dirt" {
        "minecraft:dirt"
    } else {
        return Ok(None);
    };
    if !air_above(ctx, world, at)? {
        return Ok(None);
    }
    let state = ctx.block_state(into)?;
    change(state, sound, None)
}

/// The stripped block of `full`, a name with its properties. Only wood that can be stripped
/// has one.
fn stripped(ctx: &Ctx, full: &str) -> Option<BlockState> {
    let rest = full.strip_prefix("minecraft:")?;
    ctx.block_state(&format!("minecraft:stripped_{rest}")).ok()
}

fn air_above(ctx: &mut Ctx, world: WorldHandle, at: BlockPos) -> Result<bool, Error> {
    let above = ctx.block(world, BlockPos::new(at.x, at.y + 1, at.z))?;
    let Some(above) = above else {
        return Ok(false);
    };
    let name = crate::block_name(ctx, above)?;
    ctx.block_tagged(&name, "air")
}

/// The hanging roots, out of the clicked face.
fn drop_roots(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: BlockPos,
    face: BlockFace,
) -> Result<(), Error> {
    let (x, y, z): (f64, f64, f64) = match face {
        BlockFace::Down => (0.0, -1.0, 0.0),
        BlockFace::Up => (0.0, 1.0, 0.0),
        BlockFace::North => (0.0, 0.0, -1.0),
        BlockFace::South => (0.0, 0.0, 1.0),
        BlockFace::West => (-1.0, 0.0, 0.0),
        BlockFace::East => (1.0, 0.0, 0.0),
    };
    let from = [
        f64::from(at.x) + 0.5 + x * 0.65,
        f64::from(at.y) + 0.5 + y * 0.65,
        f64::from(at.z) + 0.5 + z * 0.65,
    ];
    let roots = Item::new("minecraft:hanging_roots");
    ctx.spawn_item(world, from, [x * 0.1, y * 0.1, z * 0.1], &roots, DELAY)
}

/// What a click with a shovel does to the lit campfire or soul campfire at `at`: it goes out.
/// Returns what it costs the shovel; `None` for any other block or item.
///
/// # Errors
///
/// When the host refuses a read or a change.
pub fn douse(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: BlockPos,
    used: &BlockUse,
    item: &str,
) -> Result<Option<ItemCost>, Error> {
    if used.hand != Hand::Main || !item.ends_with("_shovel") {
        return Ok(None);
    }
    if lit_campfire(ctx, world, at)?.is_none() {
        return Ok(None);
    }
    put_out(ctx, world, at)?;
    Ok(Some(ItemCost::Damage(1)))
}

/// The state of the lit campfire at `at`, if there is one.
pub(crate) fn lit_campfire(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: BlockPos,
) -> Result<Option<BlockState>, Error> {
    let Some(state) = ctx.block(world, at)? else {
        return Ok(None);
    };
    let name = crate::block_name(ctx, state)?;
    let campfire = matches!(
        name.as_str(),
        "minecraft:campfire" | "minecraft:soul_campfire"
    );
    let lit = campfire && ctx.block_state_name(state)?.contains("lit=true");
    Ok(lit.then_some(state))
}

/// Puts out the lit campfire at `at`, if there still is one.
pub(crate) fn put_out(ctx: &mut Ctx, world: WorldHandle, at: BlockPos) -> Result<(), Error> {
    let Some(state) = lit_campfire(ctx, world, at)? else {
        return Ok(());
    };
    let out = ctx.with_property(state, "lit", "false")?;
    ctx.set_blocks(world, &[(at, out)], true)?;
    ctx.play_level_event(world, at, DOUSED, 0)
}
