//! The random teleport of an eaten chorus fruit, as vanilla's `teleport_randomly`.

use orewyn::prelude::*;

/// The places that one fruit tries.
const ATTEMPTS: u32 = 16;
const WIDTH: f64 = 0.6;
const HEIGHT: f64 = 1.8;
/// A second: the fruit cannot be eaten again before.
const COOLDOWN: u32 = 20;
const SOUND: &str = "item.chorus_fruit.teleport";
/// The level event of the particles that lead from the old place to the new one.
const TRAIL: i32 = 2017;
const GROUND: &str = "minecraft:entities_can_teleport_to";
const FORBIDDEN: &str = "minecraft:consumable_does_not_teleport_to";

/// A teleport that was asked for and that a plugin can still cancel.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Jump {
    world: WorldHandle,
    from: Vec3,
    to: Vec3,
}

impl Jump {
    /// Whether `event` says that this jump happened.
    pub(crate) fn happened(&self, event: &PlayerTeleport) -> bool {
        let (to, at) = (self.to, event.position);
        event.cause == TeleportCause::Plugin
            && (to.x - at.x).abs() + (to.y - at.y).abs() + (to.z - at.z).abs() < 1.0e-6
    }

    /// The sound where the player arrived, and the particles that lead there.
    pub(crate) fn show(&self, ctx: &mut Ctx) -> Result<(), Error> {
        let sound = Sound::new(SOUND).category(SoundCategory::Player);
        ctx.play_sound_at(self.world, &sound, self.to)?;
        let (from, to) = (block(self.from), block(self.to));
        ctx.play_level_event(self.world, from, TRAIL, trail(from, to))
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a block coordinate; saturates"
)]
fn floor(at: f64) -> i32 {
    libm::floor(at) as i32
}

fn block(at: Vec3) -> BlockPos {
    BlockPos::new(floor(at.x), floor(at.y), floor(at.z))
}

/// The data of the trail: how far it leads on each axis, a byte each.
fn trail(from: BlockPos, to: BlockPos) -> i32 {
    let byte = |from: i32, to: i32| to.saturating_sub(from).clamp(-127, 127) + 127;
    byte(from.x, to.x) << 16 | byte(from.y, to.y) << 8 | byte(from.z, to.z)
}

/// What a search for a landing place reads.
struct Search {
    world: WorldHandle,
    /// The lowest and the highest block that a player can land in.
    heights: (i32, i32),
}

impl Search {
    /// The name and properties of the block at `at`, if its chunk is loaded.
    fn read(&self, ctx: &mut Ctx, at: BlockPos) -> Result<Option<(String, bool, bool)>, Error> {
        let Some(state) = ctx.block(self.world, at)? else {
            return Ok(None);
        };
        let mut name = ctx.block_state_name(state)?;
        name.truncate(name.find('[').unwrap_or(name.len()));
        let properties = ctx.block_properties(state)?;
        Ok(Some((name, properties.solid, properties.liquid)))
    }

    /// Where a player lands for a point: down from it, block by block, onto the first
    /// ground, if there is room for the player there.
    fn landing(&self, ctx: &mut Ctx, mut at: Vec3) -> Result<Option<Vec3>, Error> {
        if ctx.block(self.world, block(at))?.is_none() {
            return Ok(None);
        }
        while floor(at.y) > self.heights.0 {
            let mut below = block(at);
            below.y -= 1;
            let Some((name, solid, _)) = self.read(ctx, below)? else {
                return Ok(None);
            };
            if ctx.block_tagged(&name, GROUND).unwrap_or(solid) {
                let fits = !forbidden(ctx, &name) && self.fits(ctx, at)?;
                return Ok(fits.then_some(at));
            }
            at.y -= 1.0;
        }
        Ok(None)
    }

    /// Whether a player at `feet` touches no block that stops it, no fluid and nothing
    /// forbidden.
    // ponytail: a whole block for every block that stops movement, and none for a carpet or
    // a layer of snow; ask for the collision boxes when the SDK gives them.
    fn fits(&self, ctx: &mut Ctx, feet: Vec3) -> Result<bool, Error> {
        let low = block(Vec3::new(
            feet.x - WIDTH / 2.0,
            feet.y,
            feet.z - WIDTH / 2.0,
        ));
        let high = block(Vec3::new(
            feet.x + WIDTH / 2.0 - 1.0e-7,
            feet.y + HEIGHT - 1.0e-7,
            feet.z + WIDTH / 2.0 - 1.0e-7,
        ));
        for x in low.x..=high.x {
            for y in low.y..=high.y.min(self.heights.1) {
                for z in low.z..=high.z {
                    let Some((name, solid, liquid)) = self.read(ctx, BlockPos::new(x, y, z))?
                    else {
                        return Ok(false);
                    };
                    if solid || liquid || forbidden(ctx, &name) {
                        return Ok(false);
                    }
                }
            }
        }
        Ok(true)
    }
}

fn forbidden(ctx: &mut Ctx, name: &str) -> bool {
    ctx.block_tagged(name, FORBIDDEN).unwrap_or(false)
}

/// Starts the cooldown of the fruit and moves `player` to a random place in a cube
/// `diameter` wide around it, if one of the tries finds room.
pub(crate) fn scatter(
    ctx: &mut Ctx,
    player: PlayerHandle,
    diameter: f32,
    seed: u64,
) -> Result<Option<Jump>, Error> {
    ctx.set_cooldown(player, "minecraft:chorus_fruit", COOLDOWN)?;
    let Some(at) = ctx.players()?.into_iter().find(|p| p.handle == player) else {
        return Ok(None);
    };
    // As vanilla, it gets off what it rides even if it finds no place.
    if ctx
        .riding_any(at.uuid)?
        .is_some_and(|s| s.vehicle.is_some())
    {
        ctx.dismount_any(at.uuid)?;
    }
    // ponytail: the heights of vanilla's dimensions; read them when the SDK gives them.
    let heights = match ctx.dimension(at.world)?.as_str() {
        "minecraft:the_nether" => (0, 127),
        "minecraft:the_end" => (0, 255),
        _ => (-64, 319),
    };
    let search = Search {
        world: at.world,
        heights,
    };
    let border = ctx.world_border(at.world)?;
    let half = border.size / 2.0;
    let inside =
        |v: f64, centre: f64| v.clamp(centre - half, (centre + half - 1.0e-5).max(centre - half));
    let mut random = ctx.random(seed);
    let mut offset = || (random.unit() - 0.5) * f64::from(diameter);
    for _ in 0..ATTEMPTS {
        let x = inside(at.position.x + offset(), border.center.x);
        let y = (at.position.y + offset()).clamp(f64::from(heights.0), f64::from(heights.1));
        let z = inside(at.position.z + offset(), border.center.z);
        if let Some(to) = search.landing(ctx, Vec3::new(x, y, z))? {
            ctx.teleport(player, to, Rotation::new(at.yaw, at.pitch))?;
            return Ok(Some(Jump {
                world: at.world,
                from: at.position,
                to,
            }));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_trail_is_packed_around_127_on_each_axis() {
        let from = BlockPos::new(2, 63, 0);
        assert_eq!(trail(from, from), 0x7f_7f_7f);
        assert_eq!(trail(from, BlockPos::new(1, 65, -300)), 0x7e_81_00);
    }
}
