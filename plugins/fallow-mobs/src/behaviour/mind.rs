//! One animal from tick to tick: its goals, the path that it walks and where its head points.

use super::block_of;
use orewyn::chunks::mobs::{ClickAnswer, MobAction, MobMind, MobSenses, MobWorld};
use orewyn::chunks::physics::Drive;
use orewyn::mobs::goals::is_full_tick;

use super::anger::Jaws;
use super::body::distance_sq;
use super::breach::Breach;
use super::collar::Collar;
use super::curl::Curling;
use super::goal_set::Goals;
use super::grudge::Grudge;
use super::guard::Watch;
use super::head::Head;
use super::hop::Hop;
use super::hunt::Hunt;
use super::lay::Lay;
use super::leash;
use super::swell::Charge;
use super::way::Path;
use super::wild::Wild;
use super::{Body, SEEN, SHUNNED_BLOCK};

mod fight;
mod spawn;

/// The jump strength of a leap at prey.
const LEAP: f32 = 0.5;

/// The mind of one animal.
pub struct Mind {
    grazes: bool,
    pub(super) speed: f32,
    pub(super) flight: Option<f32>,
    goals: Goals,
    pub(super) body: Body,
    pub(super) path: Option<Path>,
    /// The wait for the next egg of one that lays.
    pub(super) lay: Option<Lay>,
    /// The shell of one that rolls up.
    pub(super) curling: Option<Curling>,
    /// The hops of one that hops.
    hop: Option<Hop>,
    head: Head,
    /// The collar of one that wears one.
    collar: Option<Collar>,
    jaws: Jaws,
    /// Whom one that fights back is angry at.
    grudge: Option<Grudge>,
    /// What one that guards its young goes for of itself.
    guard: Option<Watch>,
    /// Whom one that goes for players on sight has seen.
    hunt: Option<Hunt>,
    /// The fuse of one that explodes.
    pub(super) charge: Option<Charge>,
    breach: Breach,
    /// How far its paths reach: the `follow_range` attribute.
    pub(super) follow_range: f32,
    /// How much faster a baby of it is.
    baby_speed: f32,
    /// Whether one that rears up last said that it stands.
    standing: Option<bool>,
    /// What one that hunts and forages does.
    wild: Option<&'static Wild>,
    /// Whether one that sleeps last said that it does.
    dozing: bool,
    age: u32,
    /// Spreads the mobs over the two kinds of ticks.
    spread: u32,
}

impl core::fmt::Debug for Mind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Mind")
            .field("body", &self.body)
            .finish_non_exhaustive()
    }
}

impl Mind {
    fn choose(&mut self, senses: &MobSenses<'_>, world: &dyn MobWorld) {
        self.body.feet = senses.feet;
        self.body.grazeable = self.grazes && world.grazeable(block_of(senses.feet));
        self.body.graze = None;
        self.body.eye_y = senses.feet.y + f64::from(senses.size[2]);
        self.body.walking = self.path.is_some();
        self.body.see(senses.feet, senses.players);
        (self.body.baby, self.body.in_love) = (senses.baby, senses.in_love);
        // One that rolls up, and a grown one that guards its young, runs from its
        // surroundings only, not from who hits it.
        let stays = self.curling.is_some() || (self.guard.is_some() && !senses.baby);
        self.body.hurt = senses.hurt && !(stays && senses.attacked);
        (self.body.sitting, self.body.owner) = (senses.sitting, senses.owner);
        self.body.target = senses.target;
        self.body.tamed = senses.tamed;
        (self.body.sees_target, self.body.ignited) = (senses.sees_target, senses.ignited);
        self.body.feared.clear();
        self.body.feared.extend_from_slice(senses.feared);
        self.body.shunned.clear();
        let blocks = senses.near.iter().filter(|m| m.kind == SHUNNED_BLOCK);
        self.body.shunned.extend(blocks.map(|m| m.feet));
        self.body.loot = senses.items.first().map(|item| item.feet);
        self.body.mate = None;
        self.body.peers.clear();
        if senses.baby || senses.in_love || self.guard.is_some() {
            let others = senses.peers.iter().filter(|p| p.id != senses.id);
            let near = others.filter(|p| distance_sq(senses.feet, p.feet) <= SEEN * SEEN);
            self.body.peers.extend(near);
        }
        self.remember(senses);
        if let Some(wild) = self.wild {
            self.body.woods.observe(wild, senses, world);
        }
        self.age = self.age.saturating_add(1);
        if is_full_tick(self.age, self.spread) {
            self.goals.tick(&mut self.body);
        } else {
            self.goals.tick_running(&mut self.body, false);
        }
    }

