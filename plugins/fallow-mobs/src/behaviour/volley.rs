//! Hovering over a target and shooting at it in volleys, as the `Blaze` of vanilla does: it
//! charges, shoots a few times in quick succession and rests. It shoots only what it sees, and
//! leaves a target that is within 2 blocks to its bite.
//!
//! `ponytail:` it comes nearer only from the ground, as no path is found from the air. Upgrade
//! path: a straight drive at the target while it falls.

use alloc::vec::Vec;
use orewyn::chunks::Vec3;
use orewyn::chunks::mobs::{Jet, MobAttack, MobLooks, MobProjectile, MobSenses, MobShot};
use orewyn::chunks::ticks::TickRandom;

use super::Mind;
use super::body::distance_sq;

/// The square of the blocks within which it bites and does not shoot.
pub(super) const BITES_WITHIN_SQ: f64 = 4.0;
/// The ticks between two choices of how high over its target it stays.
const HEIGHT_EVERY: u16 = 100;
/// The mean and the spread of how far its eyes stay below those of its target at most.
const HEIGHT: [f64; 2] = [0.5, 6.891];
/// The climb that it works up to, and the part of the way there that it makes in a tick.
const CLIMB: [f64; 2] = [0.3, 0.3];
/// A player's eyes and middle are this high.
const EYES: f64 = 1.62;
const MIDDLE: f64 = 0.9;
/// How far below its eyes a shot starts, as the instance starts it.
const BELOW_EYES: f64 = 0.1;
/// The scatter of a shot for each fourth root of the square of the distance.
const SCATTER: f64 = 2.297 * 0.5;

/// A number from 0 to 1.
fn unit(random: &mut TickRandom) -> f64 {
    f64::from(random.next_below(1 << 20)) / f64::from(1_u32 << 20)
}

/// What differs between those that shoot in volleys.
#[derive(Debug, Clone, Copy)]
pub struct Volley {
    /// What it shoots.
    pub projectile: MobProjectile,
    /// The speed that a shot starts with, in blocks a tick.
    pub speed: f32,
    /// The shots of one volley.
    pub shots: u8,
    /// The ticks that it charges before the first shot.
    pub charge: u16,
    /// The ticks between two shots.
    pub gap: u16,
    /// The ticks after the last shot, before it charges again.
    pub rest: u16,
}

/// Where one shooter is in its volley.
#[derive(Debug)]
pub(super) struct Barrage {
    volley: &'static Volley,
    /// The ticks until the next step of the volley.
    wait: u16,
    /// The steps taken: the charge, then one for each shot.
    step: u8,
    /// The ticks until it chooses its height again.
    height_in: u16,
    height: f64,
}

impl Barrage {
    pub(super) fn new(volley: &'static Volley) -> Self {
        Self {
            volley,
            wait: 0,
            step: 0,
            height_in: 0,
            height: HEIGHT[0],
        }
    }

    /// The next step of the volley, now that the wait is over. Whether it shoots.
    fn advance(&mut self) -> bool {
        self.step += 1;
        if self.step == 1 {
            self.wait = self.volley.charge;
            return false;
        }
        if self.step <= self.volley.shots + 1 {
            self.wait = self.volley.gap;
            return true;
        }
        (self.wait, self.step) = (self.volley.rest, 0);
        false
    }

    /// One tick at a target whose feet are at `at`: the shot that it takes now.
    fn tick(
        &mut self,
        senses: &MobSenses<'_>,
        at: Vec3,
        random: &mut TickRandom,
    ) -> Option<MobShot> {
        self.wait = self.wait.saturating_sub(1);
        let far_sq = distance_sq(senses.feet, at);
        if !senses.sees_target || far_sq < BITES_WITHIN_SQ || self.wait > 0 || !self.advance() {
            return None;
        }
        let Vec3 { x, y, z } = senses.feet;
        let [_, height, eyes] = senses.size.map(f64::from);
        let spread = SCATTER * libm::sqrt(libm::sqrt(far_sq));
        let mut near = |to: f64| to + spread * (unit(random) - unit(random));
        let way = [
            near(at.x - x),
            at.y + MIDDLE - y - height / 2.0,
            near(at.z - z),
        ];
        let from = y + eyes - BELOW_EYES;
        Some(MobShot {
            projectile: self.volley.projectile,
            at: [x + way[0], from + way[1], z + way[2]].into(),
            speed: self.volley.speed,
            spread: 0.0,
            damage: 0.0,
            effects: Vec::new(),
        })
    }

    /// Whether it glows: from the start of a charge to the end of its volley.
    fn charged(&self) -> bool {
        self.step > 0
    }

    /// The push that lifts it while its eyes are not high enough over those of its target.
    fn lift(&mut self, senses: &MobSenses<'_>, at: Vec3, random: &mut TickRandom) -> Option<Jet> {
        if self.height_in == 0 {
            self.height_in = HEIGHT_EVERY;
            self.height = HEIGHT[0] + HEIGHT[1] * (unit(random) - unit(random));
        }
        self.height_in -= 1;
        let eyes = senses.feet.y + f64::from(senses.size[2]);
        if at.y + EYES <= eyes + self.height {
            return None;
        }
        let Vec3 { x, y, z } = senses.velocity;
        Some(Jet::Push([x, y + (CLIMB[0] - y) * CLIMB[1], z].into()))
    }
}

impl Mind {
    /// The shot and the lift of one that shoots in volleys, and what it shows of its charge.
    pub(super) fn volley(
        &mut self,
        senses: &MobSenses<'_>,
        looks: &mut MobLooks,
    ) -> (Option<MobAttack>, Option<Jet>) {
        let Some(barrage) = self.barrage.as_mut() else {
            return (None, None);
        };
        let was = barrage.charged();
        let target = self.body.target.filter(|_| self.body.attacking);
        let random = &mut self.body.random;
        let (shot, lift) = if let Some(at) = target {
            (
                barrage.tick(senses, at, random),
                barrage.lift(senses, at, random),
            )
        } else {
            (barrage.wait, barrage.step) = (0, 0);
            (None, None)
        };
        if barrage.charged() != was {
            *looks = core::mem::take(looks).flag("charged", barrage.charged());
        }
        (shot.map(MobAttack::Shoot), lift)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_volley_charges_shoots_three_times_and_rests() {
        static THREE: Volley = Volley {
            projectile: MobProjectile::SmallFireball,
            speed: 0.1,
            shots: 3,
            charge: 60,
            gap: 6,
            rest: 100,
        };
        let mut barrage = Barrage::new(&THREE);
        let shots: Vec<u32> = (0..500)
            .filter(|_| {
                barrage.wait = barrage.wait.saturating_sub(1);
                barrage.wait == 0 && barrage.advance()
            })
            .collect();
        assert_eq!(shots, [60, 66, 72, 238, 244, 250, 416, 422, 428]);
    }
}
