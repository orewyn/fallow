//! Whom a diver swims for: the players who swim, and the one it leads.

use alloc::vec::Vec;

use orewyn::chunks::mobs::{MobPlayer, MobWorld};
use orewyn::mobs::block_of;

use super::super::Wanted;
use super::DiverMind;

/// How near a swimming player draws it, where it stays beside them, and the ticks between
/// two times that it says so.
const JOINS: f64 = 10.0;
const BESIDE: f64 = 2.5;
const SAYS: u32 = 10;
/// How near the column it leads to it stops, and how far ahead it aims, the farthest first.
const ARRIVES: f64 = 4.0;
const AHEAD: [f64; 3] = [12.0, 6.0, 2.0];
/// The speed modifiers of following a player and of leading one.
const FOLLOW: f32 = 1.4;
const LEADS: f32 = 1.3;

impl DiverMind {
    /// Swims on towards the column that it leads to. Returns whether it leads.
    pub(super) fn lead(&mut self, world: &dyn MobWorld) -> bool {
        let Some([x, z]) = self.notes.goal() else {
            return false;
        };
        let [from_x, from_y, from_z] = self.body.feet;
        let [dx, dz] = [f64::from(x) - from_x, f64::from(z) - from_z];
        let far = libm::hypot(dx, dz);
        if far <= ARRIVES {
            self.notes.arrive();
            return false;
        }
        // Nearer when the water ends before the far point.
        let wet = AHEAD.iter().find_map(|&ahead| {
            let step = ahead.min(far) / far;
            let [x, y, z] = block_of([from_x + dx * step, from_y, from_z + dz * step]);
            // The water near that height, which may rise or fall on the way.
            let near = [0, -1, 1, -3, 3].map(|up| [x, y + up, z]);
            let wet: Vec<_> = near.into_iter().filter(|&at| world.water(at)).collect();
            (!wet.is_empty()).then_some(wet)
        });
        self.body.wanted = wet.map(|wet| Wanted::Stroll(wet, LEADS));
        true
    }

    /// Stays beside the nearest player who swims. Returns whether there is one.
    pub(super) fn join(&mut self, world: &dyn MobWorld) -> bool {
        let swims = |p: &MobPlayer| p.frightening && world.water(block_of(p.feet));
        let Some((id, feet)) = self.body.nearest(JOINS, swims).map(|p| (p.id, p.feet)) else {
            return false;
        };
        if self.age % SAYS == 1 {
            self.notes.accompany(id);
        }
        self.body.look = Some(feet);
        self.body.wanted = Some(if self.body.distance_sq(feet) > BESIDE * BESIDE {
            Wanted::Follow(feet, FOLLOW)
        } else {
            Wanted::Stay
        });
        true
    }
}
