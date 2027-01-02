//! Every attribute of vanilla, with what `/attribute` needs of it.

/// One attribute, with the values of vanilla.
pub(super) struct Kind {
    /// Its name, without `minecraft:`.
    pub(super) name: &'static str,
    /// What the client calls it.
    pub(super) called: &'static str,
    /// The base value of a player.
    pub(super) base: f64,
    range: (f64, f64),
}

/// The name, what the client calls it, the base value of a player and the range.
type Row = (&'static str, &'static str, f64, (f64, f64));

const KINDS: [Row; 40] = [
    ("air_drag_modifier", "Air Drag Modifier", 1.0, (0.0, 2048.0)),
    ("armor", "Armor", 0.0, (0.0, 30.0)),
    ("armor_toughness", "Armor Toughness", 0.0, (0.0, 20.0)),
    ("attack_damage", "Attack Damage", 1.0, (0.0, 2048.0)),
    ("attack_knockback", "Attack Knockback", 0.0, (0.0, 5.0)),
    ("attack_speed", "Attack Speed", 4.0, (0.0, 1024.0)),
    (
        "below_name_distance",
        "Name Tag Score Distance",
        10.0,
        (0.0, 512.0),
    ),
    ("block_break_speed", "Block Break Speed", 1.0, (0.0, 1024.0)),
    (
        "block_interaction_range",
        "Block Interaction Range",
        4.5,
        (0.0, 64.0),
    ),
    ("bounciness", "Bounciness", 0.0, (0.0, 1.0)),
    ("burning_time", "Burning Time", 1.0, (0.0, 1024.0)),
    ("camera_distance", "Camera Distance", 4.0, (0.0, 32.0)),
    (
        "explosion_knockback_resistance",
        "Explosion Knockback Resistance",
        0.0,
        (0.0, 1.0),
    ),
    (
        "entity_interaction_range",
        "Entity Interaction Range",
        3.0,
        (0.0, 64.0),
    ),
    (
        "fall_damage_multiplier",
        "Fall Damage Multiplier",
        1.0,
        (0.0, 100.0),
    ),
    ("flying_speed", "Flying Speed", 0.4, (0.0, 1024.0)),
    ("follow_range", "Mob Follow Range", 32.0, (0.0, 2048.0)),
    ("friction_modifier", "Friction Modifier", 1.0, (0.0, 2048.0)),
    ("gravity", "Gravity", 0.08, (-1.0, 1.0)),
    (
        "jump_strength",
        "Jump Strength",
        0.42_f32 as f64,
        (0.0, 32.0),
    ),
    (
        "knockback_resistance",
        "Knockback Resistance",
        0.0,
        (-2.0, 1.0),
    ),
    ("luck", "Luck", 0.0, (-1024.0, 1024.0)),
    ("max_absorption", "Max Absorption", 0.0, (0.0, 2048.0)),
    ("max_health", "Max Health", 20.0, (1.0, 1024.0)),
    ("mining_efficiency", "Mining Efficiency", 0.0, (0.0, 1024.0)),
    (
        "movement_efficiency",
        "Movement Efficiency",
        0.0,
        (0.0, 1.0),
    ),
    ("movement_speed", "Speed", 0.1_f32 as f64, (0.0, 1024.0)),
    ("name_tag_distance", "Name Tag Distance", 64.0, (0.0, 512.0)),
    ("oxygen_bonus", "Oxygen Bonus", 0.0, (0.0, 1024.0)),
    (
        "safe_fall_distance",
        "Safe Fall Distance",
        3.0,
        (-1024.0, 1024.0),
    ),
    ("scale", "Scale", 1.0, (0.0625, 16.0)),
    ("sneaking_speed", "Sneaking Speed", 0.3, (0.0, 1.0)),
    (
        "spawn_reinforcements",
        "Zombie Reinforcements",
        0.0,
        (0.0, 1.0),
    ),
    ("step_height", "Step Height", 0.6, (0.0, 10.0)),
    (
        "submerged_mining_speed",
        "Submerged Mining Speed",
        0.2,
        (0.0, 20.0),
    ),
    (
        "sweeping_damage_ratio",
        "Sweeping Damage Ratio",
        0.0,
        (0.0, 1.0),
    ),
    ("tempt_range", "Mob Tempt Range", 10.0, (0.0, 2048.0)),
    (
        "water_movement_efficiency",
        "Water Movement Efficiency",
        0.0,
        (0.0, 1.0),
    ),
    (
        "waypoint_receive_range",
        "Waypoint Receive Range",
        60_000_000.0,
        (0.0, 60_000_000.0),
    ),
    (
        "waypoint_transmit_range",
        "Waypoint Transmit Range",
        60_000_000.0,
        (0.0, 60_000_000.0),
    ),
];

impl Kind {
    /// The attribute with this name, with or without `minecraft:`.
    pub(super) fn named(name: &str) -> Option<Self> {
        let name = name.strip_prefix("minecraft:").unwrap_or(name);
        let row = KINDS.iter().find(|row| row.0 == name);
        row.map(|&(name, called, base, range)| Self {
            name,
            called,
            base,
            range,
        })
    }

    /// `value` held within the range.
    pub(super) fn clamp(&self, value: f64) -> f64 {
        value.clamp(self.range.0, self.range.1)
    }
}
