//! What an objective counts.

use alloc::format;

use orewyn::prelude::*;

/// A criterion of vanilla that this plugin knows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Criterion {
    Dummy,
    Trigger,
    Deaths,
    Health,
    Statistic(StatKind, String),
}

const KINDS: [StatKind; 9] = [
    StatKind::Mined,
    StatKind::Crafted,
    StatKind::Used,
    StatKind::Broken,
    StatKind::PickedUp,
    StatKind::Dropped,
    StatKind::Killed,
    StatKind::KilledBy,
    StatKind::Custom,
];

/// A statistic such as `minecraft.mined:minecraft.stone`.
fn statistic(name: &str) -> Option<Criterion> {
    let (kind, key) = name.strip_prefix("minecraft.")?.split_once(':')?;
    let kind = KINDS.into_iter().find(|k| k.name() == kind)?;
    let (namespace, path) = key.split_once('.')?;
    Some(Criterion::Statistic(kind, format!("{namespace}:{path}")))
}

impl Criterion {
    pub(super) fn parse(name: &str) -> Result<Self, Error> {
        let found = match name {
            "dummy" => Some(Self::Dummy),
            "trigger" => Some(Self::Trigger),
            "deathCount" => Some(Self::Deaths),
            "health" => Some(Self::Health),
            _ => statistic(name),
        };
        found.ok_or_else(|| Error::from(format!("Unknown criterion '{name}'")))
    }

    /// Whether vanilla refuses a command that writes such a score.
    pub(super) fn read_only(&self) -> bool {
        *self == Self::Health
    }

    /// Whether the instance raises no event when this statistic changes, so a tick has to
    /// read it.
    pub(super) fn polled(&self) -> bool {
        let Self::Statistic(StatKind::Custom, key) = self else {
            return false;
        };
        key.ends_with("_one_cm")
            || matches!(
                key.as_str(),
                "minecraft:play_time"
                    | "minecraft:total_world_time"
                    | "minecraft:time_since_death"
                    | "minecraft:time_since_rest"
                    | "minecraft:sneak_time"
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_statistic_is_named_as_in_vanilla() {
        let mined = Criterion::parse("minecraft.mined:minecraft.stone");
        let stone = String::from("minecraft:stone");
        assert_eq!(
            mined.ok(),
            Some(Criterion::Statistic(StatKind::Mined, stone))
        );
        assert!(Criterion::parse("minecraft.eaten:minecraft.stone").is_err());
        assert!(Criterion::parse("food").is_err());
        let walked = Criterion::parse("minecraft.custom:minecraft.walk_one_cm");
        assert!(walked.is_ok_and(|w| w.polled()));
    }
}
