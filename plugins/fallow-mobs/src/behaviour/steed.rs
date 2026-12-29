//! A mount that is tamed by riding, as vanilla's horses and their kin: it throws its rider off
//! until it gives in, has a speed, jump and health of its own, and breeds only when tamed.
//! Around its [`Mind`] as an animal, this adds what only a mount does.

use crate::foods::Foods;
use alloc::boxed::Box;
use alloc::string::ToString;
use alloc::vec::Vec;

use orewyn::chunks::mobs::{MobAction, MobBatch, MobMind, MobPeer, MobSenses, MobWorld};
use orewyn::chunks::ticks::TickRandom;

use super::{Animal, Mind};
use crate::kinds::Kind;

pub(super) mod heredity;

/// One chance in this many ticks that a wild mount settles on what to make of its rider.
const DECIDES_ONE_IN: u32 = 50;
/// The temper at which a mount always gives in, and what each throw adds to it.
const TEMPER: u32 = 100;
const TEMPER_STEP: u32 = 5;

/// What differs between the mounts.
#[derive(Debug, Clone, Copy)]
pub struct Steed {
    /// How it walks, follows food and what feeds it.
    pub animal: Animal,
    /// The `movement_speed` and `jump_strength` of each, or `None` to draw them for each
    /// one as vanilla does for a horse.
    pub pace: Option<(f64, f64)>,
    /// The items of its body slot.
    pub wears: &'static [&'static str],
    /// The columns of 3 slots of the chest that it takes; 0 takes none.
    pub chest: u8,
    /// The types that it has a baby with, its own among them, and the type of that baby.
    /// Empty for one that has none.
    pub crosses: &'static [(&'static str, &'static str)],
}

/// The mind of one mount.
///
/// `ponytail:` its temper is in the plugin's memory and food does not raise it. Upgrade path:
/// answer a click with each food, and keep the temper with the mob.
#[derive(Debug)]
pub(crate) struct SteedMind {
    mind: Mind,
    steed: Steed,
    random: TickRandom,
    temper: u32,
}

impl SteedMind {
    pub(crate) fn new(mount: &Steed, seed: u64) -> Self {
        let mount = *mount;
        Self {
            mind: Mind::new(mount.animal, seed, &Foods::default()),
            steed: mount,
            random: TickRandom::new(&[seed, u64::from(DECIDES_ONE_IN)]),
            temper: 0,
        }
    }

    /// The type of the baby with the mob of the type `kind`.
    fn baby_with(&self, kind: &str) -> Option<&'static str> {
        let found = self.steed.crosses.iter().find(|(other, _)| *other == kind);
        found.map(|&(_, baby)| baby)
    }

    /// Its own kind, and while it is in love, those of the other kinds that it has a baby
    /// with.
    fn partners(&self, senses: &MobSenses<'_>) -> Vec<MobPeer> {
        let mut partners = senses.peers.to_vec();
        if senses.in_love {
            let crossed = senses.near.iter();
            let crossed = crossed.filter(|n| n.in_love && self.baby_with(&n.kind).is_some());
            partners.extend(crossed.map(|n| MobPeer {
                id: n.id,
                feet: n.feet,
                baby: false,
                in_love: true,
            }));
        }
        partners
    }

    /// Whether a wild mount throws its rider off now, or gives in to them.
    fn break_in(&mut self, action: &mut MobAction) {
        if self.random.next_below(DECIDES_ONE_IN) != 0 {
            return;
        }
        if self.random.next_below(TEMPER) < self.temper {
            action.tames = true;
        } else {
            self.temper = (self.temper + TEMPER_STEP).min(TEMPER);
            action.throws = true;
        }
    }
}

impl MobMind for SteedMind {
    fn tick(&mut self, senses: MobSenses<'_>, world: &mut dyn MobWorld) -> MobAction {
        let ridden_wild = !senses.tamed && !senses.riders.is_empty();
        let partners = self.partners(&senses);
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a speed from 0 to 2 keeps what counts in an f32"
        )]
        let own = senses.attributes.map(|a| a.speed as f32);
        self.mind.speed = own.unwrap_or(self.steed.animal.speed);
        // A wild mount that is ridden runs about as a hurt animal does, at the same speed.
        // A tamed one follows nobody.
        let animal = MobSenses {
            peers: &partners,
            hurt: senses.hurt || ridden_wild,
            attacked: senses.attacked && !ridden_wild,
            owner: None,
            ..senses
        };
        let mut action = self.mind.tick(animal, world);
        let mate = action.mate;
        let other = senses.near.iter().find(|n| Some(n.id) == mate);
        action.baby = other
            .and_then(|n| self.baby_with(&n.kind))
            .map(ToString::to_string);
        if senses.attributes.is_none() {
            action.attributes = Some(match senses.parents {
                Some(parents) => heredity::foal(parents, &mut self.random),
                None => heredity::drawn(self.steed.pace, &mut self.random),
            });
        }
        if ridden_wild {
            self.break_in(&mut action);
        }
        action
    }
}

/// The mind of a new mount.
pub(crate) fn mind(mount: &Steed, seed: u64) -> Box<dyn MobMind> {
    Box::new(SteedMind::new(mount, seed))
}

/// Takes the love of each mount of a batch that may have no baby now: a wild one, and one that
/// is ridden. A plugin with mounts passes each batch through this before the minds choose.
pub fn settle_mounts(batch: &mut MobBatch) {
    let held: Vec<u128> = batch
        .mobs
        .iter()
        .filter(|m| matches!(Kind::of(&m.kind), Some(Kind::Rides(_))))
        .filter(|m| !m.tamed || !m.riders.is_empty())
        .map(|m| m.id)
        .collect();
    if held.is_empty() {
        return;
    }
    for mob in &mut batch.mobs {
        mob.in_love &= !held.contains(&mob.id);
        for near in &mut mob.near {
            near.in_love &= !held.contains(&near.id);
        }
    }
    for (_, peers) in &mut batch.peers {
        for peer in peers {
            peer.in_love &= !held.contains(&peer.id);
        }
    }
}
