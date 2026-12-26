//! The rules of the distance counters and of the counters of opened blocks, as
//! vanilla's `ServerPlayer` has them. They make no host call.

use orewyn::prelude::Stance;

/// What a block is to the distance counters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Surface {
    /// Water, or a block with water in it.
    Water,
    /// A block of vanilla's `climbable` tag, such as a ladder.
    Climbable,
    /// Anything else.
    #[default]
    Other,
}

/// The blocks of vanilla's `climbable` tag.
const CLIMBABLE: [&str; 9] = [
    "ladder",
    "vine",
    "scaffolding",
    "weeping_vines",
    "weeping_vines_plant",
    "twisting_vines",
    "twisting_vines_plant",
    "cave_vines",
    "cave_vines_plant",
];

/// The blocks that always stand in water.
const WET: [&str; 6] = [
    "water",
    "bubble_column",
    "kelp",
    "kelp_plant",
    "seagrass",
    "tall_seagrass",
];

impl Surface {
    /// The surface of a block state by its name, such as
    /// `minecraft:ladder[facing=north,waterlogged=false]`.
    ///
    /// ```
    /// use fallow_statistics::Surface;
    ///
    /// assert_eq!(Surface::of("minecraft:water[level=0]"), Surface::Water);
    /// assert_eq!(Surface::of("minecraft:ladder[waterlogged=false]"), Surface::Climbable);
    /// assert_eq!(Surface::of("minecraft:stone"), Surface::Other);
    /// ```
    #[must_use]
    pub fn of(state: &str) -> Self {
        let (block, properties) = state.split_once('[').unwrap_or((state, ""));
        let block = block.strip_prefix("minecraft:").unwrap_or(block);
        if WET.contains(&block) || properties.contains("waterlogged=true") {
            Self::Water
        } else if CLIMBABLE.contains(&block) {
            Self::Climbable
        } else {
            Self::Other
        }
    }
}

/// One move of a player's client.
#[derive(Debug, Clone, Copy)]
pub struct Move {
    /// Where the player was, `[x, y, z]`.
    pub from: [f64; 3],
    /// Where it is now.
    pub to: [f64; 3],
    /// Whether it stands on the ground after the move.
    pub on_ground: bool,
    /// What its body does.
    pub stance: Stance,
    /// The block at its eyes, 1.62 above its feet.
    pub eyes: Surface,
    /// The block at its feet.
    pub feet: Surface,
}

/// Centimetres of a squared distance in blocks.
#[expect(clippy::cast_possible_truncation, reason = "a distance; saturates")]
fn centimetres(squared: f64) -> i32 {
    libm::round(libm::sqrt(squared) * 100.0) as i32
}

/// The counter that a move adds to, and by how many centimetres.
///
/// ```
/// use fallow_statistics::{Move, Surface, travel};
///
/// let step = Move {
///     from: [0.0, 64.0, 0.0],
///     to: [3.0, 64.0, 4.0],
///     on_ground: true,
///     stance: Default::default(),
///     eyes: Surface::Other,
///     feet: Surface::Other,
/// };
/// assert_eq!(travel(&step), Some(("minecraft:walk_one_cm", 500)));
/// ```
#[must_use]
pub fn travel(step: &Move) -> Option<(&'static str, i32)> {
    let [dx, dy, dz] = [0, 1, 2].map(|i| step.to[i] - step.from[i]);
    let flat = centimetres(dx * dx + dz * dz);
    let all = centimetres(dx * dx + dy * dy + dz * dz);
    let stance = step.stance;
    let (key, distance) = if stance.swimming {
        ("minecraft:swim_one_cm", all)
    } else if step.eyes == Surface::Water {
        ("minecraft:walk_under_water_one_cm", all)
    } else if step.feet == Surface::Water {
        ("minecraft:walk_on_water_one_cm", flat)
    } else if step.feet == Surface::Climbable {
        #[expect(clippy::cast_possible_truncation, reason = "a distance; saturates")]
        let up = libm::round(dy * 100.0) as i32;
        ("minecraft:climb_one_cm", up)
    } else if step.on_ground {
        (ground(stance), flat)
    } else if stance.gliding {
        ("minecraft:aviate_one_cm", all)
    } else if flat > 25 {
        ("minecraft:fly_one_cm", flat)
    } else {
        return None;
    };
    (distance > 0).then_some((key, distance))
}

/// The counter of a move on the ground.
fn ground(stance: Stance) -> &'static str {
    if stance.sprinting {
        "minecraft:sprint_one_cm"
    } else if stance.sneaking {
        "minecraft:crouch_one_cm"
    } else {
        "minecraft:walk_one_cm"
    }
}

/// The counter of opening the screen of a block, by the block's name.
///
/// ```
/// use fallow_statistics::opened_counter;
///
/// assert_eq!(opened_counter("minecraft:barrel[open=false]"), Some("minecraft:open_barrel"));
/// assert_eq!(opened_counter("minecraft:stone"), None);
/// ```
#[must_use]
pub fn opened_counter(state: &str) -> Option<&'static str> {
    let block = state.split_once('[').map_or(state, |(block, _)| block);
    let block = block.strip_prefix("minecraft:")?;
    if block.ends_with("shulker_box") {
        return Some("minecraft:open_shulker_box");
    }
    Some(match block {
        "chest" => "minecraft:open_chest",
        // Every copper chest, whatever its age and wax.
        b if b.ends_with("copper_chest") => "minecraft:open_chest",
        "trapped_chest" => "minecraft:trigger_trapped_chest",
        "ender_chest" => "minecraft:open_enderchest",
        "barrel" => "minecraft:open_barrel",
        "crafting_table" => "minecraft:interact_with_crafting_table",
        "furnace" => "minecraft:interact_with_furnace",
        "blast_furnace" => "minecraft:interact_with_blast_furnace",
        "smoker" => "minecraft:interact_with_smoker",
        "hopper" => "minecraft:inspect_hopper",
        "dispenser" => "minecraft:inspect_dispenser",
        "dropper" => "minecraft:inspect_dropper",
        "brewing_stand" => "minecraft:interact_with_brewingstand",
        "beacon" => "minecraft:interact_with_beacon",
        "anvil" | "chipped_anvil" | "damaged_anvil" => "minecraft:interact_with_anvil",
        "grindstone" => "minecraft:interact_with_grindstone",
        "smithing_table" => "minecraft:interact_with_smithing_table",
        "loom" => "minecraft:interact_with_loom",
        "cartography_table" => "minecraft:interact_with_cartography_table",
        "stonecutter" => "minecraft:interact_with_stonecutter",
        "lectern" => "minecraft:interact_with_lectern",
        _ => return None,
    })
}
