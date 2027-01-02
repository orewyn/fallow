//! What the hooks do to the world beside setting its blocks, and what they ask of it.

use orewyn::blocks::Level;
use orewyn::chunks::behaviour::Pos;
use orewyn::particles::{Data as ParticleData, Particle};
use orewyn::prelude::*;
use orewyn::text::Rgb;

use crate::rules::Young;

/// Drops one `item` from the block at `at`, as vanilla's `popResource`.
pub(crate) fn spill(ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, item: &str) {
    let world = level.world();
    let mut random = level.random(at);
    // A value from `-reach` to `reach`.
    let mut around = |reach: f64| {
        let step = u32::try_from(random.next_u64() % 1_000).unwrap_or(0);
        (f64::from(step) / 500.0 - 1.0) * reach
    };
    let middle = |of: i32, by: f64| f64::from(of) + 0.5 + by;
    let position = [
        middle(at.x, around(0.25)),
        // Half the height of an item lower.
        middle(at.y, around(0.25) - 0.125),
        middle(at.z, around(0.25)),
    ];
    let velocity = [around(0.1), 0.2, around(0.1)];
    if let Err(e) = ctx.spawn_item(world, position, velocity, &Item::new(item), 10) {
        ctx.warn(format!("could not drop the item: {e}"));
    }
}

/// The name of each biome by the host's IDs.
pub(crate) fn biome_names(ctx: &mut Ctx) -> Vec<String> {
    (0..)
        .map_while(|id| ctx.biome_name(BiomeId(id)).ok())
        .collect()
}

/// The middle of the block at `pos`.
fn centre(pos: Pos) -> [f64; 3] {
    pos.map(|v| f64::from(v) + 0.5)
}

pub(crate) fn sound(ctx: &mut Ctx, world: WorldHandle, pos: Pos, name: &'static str) {
    let sound = Sound::new(name).category(SoundCategory::Block);
    if let Err(e) = ctx.play_sound_at(world, &sound, centre(pos)) {
        ctx.warn(format!("could not play {name}: {e}"));
    }
}

/// The `trail` particle from the block at `pos` to `target`, for the players near.
pub(crate) fn trail(
    ctx: &mut Ctx,
    world: WorldHandle,
    pos: Pos,
    target: [f64; 3],
    (color, ticks): (u32, u32),
) {
    let [_, red, green, blue] = color.to_be_bytes();
    let [x, y, z] = target;
    let particle = Particle::with(
        "trail",
        ParticleData::Trail {
            target: Vec3::new(x, y, z),
            color: Rgb(red, green, blue),
            ticks,
        },
    );
    let at = centre(pos);
    let near = |p: &OnlinePlayer| {
        let from = [
            p.position.x - at[0],
            p.position.y - at[1],
            p.position.z - at[2],
        ];
        p.world == world && from.iter().map(|v| v * v).sum::<f64>() <= SEEN * SEEN
    };
    let players = match ctx.players() {
        Ok(players) => players,
        Err(e) => {
            ctx.warn(format!("could not list the players: {e}"));
            return;
        }
    };
    for player in players.iter().filter(|p| near(p)) {
        if let Err(e) = ctx.particle_burst(player.handle, &particle, at, [0.0; 3], 0.0, 1) {
            ctx.warn(format!("could not show the particle: {e}"));
        }
    }
}

/// How far vanilla shows a particle.
const SEEN: f64 = 32.0;

pub(crate) fn mob_griefing(ctx: &mut Ctx, level: &Level<'_>) -> bool {
    ctx.game_rule(level.world(), "mob_griefing")
        .is_ok_and(|rule| rule == "true")
}

/// Whether what is on an egg breaks it: players do, turtles and bats never, and other mobs
/// only with the game rule `mob_griefing`.
pub(crate) fn may_trample(ctx: &mut Ctx, level: &Level<'_>, who: &HitTarget) -> bool {
    match who {
        HitTarget::Player(_) => true,
        HitTarget::Entity(mob) => {
            !matches!(mob.kind.as_str(), "bat" | "turtle") && mob_griefing(ctx, level)
        }
    }
}

pub(crate) fn summon(ctx: &mut Ctx, world: WorldHandle, young: &Young) {
    if let Err(e) = ctx.summon(world, young.kind, young.at, young.yaw, Some(&young.data)) {
        ctx.warn(format!("a {} did not hatch: {e}", young.kind));
    }
}
