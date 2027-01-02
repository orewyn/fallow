//! A mob that lives in water and walks on land, as vanilla's axolotl does: it swims about, hunts,
//! follows food and breeds, goes back to water and lies still while it plays dead.
//!
//! `ponytail:` it sees through walls, and it chases faster than vanilla's, so as to catch its
//! prey. Upgrade paths: the sight of mobs as a sense, and vanilla's swimming by the tick.

use alloc::boxed::Box;
use alloc::sync::Arc;
use core::sync::atomic::Ordering;

use orewyn::chunks::mobs::{
    MobAction, MobAttack, MobAttributes, MobLooks, MobMind, MobSenses, MobTarget, MobWorld,
};
use orewyn::chunks::physics::{BUOYANCY, Drive};
use orewyn::chunks::ticks::TickRandom;
use orewyn::mobs::goals::{Goal, GoalSelector, is_full_tick};

use super::breed::Breed;
use super::dig::{Dig, Digging};
use super::follow_parent::FollowParent;
use super::head::Head;
use super::home::Home;
use super::panic::Panic;
use super::stroll::Stroll;
use super::tempt::Tempt;
use super::{Body, Wanted, block_of};
use crate::foods::Foods;

mod hunt;
mod notes;
mod way;

use hunt::Hunt;
pub use notes::Notes;
use way::Way;

/// The speed modifiers of swimming about, of following and of a baby's following.
const IDLE: f32 = 0.7;
const FOLLOW: f32 = 0.9;
const KEEP_UP: f32 = 1.0;
/// The speed modifier of one that runs away.
const RUN: f32 = 1.2;
/// One chance in this many ticks to swim somewhere.
const SWIM: u32 = 40;

/// What differs between amphibians.
#[derive(Debug, Clone, Copy)]
pub struct Amphibian {
    /// The `max_health` attribute.
    pub health: f32,
    /// The `attack_damage` attribute.
    pub damage: f32,
    /// The items that it follows and breeds by.
    pub food: &'static [&'static str],
    /// The types that it hunts when it has not hunted for a while, without `minecraft:`.
    pub hunts: &'static [&'static str],
    /// The types that it always goes for.
    pub hates: &'static [&'static str],
    /// The variants that a new one has one of.
    pub variants: &'static [&'static str],
    /// The variant of one baby in `rare_one_in`.
    pub rare: &'static str,
    /// The chance of the rare variant.
    pub rare_one_in: u32,
    /// The speed on land.
    pub land: f32,
    /// Whether it breeds for an egg that it carries to its home beach and lays there, runs
    /// when hurt and drops what its laying rule says when it grows up. [`Nests`](crate::Nests)
    /// keeps its home and its egg.
    pub nests: bool,
}

/// The mind of one amphibian.
pub struct AmphibianMind {
    kind: Amphibian,
    goals: GoalSelector<Body, dyn Goal<Body> + Send>,
    body: Body,
    way: Way,
    hunt: Hunt,
    head: Head,
    notes: Arc<Notes>,
    /// Whether it last said that it plays dead.
    lies: bool,
    /// Whether it was a baby at its last tick.
    young: bool,
    age: u32,
    spread: u32,
}

impl core::fmt::Debug for AmphibianMind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("AmphibianMind")
            .field("body", &self.body)
            .finish_non_exhaustive()
    }
}

impl AmphibianMind {
    /// The mind of a new mob of `kind`. `foods` says what the tags that it follows hold.
    #[must_use]
    pub fn new(kind: Amphibian, seed: u64, foods: &Foods) -> Self {
        let mut goals: GoalSelector<Body, dyn Goal<Body> + Send> = GoalSelector::default();
        goals.add_boxed(3, Box::new(Breed::new(IDLE, false)));
        goals.add_boxed(4, Box::new(Tempt::new(foods.items(kind.food), FOLLOW)));
        if kind.nests {
            goals.add_boxed(1, Box::new(Panic::new(RUN)));
            goals.add_boxed(2, Box::new(Dig::new(Digging::NEST)));
            goals.add_boxed(5, Box::new(Home));
        } else {
            goals.add_boxed(6, Box::new(FollowParent::new(KEEP_UP)));
        }
        goals.add_boxed(8, Box::new(Stroll::every(IDLE, SWIM)));
        Self {
            kind,
            goals,
            body: Body::new(TickRandom::new(&[seed])),
            way: Way::default(),
            hunt: Hunt::default(),
            head: Head::default(),
            notes: Arc::default(),
            lies: false,
            young: false,
            age: 0,
            spread: u32::from(seed.is_multiple_of(2)),
        }
    }

