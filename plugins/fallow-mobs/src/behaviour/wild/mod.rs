//! What a wild hunter senses beyond the other animals, and what its goals answer with.

use orewyn::chunks::mobs::{MobItem, MobNear, MobSenses, MobWorld};
use orewyn::mobs::block_of;

pub(super) mod browse;
pub(super) mod fetch;
pub(super) mod nap;
pub(super) mod pounce;

/// What a mob that lives by hunting and foraging does.
#[derive(Debug, Clone, Copy)]
pub struct Wild {
    /// The types that it pounces on, without `minecraft:`.
    pub hunts: &'static [&'static str],
    /// The damage of one pounce.
    pub damage: f32,
    /// The types that it runs from.
    pub shuns: &'static [&'static str],
    /// The blocks whose berries it eats. It walks to the nearest one.
    pub bushes: &'static [&'static str],
    /// The items that it would rather carry than any other.
    pub eats: &'static [&'static str],
    /// The loose items that it picks up.
    pub finds: &'static [&'static str],
    /// What a new one can carry, each with the chance of one in this many.
    pub gear: &'static [(&'static str, u32)],
}

/// The blocks above that are looked at for a roof.
const ROOF: i32 = 12;
/// The blocks within which a shunned mob is too near.
const TOO_NEAR: f64 = 8.0;

/// What one wild mob knows, and what its goals ask of it in this tick.
#[derive(Debug, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts, not a state"
)]
pub(in crate::behaviour) struct Woods {
    /// The mob that it runs from: a player who frightens it, or a mob that it shuns.
    pub(super) danger: Option<[f64; 3]>,
    /// The nearest mob that it hunts.
    pub(super) prey: Option<MobNear>,
    /// The nearest loose item that it wants.
    pub(super) item: Option<MobItem>,
    /// The item that it carries.
    pub(super) held: Option<alloc::string::String>,
    /// The nearest bush, as last seen.
    pub(super) bush: Option<[i32; 3]>,
    /// It is day and dry, which a mob that sleeps by day needs.
    pub(super) day: bool,
    /// There is a block above it.
    pub(super) sheltered: bool,
    pub(super) on_ground: bool,
    pub(super) yaw: f32,
    /// It sleeps.
    pub(super) asleep: bool,
    /// The mob that it goes for.
    pub(super) hunting: Option<u128>,
    /// It takes this loose item now.
    pub(super) take: Option<u128>,
    /// It throws what it carries towards this point now.
    pub(super) throw: Option<[f64; 3]>,
    /// It bites with this damage now.
    pub(super) bite: Option<f32>,
    /// It leaps now.
    pub(super) leap: bool,
}

impl Woods {
    /// Takes in what `senses` says, and forgets what was asked in the last tick.
    pub(in crate::behaviour) fn observe(
        &mut self,
        wild: &Wild,
        senses: &MobSenses<'_>,
        world: &dyn MobWorld,
    ) {
        self.carry(senses);
        (self.bite, self.leap) = (None, false);
        let feet = senses.feet;
        let near = |at: [f64; 3]| {
            let far: f64 = (0..3).map(|i| (at[i] - feet[i]) * (at[i] - feet[i])).sum();
            far <= TOO_NEAR * TOO_NEAR
        };
        let shunned =
            (senses.near.iter()).find(|m| wild.shuns.contains(&m.kind.as_str()) && near(m.feet));
        self.danger = senses.threat.or_else(|| shunned.map(|m| m.feet));
        // The mobs near come nearest first, as the items do.
        let prey = |m: &&MobNear| wild.hunts.contains(&m.kind.as_str());
        self.prey = senses.near.iter().find(prey).cloned();
        if let Some(forage) = senses.forage {
            self.day = !forage.homeward;
            if let Some(found) = forage.found {
                self.bush = found.flower;
            }
        }
        let [x, y, z] = block_of(feet);
        self.sheltered = (1..=ROOF).any(|up: i32| world.solid([x, y + up, z]));
        self.on_ground = senses.on_ground;
    }

    /// Takes in only what a mob that picks up items needs, and forgets what it asked to do
    /// with them.
    pub(in crate::behaviour) fn carry(&mut self, senses: &MobSenses<'_>) {
        (self.take, self.throw, self.yaw) = (None, None, senses.yaw);
        self.item = senses.items.first().cloned();
        self.held = senses.held.map(|stack| stack.item.clone());
    }
}
