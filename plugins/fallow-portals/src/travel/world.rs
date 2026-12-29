//! What a travel reads of a world.

use alloc::collections::BTreeMap;

use orewyn::prelude::*;

use super::site::{Ground, Span};

const NETHER: &str = "minecraft:the_nether";
const END: &str = "minecraft:the_end";
/// The farthest block that a scaled position can name.
const FARTHEST: f64 = 29_999_872.0;

/// The dimension of a world, as far as portals care.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Dimension {
    Overworld,
    Nether,
    End,
}

impl Dimension {
    pub(super) fn of(ctx: &mut Ctx, world: WorldHandle) -> Result<Self, Error> {
        Ok(match ctx.dimension(world)?.as_str() {
            NETHER => Self::Nether,
            END => Self::End,
            // ponytail: a dimension type of a data pack has the height of the overworld.
            // Upgrade path: the SDK tells the height of a world.
            _ => Self::Overworld,
        })
    }

    /// Where portals of this dimension can stand: the Nether's stay under its ceiling.
    pub(super) const fn span(self) -> Span {
        let (low, high) = match self {
            Self::Overworld => (-64, 319),
            Self::Nether => (0, 127),
            Self::End => (0, 255),
        };
        Span { low, high }
    }

    /// How far a partner portal is looked for.
    pub(super) const fn reach(self) -> u32 {
        match self {
            Self::Nether => 16,
            _ => 128,
        }
    }

    /// Vanilla's coordinate scale: a block in the Nether is eight elsewhere.
    fn scale(self) -> f64 {
        if self == Self::Nether { 8.0 } else { 1.0 }
    }
}

/// The ideal place of the portal back, from where a player is in the source world, inside the
/// destination's border.
pub(super) fn ideal(
    ctx: &mut Ctx,
    [x, y, z]: [f64; 3],
    from: Dimension,
    (world, to): (WorldHandle, Dimension),
) -> Result<[i32; 3], Error> {
    let factor = from.scale() / to.scale();
    let border = ctx.world_border(world)?;
    let half = border.size / 2.0;
    #[allow(clippy::cast_possible_truncation, reason = "clamped first")]
    let block = |v: f64| libm::floor(v.clamp(-FARTHEST, FARTHEST)) as i32;
    let inside = |v: f64, center: f64| v.max(center - half).min(center + half - 1.0e-5);
    Ok([
        block(inside(x * factor, border.center.x)),
        block(y),
        block(inside(z * factor, border.center.z)),
    ])
}

/// The blocks of a loaded world, with the properties that were seen.
pub(super) struct Blocks<'a> {
    pub(super) ctx: &'a mut Ctx,
    pub(super) world: WorldHandle,
    /// Whether a state gives way to a portal, and whether it can carry one.
    seen: BTreeMap<BlockState, (bool, bool)>,
}

impl<'a> Blocks<'a> {
    pub(super) fn new(ctx: &'a mut Ctx, world: WorldHandle) -> Self {
        Self {
            ctx,
            world,
            seen: BTreeMap::new(),
        }
    }

    fn traits(&mut self, at: [i32; 3]) -> (bool, bool) {
        let Ok(Some(state)) = self.ctx.block(self.world, at) else {
            return (false, false);
        };
        if let Some(&seen) = self.seen.get(&state) {
            return seen;
        }
        let Ok(p) = self.ctx.block_properties(state) else {
            return (false, false);
        };
        let traits = (p.replaceable && !p.liquid, p.solid);
        self.seen.insert(state, traits);
        traits
    }

    /// Whether the portal block at a position spans the x axis; `None` for any other block.
    pub(super) fn portal(&mut self, at: [i32; 3]) -> Option<bool> {
        let state = self.ctx.block(self.world, at).ok()??;
        let name = self.ctx.block_state_name(state).ok()?;
        name.starts_with("minecraft:nether_portal")
            .then(|| name.contains("axis=x"))
    }
}

impl Ground for Blocks<'_> {
    fn replaceable(&mut self, at: [i32; 3]) -> bool {
        self.traits(at).0
    }

    fn solid(&mut self, at: [i32; 3]) -> bool {
        self.traits(at).1
    }

    fn height(&mut self, x: i32, z: i32) -> Option<i32> {
        self.ctx
            .height(
                self.world,
                HeightKind::MotionBlocking,
                BlockPos::new(x, 0, z),
            )
            .ok()?
    }
}
