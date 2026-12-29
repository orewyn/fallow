//! Which entity types are not alive, so they wear, hold and swing nothing.

/// The entity types of vanilla that are not alive, apart from the families of [`bare`].
const BARE: [&str; 39] = [
    "area_effect_cloud",
    "arrow",
    "block_display",
    "breeze_wind_charge",
    "cushion",
    "dragon_fireball",
    "egg",
    "end_crystal",
    "ender_pearl",
    "evoker_fangs",
    "experience_bottle",
    "experience_orb",
    "eye_of_ender",
    "falling_block",
    "fireball",
    "firework_rocket",
    "fishing_bobber",
    "glow_item_frame",
    "ice_ball",
    "interaction",
    "item",
    "item_display",
    "item_frame",
    "leash_knot",
    "lightning_bolt",
    "lingering_potion",
    "llama_spit",
    "marker",
    "ominous_item_spawner",
    "painting",
    "shulker_bullet",
    "small_fireball",
    "snowball",
    "spectral_arrow",
    "splash_potion",
    "text_display",
    "tnt",
    "trident",
    "wind_charge",
];

/// Whether an entity of this type is not alive: the types of the list above, and every boat
/// and minecart, and the skull of a wither.
pub(crate) fn bare(kind: &str) -> bool {
    let kind = kind.strip_prefix("minecraft:").unwrap_or(kind);
    BARE.contains(&kind)
        || kind == "wither_skull"
        || ["boat", "raft", "minecart"]
            .iter()
            .any(|end| kind.ends_with(end))
}
