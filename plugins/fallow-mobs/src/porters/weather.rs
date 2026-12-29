//! How a copper golem weathers, and what honeycomb and an axe do to it. The rules are those of
//! vanilla 26.4.1.

/// The ticks of one stage, at least and at most.
const STAGE: [u64; 2] = [504_000, 552_000];
/// No time is set yet, as vanilla saves it.
const UNSET: i64 = -1;
/// Waxed, as vanilla saves it.
const WAXED: i64 = -2;
/// The names of the stages, as vanilla saves them.
pub(super) const STAGES: [&str; 4] = ["unaffected", "exposed", "weathered", "oxidized"];

/// What a click did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Clicked {
    /// Honeycomb, which is used up.
    Waxed,
    /// An axe took the wax off.
    Unwaxed,
    /// An axe took a stage off.
    Scraped,
}

/// The age of one golem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Weather {
    /// 0, unaffected, to 3, oxidized.
    pub(super) stage: u8,
    /// The game time of the next stage, [`UNSET`] or [`WAXED`].
    pub(super) next: i64,
}

impl Weather {
    pub(super) const NEW: Self = Self {
        stage: 0,
        next: UNSET,
    };

    pub(super) const fn waxed(self) -> bool {
        self.next == WAXED
    }

    /// Whether it may turn to a statue.
    pub(super) const fn done(self) -> bool {
        self.stage == 3 && !self.waxed()
    }

    /// One tick at game time `now`; `draw` gives a number below its argument. Says whether
    /// the stage or the time changed.
    pub(super) fn tick(&mut self, now: u64, draw: impl FnOnce(u64) -> u64) -> bool {
        if self.waxed() || (self.next != UNSET && (self.stage >= 3 || now < self.time())) {
            return false;
        }
        let wait = STAGE[0] + draw(STAGE[1] - STAGE[0] + 1);
        if self.next == UNSET {
            self.next = signed(now + wait);
        } else {
            self.stage += 1;
            self.next = if self.stage == 3 {
                0
            } else {
                signed(self.time() + wait)
            };
        }
        true
    }

    fn time(self) -> u64 {
        u64::try_from(self.next).unwrap_or(0)
    }

    /// What a click with `item` does; `None` leaves the golem as it is.
    pub(super) fn click(&mut self, item: &str) -> Option<Clicked> {
        let item = item.strip_prefix("minecraft:").unwrap_or(item);
        let axe = item.ends_with("_axe");
        if item == "honeycomb" && !self.waxed() {
            self.next = WAXED;
            Some(Clicked::Waxed)
        } else if axe && self.waxed() {
            self.next = UNSET;
            Some(Clicked::Unwaxed)
        } else if axe && self.stage > 0 {
            (self.stage, self.next) = (self.stage - 1, UNSET);
            Some(Clicked::Scraped)
        } else {
            None
        }
    }
}

fn signed(time: u64) -> i64 {
    i64::try_from(time).unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_golem_weathers_in_three_stages_and_then_stops() {
        let mut golem = Weather::NEW;
        assert!(golem.tick(100, |_| 0));
        assert_eq!((golem.stage, golem.next), (0, 504_100));
        assert!(!golem.tick(504_099, |_| 0));
        for (now, stage) in [(504_100, 1), (1_008_100, 2), (1_512_100, 3)] {
            assert!(golem.tick(now, |_| 0));
            assert_eq!(golem.stage, stage);
        }
        assert!(golem.done() && !golem.tick(u64::MAX, |_| 0));
    }

    #[test]
    fn honeycomb_waxes_and_an_axe_takes_the_wax_off_and_then_a_stage() {
        let mut golem = Weather { stage: 2, next: 7 };
        assert_eq!(golem.click("minecraft:honeycomb"), Some(Clicked::Waxed));
        assert_eq!(golem.click("minecraft:honeycomb"), None);
        assert!(!golem.tick(1_000_000, |_| 0));
        assert_eq!(golem.click("minecraft:iron_axe"), Some(Clicked::Unwaxed));
        assert_eq!(golem.click("minecraft:iron_axe"), Some(Clicked::Scraped));
        assert_eq!(golem.stage, 1);
        assert_eq!(Weather::NEW.clone().click("minecraft:iron_axe"), None);
    }
}
