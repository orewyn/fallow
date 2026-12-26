//! The wait for a fish and its bite: `FishingHook.catchingFish`.

use orewyn::random::Random;

/// Ticks of waiting that a level of Lure takes off.
const LURE: i32 = 100;
/// Ticks out of water after which there is no open water to lose.
const MOST_OUT: u32 = 10;

/// What surrounds a line in one tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Surroundings {
    /// The bobber is in water. Out of water no fish comes.
    pub in_water: bool,
    /// Rain falls on the block above the bobber, which can shorten the wait.
    pub rain: bool,
    /// The block above the bobber sees the sky: without it the wait can be longer.
    pub sky: bool,
}

/// What a tick shows of the fish. An angle is in degrees around the bobber and a
/// distance in blocks: the fish is at `[sin(angle), cos(angle)]` times the
/// distance in x and z.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sign {
    /// Nothing to show.
    Nothing,
    /// A splash of a fish that is not coming yet.
    Splash {
        /// Where, in degrees.
        angle: f32,
        /// How far.
        distance: f64,
    },
    /// The wake of a fish that swims up to the bobber.
    Wake {
        /// Where it comes from, in degrees.
        angle: f32,
        /// How far it still is.
        distance: f64,
    },
    /// The fish bites: reeling in now catches it.
    Bite,
    /// The bite is over and the fish is gone.
    GotAway,
}

/// The line of one bobber: what waits, bites and gets away.
#[derive(Debug, Clone)]
pub struct Line {
    /// Ticks that Lure takes off the wait.
    lure: i32,
    /// Ticks left of a bite.
    nibble: i32,
    /// Ticks until a fish appears.
    until_lured: i32,
    /// Ticks until that fish bites.
    until_hooked: i32,
    /// Degrees from which it comes.
    angle: f32,
    /// Ticks that the bobber has been out of the water.
    out_of_water: u32,
    open_water: bool,
}

/// A number from `min` to `max`.
fn between(random: &mut Random, min: f32, max: f32) -> f32 {
    #[expect(clippy::cast_possible_truncation, reason = "a number below 1")]
    let unit = random.unit() as f32;
    min + unit * (max - min)
}

/// A whole number from `min` to `max`, both included.
fn whole(random: &mut Random, min: i32, max: i32) -> i32 {
    let span = u64::from(max.abs_diff(min)) + 1;
    min.saturating_add(i32::try_from(random.below(span)).unwrap_or(0))
}

impl Line {
    /// The line of a rod with `lure` levels of Lure.
    #[must_use]
    pub const fn new(lure: i32) -> Self {
        Self {
            lure: lure.saturating_mul(LURE),
            nibble: 0,
            until_lured: 0,
            until_hooked: 0,
            angle: 0.0,
            out_of_water: 0,
            open_water: true,
        }
    }

    /// Whether a fish has bitten and not yet got away.
    #[must_use]
    pub const fn is_biting(&self) -> bool {
        self.nibble > 0
    }

    /// Whether the water stayed open since the fish came: treasure needs it.
    #[must_use]
    pub const fn is_open_water(&self) -> bool {
        self.open_water
    }

    /// Moves the line on by one tick. `open` says whether the water around the
    /// bobber is open now ([`is_open_water`](crate::is_open_water)); it is asked
    /// only while a fish comes or bites.
    pub fn tick(
        &mut self,
        around: Surroundings,
        open: impl FnOnce() -> bool,
        random: &mut Random,
    ) -> Sign {
        self.open_water = if self.nibble > 0 || self.until_hooked > 0 {
            self.open_water && self.out_of_water < MOST_OUT && open()
        } else {
            true
        };
        if !around.in_water {
            self.out_of_water = MOST_OUT.min(self.out_of_water + 1);
            return Sign::Nothing;
        }
        self.out_of_water = self.out_of_water.saturating_sub(1);
        let mut step = 1;
        if random.unit() < 0.25 && around.rain {
            step += 1;
        }
        if random.unit() < 0.5 && !around.sky {
            step -= 1;
        }
        if self.nibble > 0 {
            self.nibbling()
        } else if self.until_hooked > 0 {
            self.approach(step, random)
        } else if self.until_lured > 0 {
            self.lure(step, random)
        } else {
            self.until_lured = whole(random, 100, 600).saturating_sub(self.lure);
            Sign::Nothing
        }
    }

    fn nibbling(&mut self) -> Sign {
        self.nibble -= 1;
        if self.nibble > 0 {
            return Sign::Nothing;
        }
        self.until_lured = 0;
        self.until_hooked = 0;
        Sign::GotAway
    }

    fn approach(&mut self, step: i32, random: &mut Random) -> Sign {
        self.until_hooked -= step;
        if self.until_hooked <= 0 {
            self.nibble = whole(random, 20, 40);
            return Sign::Bite;
        }
        #[expect(clippy::cast_possible_truncation, reason = "an angle in degrees")]
        let turn = (9.188 * (random.unit() - random.unit())) as f32;
        self.angle += turn;
        Sign::Wake {
            angle: self.angle,
            distance: f64::from(self.until_hooked) * 0.1,
        }
    }

    fn lure(&mut self, step: i32, random: &mut Random) -> Sign {
        self.until_lured -= step;
        let left = self.until_lured;
        let chance = 0.15
            + match left {
                ..20 => f64::from(20 - left) * 0.05,
                20..40 => f64::from(40 - left) * 0.02,
                40..60 => f64::from(60 - left) * 0.01,
                _ => 0.0,
            };
        let splash = random.unit() < chance;
        let sign = if splash {
            Sign::Splash {
                angle: between(random, 0.0, 360.0),
                distance: f64::from(between(random, 25.0, 60.0)) * 0.1,
            }
        } else {
            Sign::Nothing
        };
        if self.until_lured <= 0 {
            self.angle = between(random, 0.0, 360.0);
            self.until_hooked = whole(random, 20, 80);
        }
        sign
    }
}
