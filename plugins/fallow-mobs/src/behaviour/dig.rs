//! Digging up what lies buried, as a sniffer does: it sniffs, walks to a block that it can dig
//! in, digs and drops what its laying rule says. It does not dig at a place that it remembers.
//!
//! `ponytail:` the client shows no sniffing or digging pose, and the places are in the mind,
//! so a restart forgets them and the wait. Upgrade path: a `state` look
//! ([orewyn#2596](https://github.com/orewyn/orewyn/issues/2596)) and values of the mob that
//! are saved with it.

use alloc::collections::VecDeque;
use orewyn::chunks::{BlockPos, Vec3};

use orewyn::mobs::goals::{Flag, Flags, Goal, reduced_tick_delay};

use super::{Body, Wanted};

/// The ticks that it stands and sniffs, and that it walks before it gives a place up.
const SNIFFS: u32 = 40;
const WALKS: u32 = 600;
/// The ticks of digging, and the one at which it drops what it found.
const DIGS: u32 = 160;
const FINDS: u32 = 120;
/// The ticks before it digs again, and before it looks for another place after giving one up.
const REST: u32 = 9_600;
const RETRY: u32 = 200;
/// How near the middle of the place it must be, to the sides and up or down.
const NEAR: f64 = 1.5;
/// The places that it remembers.
const REMEMBERED: usize = 20;

#[derive(Clone, Copy, Default)]
enum Step {
    #[default]
    Sniffs,
    Walks,
    Digs,
    Done,
}

#[derive(Default)]
pub(super) struct Dig {
    step: Step,
    ticks: u32,
    rest: u32,
    /// The place that it goes for, and whether it dug there.
    place: BlockPos,
    dug: bool,
    explored: VecDeque<BlockPos>,
}

fn able(body: &Body) -> bool {
    !body.baby && !body.in_love && !body.hurt
}

/// The feet of a mob that stands on the block `[x, y, z]`.
fn on_top(BlockPos { x, y, z }: BlockPos) -> Vec3 {
    [f64::from(x) + 0.5, f64::from(y) + 1.0, f64::from(z) + 0.5].into()
}

impl Dig {
    fn there(&self, body: &Body) -> bool {
        let at = on_top(self.place);
        let off = body.feet - at;
        off.x.abs() <= NEAR && off.y.abs() <= 1.0 && off.z.abs() <= NEAR
    }

    fn next(&mut self, step: Step) {
        (self.step, self.ticks) = (step, 0);
    }
}

impl Goal<Body> for Dig {
    fn flags(&self) -> Flags {
        Flags::of(&[Flag::Move, Flag::Look, Flag::Jump])
    }

    fn can_use(&mut self, body: &mut Body) -> bool {
        if self.rest > 0 {
            self.rest -= 1;
            return false;
        }
        let new = body.hive.flower.filter(|at| !self.explored.contains(at));
        let Some(place) = new.filter(|_| able(body)) else {
            return false;
        };
        self.place = place;
        true
    }

    fn can_continue(&mut self, body: &mut Body) -> bool {
        let done = matches!(self.step, Step::Done);
        !done && able(body) && self.ticks < reduced_tick_delay(WALKS)
    }

    fn start(&mut self, body: &mut Body) {
        self.next(Step::Sniffs);
        self.dug = false;
        body.wanted = Some(Wanted::Stay);
        body.look = None;
    }

    fn stop(&mut self, body: &mut Body) {
        self.rest = reduced_tick_delay(if self.dug { REST } else { RETRY });
        // A place that it dug at, or could not get to.
        if self.dug || self.ticks >= reduced_tick_delay(WALKS) {
            self.explored.push_back(self.place);
            if self.explored.len() > REMEMBERED {
                self.explored.pop_front();
            }
        }
        body.wanted = Some(Wanted::Stay);
    }

    fn tick(&mut self, body: &mut Body) {
        self.ticks += 1;
        match self.step {
            Step::Sniffs if self.ticks >= reduced_tick_delay(SNIFFS) => self.next(Step::Walks),
            Step::Walks if self.there(body) => {
                body.wanted = Some(Wanted::Stay);
                self.next(Step::Digs);
            }
            Step::Walks => body.wanted = Some(Wanted::Follow(on_top(self.place), 1.25)),
            Step::Digs if self.ticks == reduced_tick_delay(FINDS) => {
                (body.found, self.dug) = (true, true);
            }
            Step::Digs if self.ticks >= reduced_tick_delay(DIGS) => self.next(Step::Done),
            _ => {}
        }
    }
}
