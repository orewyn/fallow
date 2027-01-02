//! The spider jockey of vanilla: one spider in a hundred carries a skeleton with a bow.
//!
//! `ponytail:` Orewyn does not say how a mob came to be, so the spider's UUID decides, and also a
//! summoned spider or one of a saved world can carry one. The skeleton stands on its mount
//! without shooting until skeletons have minds (Fallow#285).

use alloc::collections::BTreeSet;

use orewyn::Uuid;
use orewyn::chunks::mobs::MobBatch;
use orewyn::prelude::*;

use crate::traps::summon;

/// The tags of a spider that has had its rider, and of a rider that waits for its mount.
const HAD: &str = "fallow.jockey";
const RIDER: &str = "fallow.jockey_rider";
/// What vanilla arms a skeleton with.
const ARMS: &str = r#"equipment:{mainhand:{id:"minecraft:bow"}}"#;
/// One spider in this many carries a rider, unless `spider_jockeys` says otherwise.
const ONE_IN: u32 = 100;
/// How far from its spider a new rider is looked for.
const AROUND: f64 = 4.0;

/// Whether the spider of this ID carries a rider, when one in `one_in` does; none for 0.
fn carries(id: u128, one_in: u32) -> bool {
    one_in > 0 && id.is_multiple_of(u128::from(one_in))
}

/// The riders of the spiders. A plugin passes each batch of a world to [`Jockeys::think`].
#[derive(Debug)]
pub struct Jockeys {
    /// One spider in this many carries a rider.
    one_in: u32,
    /// The spiders that were looked at.
    seen: BTreeSet<u128>,
    /// Those whose rider was summoned and is not yet on them.
    waiting: BTreeSet<u128>,
}

impl Default for Jockeys {
    fn default() -> Self {
        Self {
            one_in: ONE_IN,
            seen: BTreeSet::new(),
            waiting: BTreeSet::new(),
        }
    }
}

impl Jockeys {
    /// Reads the setting `spider_jockeys`: one spider in this many carries a rider, and none
    /// for 0.
    pub fn start(&mut self, ctx: &mut Ctx) {
        self.one_in = ctx.setting_as("spider_jockeys").unwrap_or(ONE_IN);
    }

    /// Gives each new spider of `batch` that carries one its rider: summons it, and in the
    /// next call puts it on.
    ///
    /// # Errors
    ///
    /// When the host refuses a call.
    pub fn think(
        &mut self,
        ctx: &mut Ctx,
        world: WorldHandle,
        batch: &MobBatch,
    ) -> Result<(), Error> {
        let spiders = batch.mobs.iter();
        let chosen: Vec<(u128, Vec3)> = spiders
            .filter(|m| m.kind == "spider" && carries(m.id, self.one_in))
            .map(|m| (m.id, m.feet))
            .collect();
        for (id, feet) in chosen {
            if self.waiting.remove(&id) {
                mount(ctx, world, Uuid(id), feet)?;
            } else if self.seen.insert(id) {
                let spider = Uuid(id);
                if ctx.tags_any(spider)?.iter().any(|t| t == HAD) {
                    continue;
                }
                ctx.add_tag_any(spider, HAD)?;
                summon(ctx, world, "skeleton", feet, RIDER, ARMS)?;
                self.waiting.insert(id);
            }
        }
        Ok(())
    }
}

/// Puts the waiting rider near `feet` on `spider`.
fn mount(ctx: &mut Ctx, world: WorldHandle, spider: Uuid, feet: Vec3) -> Result<(), Error> {
    for mob in ctx.mobs_near(world, feet, AROUND)? {
        if ctx.tags_any(mob.uuid)?.iter().any(|t| t == RIDER) {
            ctx.mount_any(mob.uuid, spider)?;
            return ctx.remove_tag_any(mob.uuid, RIDER);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::carries;

    #[test]
    fn one_spider_in_a_hundred_carries_a_rider() {
        let riders = |one_in| (0_u128..1_000).filter(|&id| carries(id, one_in)).count();
        assert_eq!((riders(100), riders(1), riders(0)), (10, 1_000, 0));
    }
}