    /// What it shares with the plugin that runs it.
    #[must_use]
    pub fn notes(&self) -> Arc<Notes> {
        Arc::clone(&self.notes)
    }

    fn think(&mut self, senses: &MobSenses<'_>) {
        self.body.see(senses.feet, senses.players);
        (self.body.baby, self.body.in_love) = (senses.baby, senses.in_love);
        (self.body.mate, self.body.walking) = (None, self.way.walking());
        self.body.hurt = senses.hurt;
        self.body.remember(senses.forage);
        self.body.peers.clear();
        let others = senses.peers.iter().filter(|p| p.id != senses.id);
        self.body.peers.extend(others.copied());
        self.age = self.age.saturating_add(1);
        if is_full_tick(self.age, self.spread) {
            self.goals.tick(&mut self.body);
        } else {
            self.goals.tick_running(&mut self.body, false);
        }
    }

    /// The variant of one that has none, and that of a baby that was just born.
    pub(super) fn variant(&mut self, senses: &MobSenses<'_>) -> Option<&'static str> {
        if self.kind.variants.is_empty() {
            return None;
        }
        let born = senses.baby && senses.parents.is_some() && senses.attributes.is_none();
        let random = &mut self.body.random;
        if born && random.next_below(self.kind.rare_one_in) == 0 {
            return Some(self.kind.rare);
        }
        let count = u32::try_from(self.kind.variants.len()).unwrap_or(1);
        let picked = usize::try_from(random.next_below(count.max(1))).unwrap_or(0);
        let new = senses.variant.is_none();
        new.then(|| self.kind.variants.get(picked).copied())
            .flatten()
    }

    /// Whether one that nests has grown up since its last tick.
    fn grew_up(&mut self, baby: bool) -> bool {
        let was = core::mem::replace(&mut self.young, baby);
        self.kind.nests && was && !baby
    }

    /// What changes of how it looks.
    fn looks(&mut self, senses: &MobSenses<'_>) -> MobLooks {
        let mut looks = MobLooks::default();
        if let Some(variant) = self.variant(senses) {
            looks = looks.name("variant", variant);
        }
        let dead = self.notes.playing_dead();
        if dead != self.lies {
            self.lies = dead;
            looks = looks.flag("playing_dead", dead);
        }
        looks
    }

    /// Counts down playing dead. It ends out of water.
    fn lie(&mut self, wet: bool) -> bool {
        self.notes.wet.store(wet, Ordering::Relaxed);
        let left = self.notes.dead.load(Ordering::Relaxed);
        let left = if wet { left.saturating_sub(1) } else { 0 };
        self.notes.dead.store(left, Ordering::Relaxed);
        left > 0
    }
}

impl MobMind for AmphibianMind {
    fn tick(&mut self, senses: MobSenses<'_>, world: &mut dyn MobWorld) -> MobAction {
        let wet = world.water(block_of(senses.feet));
        let dead = self.lie(wet);
        let looks = self.looks(&senses);
        // Attributes of its own mark it as seen, and give its babies `parents`.
        let attributes = senses.attributes.is_none().then_some(MobAttributes {
            speed: 1.0,
            jump: 0.42,
            health: self.kind.health,
            strength: 0,
        });
        let mut action = MobAction {
            looks,
            attributes,
            lays: self.grew_up(senses.baby),
            ..MobAction::facing(senses.yaw)
        };
        if wet {
            action.drive = Drive::AFLOAT;
        }
        if dead {
            self.way.stop();
            action.target = MobTarget::Nobody;
            return action;
        }
        self.think(&senses);
        let (target, prey, bites) = self.hunt.tick(&self.kind, &senses, world);
        if let Some(at) = prey {
            self.body.wanted = Some(Wanted::Follow(at, hunt::CHASE));
        } else if let Some(holder) = senses.leash {
            self.body.wanted = Some(super::leash::wanted(senses.feet, holder));
        }
        action.target = target;
        action.attack = bites.then_some(MobAttack::Bite);
        action.mate = self.body.mate.take();
        action.lays |= core::mem::take(&mut self.body.found);
        let wanted = self.body.wanted.take();
        self.way.plan(wanted, &senses, world, &mut self.body);
        let walks = self.way.steer(&senses, wet, self.kind.land, &mut action);
        let eye_y = senses.feet.y + f64::from(senses.size[2]);
        let (yaw, head) = self
            .head
            .turn(&senses, self.body.look, eye_y, action.yaw, walks);
        (action.yaw, action.head) = (yaw, head);
        action.drive.floats = true;
        if wet {
            action.drive.flight.get_or_insert(BUOYANCY);
        }
        action
    }
}
