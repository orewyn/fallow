//! A mob that swims and breathes air, as vanilla's dolphin does: it comes up to breathe, swims
//! with players who swim, leads who fed it to a place, plays with items, leaps out of the
//! water, turns on whoever hurts it and flops about on land.
//!
//! `ponytail:` it takes in the air it has by the ticks it has been under, as the mind is not
//! told its air, and no rain wets it. Upgrade paths: its air and the weather as senses.

use alloc::sync::Arc;

use orewyn::chunks::mobs::{
    ClickAnswer, Jet, MobAction, MobAttack, MobAttributes, MobMind, MobSenses, MobWorld,
};
use orewyn::chunks::physics::{BUOYANCY, Drive};
use orewyn::chunks::ticks::TickRandom;
use orewyn::mobs::block_of;

use super::anger::Jaws;
use super::grudge::Grudge;
use super::head::Head;
use super::water_way::Way;
use super::{Body, Wanted};

mod company;
mod notes;
mod play;
mod water;

pub use notes::DiverNotes;
use play::Play;

/// The ticks under water after which it comes up: half of what it can hold.
const BREATHES: u32 = 2_400;
/// The speed modifiers of coming up and running after a target.
const RISES: f32 = 1.3;
const CHASE: f32 = 1.4;

/// What differs between divers.
#[derive(Debug, Clone, Copy)]
pub struct Diver {
    /// The `max_health` attribute.
    pub health: f32,
    /// The `attack_damage` attribute.
    pub damage: f32,
    /// The items that a player feeds it to be led.
    pub food: &'static [&'static str],
    /// The loose items that it plays with.
    pub toys: &'static [&'static str],
}

/// The mind of one diver.
pub struct DiverMind {
    kind: Diver,
    body: Body,
    way: Way,
    play: Play,
    head: Head,
    jaws: Jaws,
    grudge: Grudge,
    notes: Arc<DiverNotes>,
    /// The ticks that its eyes have been under water.
    under: u32,
    age: u32,
}

impl core::fmt::Debug for DiverMind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("DiverMind")
            .field("body", &self.body)
            .finish_non_exhaustive()
    }
}

impl DiverMind {
    /// The mind of a new mob of `kind`.
    #[must_use]
    pub fn new(kind: Diver, seed: u64) -> Self {
        Self {
            kind,
            body: Body::new(TickRandom::new(&[seed])),
            way: Way::default(),
            play: Play::default(),
            head: Head::default(),
            jaws: Jaws::default(),
            grudge: Grudge::default(),
            notes: Arc::default(),
            under: 0,
            age: 0,
        }
    }

    /// What it shares with the plugin that runs it.
    #[must_use]
    pub fn notes(&self) -> Arc<DiverNotes> {
        Arc::clone(&self.notes)
    }

    /// Comes up when it has been under for long. Returns whether it does.
    fn breathe(&mut self, senses: &MobSenses<'_>, world: &dyn MobWorld) -> bool {
        let [x, y, z] = senses.feet;
        let eyes = block_of([x, y + f64::from(senses.size[2]), z]);
        self.under = if world.water(eyes) { self.under + 1 } else { 0 };
        let low = self.under > BREATHES;
        if low {
            let top = water::surface(world, block_of(senses.feet));
            self.body.wanted = Some(Wanted::Stroll([top].into(), RISES));
        }
        low
    }

    /// Runs after whom it is angry at. Returns whether there is one.
    fn fight(&mut self, senses: &MobSenses<'_>, action: &mut MobAction) -> bool {
        action.target = self.grudge.tick(senses, &mut self.body.random);
        self.body.target = senses.target;
        self.body.attacking = senses.target.is_some();
        action.attack = self
            .jaws
            .tick(&self.body, senses.size)
            .then_some(MobAttack::Bite);
        if let Some(at) = senses.target {
            self.body.wanted = Some(Wanted::Follow(at, CHASE));
        }
        senses.target.is_some()
    }

    /// Takes the food of a player who clicked it with some.
    fn eat(&mut self, senses: &MobSenses<'_>, action: &mut MobAction) {
        let fed = senses.clicked.filter(|click| {
            let item = click.item.as_str();
            self.kind.food.contains(&item)
        });
        if let Some(click) = fed {
            action.answer = Some(ClickAnswer::Use);
            self.notes.feed(click.player);
        }
    }

    /// Flops about, as one that lies on land does.
    fn flop(&mut self, senses: &MobSenses<'_>, action: &mut MobAction) {
        self.way.stop();
        if !senses.on_ground {
            return;
        }
        let mut side = || f64::from(self.body.random.next_between(-200, 200)) / 1000.0;
        let push = [side(), 0.5, side()];
        action.jet = Some(Jet::Push(push));
        #[expect(clippy::cast_precision_loss, reason = "degrees")]
        let yaw = self.body.random.next_between(-180, 180) as f32;
        (action.yaw, action.head) = (yaw, [yaw, 0.0]);
    }

    fn swim(&mut self, senses: &MobSenses<'_>, world: &mut dyn MobWorld, action: &mut MobAction) {
        action.drive = Drive::AFLOAT;
        self.body.walking = self.way.walking();
        self.body.look = None;
        let busy = self.breathe(senses, world)
            || self.fight(senses, action)
            || self.lead(world)
            || self.join(world);
        if !busy {
            self.play.tick(senses, world, &mut self.body, action);
        }
        let wanted = self.body.wanted.take();
        self.way.plan(wanted, senses, world, &mut self.body.random);
        let swims = self.way.steer(senses, true, action);
        let eye_y = senses.feet[1] + f64::from(senses.size[2]);
        let (yaw, head) = self
            .head
            .turn(senses, self.body.look, eye_y, action.yaw, swims);
        (action.yaw, action.head) = (yaw, head);
        action.drive.floats = true;
        action.drive.flight.get_or_insert(BUOYANCY);
    }
}

impl MobMind for DiverMind {
    fn tick(&mut self, senses: MobSenses<'_>, world: &mut dyn MobWorld) -> MobAction {
        let wet = world.water(block_of(senses.feet));
        self.notes.set_wet(wet);
        self.age = self.age.wrapping_add(1);
        self.body.see(senses.feet, senses.players);
        // Attributes of its own mark it as seen.
        let attributes = senses.attributes.is_none().then_some(MobAttributes {
            speed: 1.0,
            jump: 0.42,
            health: self.kind.health,
            strength: 0,
        });
        let mut action = MobAction {
            attributes,
            ..MobAction::facing(senses.yaw)
        };
        self.eat(&senses, &mut action);
        if wet {
            self.swim(&senses, world, &mut action);
        } else {
            self.flop(&senses, &mut action);
        }
        action
    }
}
