//! The mind of a mob that lives in a town: it walks about by day, meets at a bell, sleeps in
//! its bed at night, opens the doors on its way and runs from danger. It names no mob: who
//! runs it says what it is afraid of, and gives it its bed, its bell and the hour.
//!
//! `ponytail:` no look at who it meets, no gossip and no hiding place but its bed. Upgrade
//! path: the gossip of orewyn's villagers-and-raids prompt.

use super::block_of;
use orewyn::chunks::mobs::{MobAction, MobLooks, MobMind, MobSenses, MobWorld};
use orewyn::chunks::physics::Drive;
use orewyn::chunks::ticks::TickRandom;
use orewyn::chunks::{BlockPos, Vec3};

use super::Activity;
use super::body::{block_centre, distance_sq};
use super::head::Head;

mod bed;
mod doors;
mod walk;

pub use bed::Bed;
pub use doors::DoorMove;
use doors::Doors;
use walk::Walker;

/// The `movement_speed` attribute of a villager, at the speed modifiers of walking and of
/// running away.
const WALK: f32 = 0.25;
const RUN: f32 = 0.375;
/// The square of how close to the head of its bed it lies down.
const BEDSIDE: f64 = 4.0;
/// The square of how close to the bell it stays when it meets.
const MEETING: f64 = 16.0;
/// One chance in this many ticks to set off again.
const STROLL: u32 = 120;
/// The blocks to each side, and up and down, of a stroll and of running away.
const AROUND: [i32; 2] = [10, 7];
const AWAY: [i32; 2] = [16, 7];
const TRIES: usize = 10;

/// A mob that lives in a town. Its maker sets what it knows before each tick, and takes what
/// it does to doors after it.
#[derive(Debug)]
pub struct Townsfolk {
    /// The types that it runs from, each with the blocks within which it does.
    dangers: &'static [(&'static str, f64)],
    /// What the hour calls for.
    pub activity: Activity,
    /// Its bed.
    pub bed: Option<Bed>,
    /// Its bell.
    pub bell: Option<BlockPos>,
    /// The ticks that it still hides after a bell rang.
    pub alarm: u32,
    asleep: bool,
    /// Whether clients were last told that it sleeps.
    shown: Option<bool>,
    walker: Walker,
    doors: Doors,
    head: Head,
    random: TickRandom,
}

