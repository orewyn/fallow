//! Whom one animal goes for, and how it shows that.

use alloc::vec::Vec;

use orewyn::chunks::mobs::{Jet, MobAttack, MobHit, MobLooks, MobSenses, MobTarget};
use orewyn::mobs::goals::is_full_tick;

use super::super::guard::Watch;
use super::super::leap;
use super::Mind;

impl Mind {
    /// Its anger comes first, then what it goes for to guard its young.
    pub(super) fn target(&mut self, senses: &MobSenses<'_>) -> MobTarget {
        if let Some(hunt) = &mut self.hunt {
            return hunt.tick(senses, &mut self.body.random);
        }
        let random = &mut self.body.random;
        // A baby that guards no young of its own leaves who hurt it to the grown ones.
        let calm = self.guard.is_some() && senses.baby;
        let angry = self.grudge.as_mut().filter(|_| !calm);
        let angry = angry.map_or(MobTarget::Keep, |g| g.tick(senses, random));
        let watched = self.guard.as_mut().and_then(|g| g.tick(senses));
        // One that hunts goes for its prey, and lets go of it when it stops.
        if let Some(prey) = self.body.woods.hunting {
            return MobTarget::Entity(prey);
        }
        if self.wild.is_some() && senses.target.is_some() {
            return MobTarget::Nobody;
        }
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

    /// Its bite, or the harder or softer one of a pounce.
    pub(super) fn attack(&self, bites: bool) -> Option<MobAttack> {
        let pounce = self.body.woods.bite.map(|damage| {
            MobAttack::Hit(MobHit {
                damage,
                effects: Vec::new(),
            })
        });
        pounce.or_else(|| bites.then_some(MobAttack::Bite))
    }

    /// The push off the ground of one that leaps at its target now.
    pub(super) fn leap(&mut self, senses: &MobSenses<'_>) -> Option<Jet> {
        let at = self
            .body
            .target
            .filter(|_| self.hostile.is_some_and(|h| h.leaps) && senses.on_ground)?;
        let full = is_full_tick(self.age, self.spread);
        full.then(|| leap::at(senses, at, &mut self.body.random))
            .flatten()
    }

    /// Lies down to sleep or gets up when its goals say so.
    pub(super) fn doze(&mut self, looks: MobLooks) -> MobLooks {
        if self.dozing == self.body.woods.asleep {
            return looks;
        }
        self.dozing = self.body.woods.asleep;
        looks.flag("sleeping", self.dozing)
    }
}
