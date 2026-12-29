//! What a mob that lives by the time of day does at each hour, as vanilla's villagers'
//! schedules say.
//!
//! `ponytail:` the hours of vanilla's data, not those of a data pack. Upgrade path: read the
//! timeline of the schedule through `vanilla_data`.

/// The ticks of one day.
const DAY: u64 = 24_000;

/// What the hour calls for.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Activity {
    /// Walking about: idle, work and play.
    #[default]
    Roam,
    /// Meeting at the bell.
    Meet,
    /// Sleeping in its bed.
    Rest,
}

impl Activity {
    /// The activity at `time`, the ticks since the first sunrise. A baby does not meet: it
    /// plays.
    #[must_use]
    pub fn at(time: u64, baby: bool) -> Self {
        match time % DAY {
            9_000..11_000 if !baby => Self::Meet,
            10..12_000 => Self::Roam,
            _ => Self::Rest,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_goes_from_roaming_to_the_bell_and_to_bed() {
        let day = |baby| [0, 10, 9_000, 11_000, 12_000, 24_010].map(|t| Activity::at(t, baby));
        let [night, morning, noon, evening, dusk, next] = day(false);
        assert_eq!(
            (night, morning, noon),
            (Activity::Rest, Activity::Roam, Activity::Meet)
        );
        assert_eq!(
            (evening, dusk, next),
            (Activity::Roam, Activity::Rest, Activity::Roam)
        );
        assert_eq!(day(true)[2], Activity::Roam);
    }
}
