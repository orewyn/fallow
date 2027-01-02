//! The temper of one that attacks only who provokes it: a look at its eyes or a hit. It keeps
//! the anger for 20 to 39 seconds, as vanilla's `NeutralMob`, and teleports away from a close
//! look and towards one far off.

use orewyn::chunks::ticks::TickRandom;

/// The shortest and the longest anger, in ticks: 20 and 39 seconds.
const LASTS: [i32; 2] = [400, 780];
/// The ticks between a look and the attack.
const STARE_WAIT: u32 = 5;
/// Nearer than this a look makes it teleport away, and farther than the second it teleports
/// closer.
const CLOSE: f64 = 4.0;
const FAR: f64 = 16.0;
/// The ticks it stays far from its target before it teleports closer.
const PATIENCE: u32 = 30;

/// Someone that it might go for, in this tick.
#[derive(Debug, Clone, Copy)]
pub struct Provoker {
    /// Their UUID.
    pub id: u128,
    /// How far off they are, in blocks.
    pub distance: f64,
    /// They look at its eyes.
    pub stares: bool,
}

/// What it wants to do in this tick besides walking and biting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    /// Nothing.
    Stay,
    /// Teleport somewhere random.
    Flee,
    /// Teleport towards its target.
    Close,
}

/// What one tick of its temper says.
#[derive(Debug, Clone, Copy)]
pub struct Mood {
    /// Whom it goes for.
    pub target: Option<u128>,
    /// It stands still: its target, within 16 blocks, looks at it.
    pub frozen: bool,
    /// It was looked at just now, for the first time.
    pub screams: bool,
    /// Where it teleports.
    pub moves: Move,
}

/// Whom one mob is angry at, and for how long.
#[derive(Debug, Default)]
pub struct Temper {
    at: Option<(u128, u32)>,
    staring: Option<(u128, u32)>,
    hit_by: Option<u128>,
    far: u32,
}

impl Temper {
    /// Calms it down.
    pub fn calm(&mut self) {
        (self.at, self.staring, self.far) = (None, None, 0);
    }

    fn anger(&mut self, id: u128, random: &mut TickRandom) {
        let [least, most] = LASTS;
        self.at = Some((id, random.next_between(least, most).unsigned_abs()));
    }

    /// One tick. `near` are those that it may go for, and `hit_by` who hurt it lately.
    pub fn tick(
        &mut self,
        near: &[Provoker],
        hit_by: Option<u128>,
        random: &mut TickRandom,
    ) -> Mood {
        let known = |id| near.iter().find(|p| p.id == id);
        if hit_by != self.hit_by
            && let Some(by) = hit_by.filter(|&by| known(by).is_some())
        {
            self.anger(by, random);
        }
        self.hit_by = hit_by;
        let mut screams = false;
        if self.at.is_none() {
            screams = self.watch(near);
            if let Some((id, 0)) = self.staring {
                self.anger(id, random);
                self.staring = None;
            }
        }
        self.at = self
            .at
            .filter(|&(id, left)| left > 0 && known(id).is_some())
            .map(|(id, left)| (id, left - 1));
        let target = self.at.map(|(id, _)| id);
        let prey = target.and_then(known);
        let stared = prey.is_some_and(|p| p.stares);
        let close = prey.is_some_and(|p| p.distance < CLOSE);
        let far = prey.is_some_and(|p| p.distance > FAR);
        self.far = if far && !stared { self.far + 1 } else { 0 };
        let moves = if stared && close {
            Move::Flee
        } else if self.far >= PATIENCE {
            self.far = 0;
            Move::Close
        } else {
            Move::Stay
        };
        let frozen = prey.is_some_and(|p| p.stares && p.distance <= FAR);
        Mood {
            target,
            frozen,
            screams,
            moves,
        }
    }

    /// Takes note of the nearest who stares. Whether it is a new look.
    fn watch(&mut self, near: &[Provoker]) -> bool {
        let stares = near.iter().filter(|p| p.stares);
        let nearest = stares.min_by(|a, b| a.distance.total_cmp(&b.distance));
        let before = self.staring;
        self.staring = nearest.map(|p| match before {
            Some((id, wait)) if id == p.id => (id, wait.saturating_sub(1)),
            _ => (p.id, STARE_WAIT),
        });
        before.is_none() && self.staring.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(temper: &mut Temper, near: Provoker, ticks: u32) -> Mood {
        let mut random = TickRandom::new(&[2]);
        let mut mood = temper.tick(&[near], None, &mut random);
        for _ in 1..ticks {
            mood = temper.tick(&[near], None, &mut random);
        }
        mood
    }

    fn at(distance: f64, stares: bool) -> Provoker {
        Provoker {
            id: 1,
            distance,
            stares,
        }
    }

    #[test]
    fn a_look_angers_it_after_a_moment_and_it_stands_while_looked_at() {
        let mut temper = Temper::default();
        assert_eq!(run(&mut temper, at(8.0, true), 2).target, None);
        let mood = run(&mut temper, at(8.0, true), 10);
        assert_eq!(mood.target, Some(1));
        assert!(mood.frozen);
        assert!(!run(&mut temper, at(8.0, false), 1).frozen);
        assert_eq!(run(&mut temper, at(2.0, true), 1).moves, Move::Flee);
    }

    #[test]
    fn a_hit_angers_it_and_the_anger_ends() {
        let mut temper = Temper::default();
        let mut random = TickRandom::new(&[3]);
        let near = [at(30.0, false)];
        assert_eq!(temper.tick(&near, Some(1), &mut random).target, Some(1));
        let mut closes = 0;
        for _ in 0..800 {
            let mood = temper.tick(&near, Some(1), &mut random);
            closes += u32::from(mood.moves == Move::Close);
        }
        assert!(closes > 5, "{closes}");
        assert_eq!(temper.tick(&near, Some(1), &mut random).target, None);
    }
}
