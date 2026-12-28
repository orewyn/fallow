//! What a diver does with its own time: it plays with loose items, leaps and swims about.

use orewyn::chunks::mobs::{Jet, MobAction, MobSenses, MobWorld};
use orewyn::mobs::block_of;

use super::super::{Body, Wanted};
use super::water::{leap_way, surface};

/// How near an item it takes it, and the ticks before it plays again.
const TAKES: f64 = 1.5;
const RESTS: i32 = 100;
/// How far ahead and up it throws.
const THROWS: f64 = 4.0;
const TOSS: f64 = 2.0;
/// One chance in this many ticks to leap, the ticks to reach the surface for it, and the push.
const LEAPS: u32 = 200;
const RISES: u32 = 100;
const PUSH: [f64; 2] = [0.6, 0.7];
/// One chance in this many ticks to swim somewhere, and how far.
const SWIMS: u32 = 20;
const FAR: [i32; 2] = [10, 3];

/// The play of one diver.
#[derive(Default)]
pub(super) struct Play {
    /// The ticks before it takes another item.
    rest: u32,
    /// The ticks left to reach the surface and leap.
    leap: u32,
}

impl Play {
    /// Throws what it holds, or swims to an item and takes it. Returns whether it plays.
    fn item(&mut self, senses: &MobSenses<'_>, body: &mut Body, action: &mut MobAction) -> bool {
        self.rest = self.rest.saturating_sub(1);
        if senses.held.is_some() {
            let yaw = f64::from(senses.yaw).to_radians();
            let [x, y, z] = senses.feet;
            let at = [
                x - libm::sin(yaw) * THROWS,
                y + TOSS,
                z + libm::cos(yaw) * THROWS,
            ];
            action.throw_item = Some(at);
            self.rest = body.random.next_between(RESTS, 2 * RESTS).unsigned_abs();
            return true;
        }
        let Some(item) = senses.items.first().filter(|_| self.rest == 0) else {
            return false;
        };
        if body.distance_sq(item.feet) <= TAKES * TAKES {
            action.take = Some(item.id);
        } else {
            body.wanted = Some(Wanted::Stroll([block_of(item.feet)].into(), 1.0));
        }
        true
    }

    /// Rises to the surface and leaps. Returns whether it is at it.
    fn leap(&mut self, world: &dyn MobWorld, body: &mut Body, action: &mut MobAction) -> bool {
        if self.leap == 0 {
            if !body.chance(LEAPS) {
                return false;
            }
            self.leap = RISES;
        }
        self.leap -= 1;
        let at = block_of(body.feet);
        let top = surface(world, at);
        if top != at {
            body.wanted = Some(Wanted::Stroll([top].into(), 1.0));
        } else if let Some([dx, dz]) = leap_way(world, at, body.random.next_below(4)) {
            let [along, up] = PUSH;
            let push = [f64::from(dx) * along, up, f64::from(dz) * along];
            action.jet = Some(Jet::Push(push));
            self.leap = 0;
        }
        true
    }

    pub(super) fn tick(
        &mut self,
        senses: &MobSenses<'_>,
        world: &dyn MobWorld,
        body: &mut Body,
        action: &mut MobAction,
    ) {
        if self.item(senses, body, action) || self.leap(world, body, action) {
            return;
        }
        if !body.walking && body.chance(SWIMS) {
            body.walk_near(FAR, 1.0);
        }
    }
}
