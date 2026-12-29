//! The attributes that the instance can change.

use orewyn::players::{AttributeModifier, ModifierOperation};

/// One attribute, with the values of vanilla.
pub(super) struct Kind {
    /// Its name, without `minecraft:`.
    pub(super) name: &'static str,
    /// What the client calls it.
    pub(super) called: &'static str,
    /// The base value of a player.
    pub(super) base: f64,
    range: (f64, f64),
    /// Whether a mob heeds a change of it.
    pub(super) mobs: bool,
}

const fn kind(
    name: &'static str,
    called: &'static str,
    base: f64,
    range: (f64, f64),
    mobs: bool,
) -> Kind {
    Kind {
        name,
        called,
        base,
        range,
        mobs,
    }
}

const KINDS: [Kind; 8] = [
    kind("max_health", "Max Health", 20.0, (1.0, 1024.0), true),
    kind(
        "movement_speed",
        "Speed",
        0.1_f32 as f64,
        (0.0, 1024.0),
        false,
    ),
    kind("sneaking_speed", "Sneaking Speed", 0.3, (0.0, 1.0), false),
    kind(
        "movement_efficiency",
        "Movement Efficiency",
        0.0,
        (0.0, 1.0),
        false,
    ),
    kind(
        "water_movement_efficiency",
        "Water Movement Efficiency",
        0.0,
        (0.0, 1.0),
        false,
    ),
    kind(
        "jump_strength",
        "Jump Strength",
        0.42_f32 as f64,
        (0.0, 32.0),
        true,
    ),
    kind("gravity", "Gravity", 0.08, (-1.0, 1.0), false),
    kind("step_height", "Step Height", 0.6, (0.0, 10.0), true),
];

impl Kind {
    /// The attribute with this name, with or without `minecraft:`.
    pub(super) fn named(name: &str) -> Option<&'static Self> {
        let name = name.strip_prefix("minecraft:").unwrap_or(name);
        KINDS.iter().find(|k| k.name == name)
    }

    /// `value` held within the range.
    pub(super) fn clamp(&self, value: f64) -> f64 {
        value.clamp(self.range.0, self.range.1)
    }

    /// `base` with `modifiers`, in the order of vanilla.
    pub(super) fn total(&self, base: f64, modifiers: &[AttributeModifier]) -> f64 {
        let amounts = |operation| {
            modifiers
                .iter()
                .filter(move |m| m.operation == operation)
                .map(|m| m.amount)
        };
        let added = base + amounts(ModifierOperation::AddValue).sum::<f64>();
        let grown: f64 = added + added * amounts(ModifierOperation::AddMultipliedBase).sum::<f64>();
        let total = amounts(ModifierOperation::AddMultipliedTotal)
            .fold(grown, |total, amount| total * (1.0 + amount));
        self.clamp(total)
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::String;

    use super::*;

    fn modifier(amount: f64, operation: ModifierOperation) -> AttributeModifier {
        AttributeModifier {
            id: String::from("acme:a"),
            amount,
            operation,
        }
    }

    #[test]
    fn a_total_adds_then_grows_then_multiplies_within_the_range() {
        let health = Kind::named("minecraft:max_health").expect("an attribute");
        let all = [
            modifier(0.5, ModifierOperation::AddMultipliedTotal),
            modifier(0.5, ModifierOperation::AddMultipliedBase),
            modifier(10.0, ModifierOperation::AddValue),
        ];
        assert!((health.total(20.0, &all) - 67.5).abs() < 1e-9);
        assert!((health.total(2000.0, &[]) - 1024.0).abs() < 1e-9);
    }
}
