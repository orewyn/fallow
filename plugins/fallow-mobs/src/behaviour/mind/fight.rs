//! Whom one animal goes for, and how it shows that.

use orewyn::chunks::mobs::{MobLooks, MobSenses, MobTarget, MobWorld};

use super::super::guard::Watch;
use super::Mind;

impl Mind {
    /// Its anger comes first, then what it goes for to guard its young.
    pub(super) fn target(&mut self, senses: &MobSenses<'_>, world: &dyn MobWorld) -> MobTarget {
        if let Some(hunt) = &mut self.hunt {
            return hunt.tick(senses, world);
        }
        let random = &mut self.body.random;
        // A baby that guards no young of its own leaves who hurt it to the grown ones.
        let calm = self.guard.is_some() && senses.baby;
        let angry = self.grudge.as_mut().filter(|_| !calm);
        let angry = angry.map_or(MobTarget::Keep, |g| g.tick(senses, random));
        let watched = self.guard.as_mut().and_then(|g| g.tick(senses));
        match (angry, watched) {
            (MobTarget::Entity(_), _) | (_, None) => angry,
            (_, Some(id)) => MobTarget::Entity(id),
        }
    }

    /// Stands up or comes down when its jaws say so.
    pub(super) fn rear(&mut self) -> MobLooks {
        let rears = self.jaws.rearing(&self.body);
        if !self.guard.as_ref().is_some_and(Watch::rears) || self.standing == Some(rears) {
            return MobLooks::default();
        }
        self.standing = Some(rears);
        MobLooks::default().flag("standing", rears)
    }
}
