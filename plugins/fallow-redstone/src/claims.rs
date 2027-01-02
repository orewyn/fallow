//! The blocks that `orewyn.toml` claims. The engine is told of no other block, so what the core
//! rules (pistons, hoppers) never runs twice.

/// Whether the plugin claims the block `name`.
pub(crate) fn claimed(name: &str) -> bool {
    let Some(n) = name.strip_prefix("minecraft:") else {
        return false;
    };
    let exact = matches!(
        n,
        "redstone_wire"
            | "redstone_torch"
            | "redstone_wall_torch"
            | "repeater"
            | "comparator"
            | "lever"
            | "observer"
            | "redstone_lamp"
            | "rail"
            | "powered_rail"
            | "activator_rail"
            | "note_block"
            | "bell"
            | "tnt"
            | "tripwire"
            | "tripwire_hook"
            | "target"
            | "daylight_detector"
            | "lectern"
            | "big_dripleaf"
            | "redstone_ore"
            | "deepslate_redstone_ore"
    );
    let ends = [
        "_button",
        "_pressure_plate",
        "_door",
        "_trapdoor",
        "_fence_gate",
        "copper_bulb",
        "lightning_rod",
        "_shelf",
    ];
    exact || ends.iter().any(|end| n.ends_with(end))
}
