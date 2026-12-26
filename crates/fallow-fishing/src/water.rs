//! Vanilla's open water, which treasure needs.

/// What a block is to open water.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    /// Air or a lily pad.
    Air,
    /// A water source without a collision box.
    Water,
    /// Everything else.
    Other,
}

impl Spot {
    /// The spot of a block state by its name, such as
    /// `minecraft:water[level=0]`. `None` for a waterlogged block: it is
    /// [`Spot::Water`] when it has no collision box, which its name does not say.
    #[must_use]
    pub fn of(state: &str) -> Option<Self> {
        let (block, properties) = state.split_once('[').unwrap_or((state, ""));
        match block {
            "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
            | "minecraft:lily_pad" => Some(Self::Air),
            "minecraft:water" if matches!(properties, "" | "level=0]") => Some(Self::Water),
            "minecraft:kelp"
            | "minecraft:kelp_plant"
            | "minecraft:seagrass"
            | "minecraft:tall_seagrass"
            | "minecraft:bubble_column" => Some(Self::Water),
            _ if properties.contains("waterlogged=true") => None,
            _ => Some(Self::Other),
        }
    }
}

/// The blocks of one layer, when they are all alike; else [`Spot::Other`].
fn layer([x, y, z]: [i32; 3], spot: &mut impl FnMut([i32; 3]) -> Spot) -> Spot {
    let first = spot([x - 2, y, z - 2]);
    let alike = (-2..=2)
        .flat_map(|dx| (-2..=2).map(move |dz| [x + dx, y, z + dz]))
        .all(|at| spot(at) == first);
    if alike { first } else { Spot::Other }
}

/// Whether the bobber in the block `at` floats in open water: four flat 5 by 5
/// layers from the one below it, each all water or all air, with no water above
/// air. `spot` says what a block is.
pub fn is_open_water([x, y, z]: [i32; 3], mut spot: impl FnMut([i32; 3]) -> Spot) -> bool {
    let mut below = Spot::Other;
    for dy in -1..=2 {
        let here = layer([x, y + dy, z], &mut spot);
        let fits = match here {
            Spot::Other => false,
            Spot::Air => below != Spot::Other,
            Spot::Water => below != Spot::Air,
        };
        if !fits {
            return false;
        }
        below = here;
    }
    true
}
