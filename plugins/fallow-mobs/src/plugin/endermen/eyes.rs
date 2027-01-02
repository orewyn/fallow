//! Who is near an enderman and whether they look at its eyes.

use fallow_mobs::{Provoker, looks_at};
use orewyn::chunks::mobs::{MobBatch, MobSense};
use orewyn::prelude::*;
use orewyn::rays::{Blocks, Ray, Shape};

/// The `follow_range`, and the height of its eyes.
const RANGE: f64 = 64.0;
const EYES: f64 = 2.55;
/// The tag of what hides its wearer's look.
const DISGUISES: &str = "minecraft:gaze_disguise_equipment";

/// One player who could be the target of an enderman.
pub(super) struct Seen {
    pub(super) provoker: Provoker,
    pub(super) feet: Vec3,
    pub(super) eye: Vec3,
}

/// The players of a batch who can be hurt, with where they look.
pub(super) struct Watchers(Vec<(u128, Vec3, Vec3, f32, f32, bool)>);

/// Whether the player wears what hides their look.
fn disguised(ctx: &mut Ctx, player: PlayerHandle, disguises: &[String]) -> bool {
    let worn = ctx.inventory(player).unwrap_or_default();
    let mut head = worn.iter().filter(|(slot, _)| *slot == slot::HEAD);
    head.any(|(_, item)| {
        let id = item.id();
        disguises.iter().any(|d| d.ends_with(id))
    })
}

impl Watchers {
    pub(super) fn of(ctx: &mut Ctx, batch: &MobBatch) -> Self {
        let online = ctx.players().unwrap_or_default();
        let disguises = ctx.item_tag(DISGUISES).unwrap_or_default();
        let mut all = Vec::new();
        for player in batch.players.iter().filter(|p| !p.harmless) {
            let Some(row) = online.iter().find(|o| o.uuid.0 == player.id) else {
                continue;
            };
            let eye = Vec3::new(player.feet.x, player.eye_y, player.feet.z);
            let hidden = disguised(ctx, row.handle, &disguises);
            all.push((player.id, player.feet, eye, row.yaw, row.pitch, hidden));
        }
        Self(all)
    }

    /// Those within range of `mob`, who stare when they look at its eyes with nothing in
    /// between.
    pub(super) fn around(&self, ctx: &mut Ctx, world: WorldHandle, mob: &MobSense) -> Vec<Seen> {
        let eyes = Vec3::new(mob.feet.x, mob.feet.y + EYES, mob.feet.z);
        let mut seen = Vec::new();
        for &(id, feet, eye, yaw, pitch, hidden) in &self.0 {
            let off = feet - mob.feet;
            let distance = libm::sqrt(off.x * off.x + off.y * off.y + off.z * off.z);
            if distance > RANGE {
                continue;
            }
            let mut stares = !hidden && looks_at(eye, yaw, pitch, eyes);
            if stares {
                let mut ray = Ray::new(eye, eyes);
                ray.blocks = Some(Blocks {
                    shape: Shape::Collision,
                    ..Blocks::default()
                });
                let hits = ctx.trace(world, &[ray]);
                stares = hits.is_ok_and(|hits| hits.first().is_some_and(Option::is_none));
            }
            let provoker = Provoker {
                id,
                distance,
                stares,
            };
            seen.push(Seen {
                provoker,
                feet,
                eye,
            });
        }
        seen
    }
}