    /// Takes in what a mob that lives in a hive senses.
    fn remember(&mut self, senses: &MobSenses<'_>) {
        let Some(forage) = senses.forage else {
            return;
        };
        let hive = &mut self.body.hive;
        (hive.nectar, hive.homeward) = (forage.nectar, forage.homeward);
        hive.without_nectar = if forage.nectar {
            0
        } else {
            hive.without_nectar.saturating_add(1)
        };
        (hive.enter, hive.gathered) = (None, false);
        if let Some(found) = forage.found {
            (hive.flower, hive.home) = (found.flower, found.hive);
        }
    }
}

impl MobMind for Mind {
    fn tick(&mut self, senses: MobSenses<'_>, world: &mut dyn MobWorld) -> MobAction {
        let curl = self.curl(&senses, world);
        if self.curling.as_ref().is_some_and(Curling::curled) {
            return self.lie(&senses, curl);
        }
        self.choose(&senses, world);
        if let Some(holder) = senses.leash {
            self.body.wanted = Some(leash::wanted(senses.feet, holder));
        }
        let teleport = self.jump(world);
        self.plan(&senses, world);
        let step = self.walk(&senses);
        let walks = step.is_some();
        let (yaw, mut drive) = step.unwrap_or_else(|| (senses.yaw, Drive::default()));
        drive.floats = true;
        let hop = self.hop.as_mut().and_then(|hop| {
            let pace = self.path.as_ref().map_or(0.0, |p| p.speed);
            hop.step(senses.on_ground, walks, pace, &mut drive)
        });
        if self.flight.is_some() {
            let climb = self
                .path
                .as_ref()
                .map_or(0.0, |p| p.walk.climb(senses.feet));
            drive = drive.flying(climb);
        }
        drive.jump |= world.water(block_of(senses.feet));
        let (look, eye_y) = (self.body.look, self.body.eye_y);
        let (yaw, head) = self.head.turn(&senses, look, eye_y, yaw, walks);
        let mate = self.body.mate.take();
        let lays = self.shed(&senses) | core::mem::take(&mut self.body.found);
        // One that explodes does not bite.
        let bites = self.charge.is_none() && self.jaws.tick(&self.body, senses.size);
        let fuse = self.swell(&senses);
        if senses.baby {
            drive.speed *= self.baby_speed;
        }
        let door = self.breach.tick(&senses, world, yaw, walks);
        let target = self.target(&senses);
        let mut looks = self.rear();
        let dyed = self.collar.as_mut().and_then(|c| c.dye(&senses));
        if let Some(color) = dyed {
            looks = looks.name("collar_color", color);
        }
        let looks = self.doze(looks);
        MobAction {
            target,
            attack: self.attack(bites),
            head,
            drive,
            mate,
            lays,
            hop: hop.or_else(|| self.body.woods.leap.then_some(LEAP)),
            teleport,
            enter: self.body.hive.enter.take(),
            gathered: core::mem::take(&mut self.body.hive.gathered),
            graze: self.body.graze.take(),
            curl,
            fuse,
            door,
            looks,
            take: self.body.woods.take,
            throw_item: self.body.woods.throw,
            answer: dyed.map(|_| ClickAnswer::Use),
            ..MobAction::facing(yaw)
        }
    }
}