impl Townsfolk {
    /// The mind of a new mob that runs from `dangers`.
    #[must_use]
    pub fn new(dangers: &'static [(&'static str, f64)], seed: u64) -> Self {
        Self {
            dangers,
            activity: Activity::default(),
            bed: None,
            bell: None,
            alarm: 0,
            asleep: false,
            shown: None,
            walker: Walker::default(),
            doors: Doors::default(),
            head: Head::default(),
            random: TickRandom::new(&[seed]),
        }
    }

    /// Whether it lies in its bed.
    #[must_use]
    pub const fn asleep(&self) -> bool {
        self.asleep
    }

    /// The doors that it opened or closed in its last tick.
    pub fn door_moves(&mut self) -> impl Iterator<Item = DoorMove> {
        self.doors.take()
    }

    /// Where the nearest thing that it is afraid of is.
    fn danger(&self, senses: &MobSenses<'_>) -> Option<Vec3> {
        let feared = senses.near.iter().filter(|mob| {
            self.dangers.iter().any(|&(kind, range)| {
                kind == mob.kind && distance_sq(senses.feet, mob.feet) <= range * range
            })
        });
        let nearest = feared
            .map(|mob| mob.feet)
            .min_by(|a, b| distance_sq(senses.feet, *a).total_cmp(&distance_sq(senses.feet, *b)));
        nearest.or_else(|| senses.threat.filter(|_| senses.hurt))
    }

    fn near(&mut self, at: BlockPos, [side, height]: [i32; 2]) -> BlockPos {
        let BlockPos { x, y, z } = at;
        let mut off = |r: i32| self.random.next_between(-r, r);
        [x + off(side), y + off(height), z + off(side)].into()
    }

    /// Runs to a block farther from `from`.
    fn flee(&mut self, senses: &MobSenses<'_>, world: &mut dyn MobWorld, from: Vec3) {
        if self.walker.running() {
            return;
        }
        let here = block_of(senses.feet);
        let far = |at: BlockPos| {
            let BlockPos { x: a, z: c, .. } = block_of(from);
            i64::from(at.x - a).pow(2) + i64::from(at.z - c).pow(2)
        };
        let mut targets = [here; TRIES];
        for target in &mut targets {
            *target = self.near(here, AWAY);
        }
        let away = targets.into_iter().filter(|&t| far(t) > far(here));
        self.walker.stroll(senses, world, away, RUN);
    }

    /// Goes towards `to`, or about where it stands.
    fn stroll(&mut self, senses: &MobSenses<'_>, world: &mut dyn MobWorld) {
        if self.walker.walking() || self.random.next_below(STROLL) != 0 {
            return;
        }
        let here = block_of(senses.feet);
        let mut targets = [here; TRIES];
        for target in &mut targets {
            *target = self.near(here, AROUND);
        }
        self.walker.stroll(senses, world, targets.into_iter(), WALK);
    }

    /// Sets the way that the hour, a bell or danger asks for.
    fn choose(&mut self, senses: &MobSenses<'_>, world: &mut dyn MobWorld) {
        if let Some(from) = self.danger(senses) {
            self.flee(senses, world, from);
            return;
        }
        let hides = self.alarm > 0;
        let speed = if hides { RUN } else { WALK };
        match (self.bed, self.bell, self.activity) {
            (Some(bed), _, activity) if hides || activity == Activity::Rest => {
                self.walker.follow(senses, world, bed.head, speed);
            }
            (_, Some(bell), Activity::Meet) if !hides => {
                let at = block_centre(bell);
                if distance_sq(senses.feet, at) > MEETING {
                    self.walker.follow(senses, world, bell, speed);
                } else {
                    self.walker.stop();
                }
            }
            _ => self.stroll(senses, world),
        }
    }

    /// Lies down, stays down or gets up.
    fn sleeps(&mut self, senses: &MobSenses<'_>) -> Option<Bed> {
        let tired = self.activity == Activity::Rest
            && self.alarm == 0
            && !senses.hurt
            && self.danger(senses).is_none();
        let bed = self.bed.filter(|bed| tired && bed.free)?;
        let head = block_centre(bed.head);
        let y = f64::from(bed.head.y);
        let off = [head.x - senses.feet.x, head.z - senses.feet.z];
        let beside =
            off[0] * off[0] + off[1] * off[1] <= BEDSIDE && (y - senses.feet.y).abs() < 1.5;
        (self.asleep || beside).then_some(bed)
    }

    /// The looks that change.
    fn looks(&mut self) -> MobLooks {
        if self.shown == Some(self.asleep) {
            return MobLooks::default();
        }
        self.shown = Some(self.asleep);
        let pose = if self.asleep { "sleeping" } else { "standing" };
        MobLooks::default().name("pose", pose)
    }
}

impl MobMind for Townsfolk {
    fn tick(&mut self, senses: MobSenses<'_>, world: &mut dyn MobWorld) -> MobAction {
        self.alarm = self.alarm.saturating_sub(1);
        if let Some(bed) = self.sleeps(&senses) {
            let (at, yaw) = bed.lying();
            let lies_down = !core::mem::replace(&mut self.asleep, true);
            self.walker.stop();
            self.doors.pass(senses.feet, None, world);
            return MobAction {
                teleport: lies_down.then_some(at),
                looks: self.looks(),
                ..MobAction::facing(yaw)
            };
        }
        self.asleep = false;
        self.choose(&senses, world);
        let step = self.walker.step(&senses);
        let walks = step.is_some();
        let (yaw, mut drive) = step.unwrap_or_else(|| (senses.yaw, Drive::default()));
        drive.floats = true;
        drive.jump |= world.water(block_of(senses.feet));
        self.doors.pass(senses.feet, walks.then_some(yaw), world);
        let (yaw, head) = self.head.turn(&senses, None, 0.0, yaw, walks);
        MobAction {
            head,
            drive,
            looks: self.looks(),
            ..MobAction::facing(yaw)
        }
    }
}
