//! What the instance tells of an enderman: a projectile that it gets away from, a hurt by
//! nobody and its death.

use orewyn::prelude::*;

use super::{Carried, Endermen, KIND, blocks};

/// The spots that it tries to get away from a projectile, as vanilla does.
const TRIES: u32 = 64;

impl Endermen {
    /// A projectile is about to hit: an enderman gets away and is not hurt. A thrown potion
    /// hits it, and water in it hurts.
    pub(crate) fn dodges(&mut self, hit: &ProjectileHit) -> bool {
        let Impact::Entity(HitTarget::Entity(target)) = &hit.impact else {
            return false;
        };
        if target.kind != KIND || hit.projectile.kind.ends_with("potion") {
            return false;
        }
        self.of(target.uuid.0).flee = TRIES;
        true
    }

    /// A hurt that no living thing did sends it away, 9 times in 10.
    pub(crate) fn hurt(&mut self, event: &EntityDamage) {
        let by_mob = event.kind.contains("mob_");
        if event.entity.kind != KIND || event.attacker.is_some() || by_mob {
            return;
        }
        if self.random().next_below(10) != 0 {
            let one = self.of(event.entity.uuid.0);
            one.flee = one.flee.max(1);
        }
    }

    /// A dead one drops what it carried.
    pub(crate) fn died(&mut self, ctx: &mut Ctx, event: &EntityDeath) -> Result<(), Error> {
        if event.entity.kind != KIND {
            return Ok(());
        }
        let gone = self.all.remove(&event.entity.uuid.0);
        let Some(Carried::Block(state)) = gone.map(|e| e.carried) else {
            return Ok(());
        };
        let name = blocks::name_of(ctx, state)?;
        let world = ctx.event_world().to_string();
        let world = ctx.world(&world)?;
        let Vec3 { x, y, z } = event.entity.position;
        let item = Item::new(name.trim_start_matches("minecraft:"));
        ctx.spawn_item(world, [x, y + 0.5, z], [0.0, 0.2, 0.0], &item, 10)?;
        Ok(())
    }
}
