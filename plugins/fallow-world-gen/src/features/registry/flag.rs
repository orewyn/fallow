//! The behaviour flags that the data of `extract-data` holds.

/// Whether the state is air.
pub const AIR: u64 = 1;
/// Whether another block may replace it.
pub const REPLACEABLE: u64 = 1 << 1;
/// Whether it is solid (the legacy flag).
pub const SOLID: u64 = 1 << 2;
/// `liquid` (the legacy flag).
pub const LIQUID: u64 = 1 << 3;
/// Whether it renders as a solid cube.
pub const SOLID_RENDER: u64 = 1 << 6;
/// Whether its collision shape is a full block.
pub const FULL_COLLISION: u64 = 1 << 7;
/// The collision shape is empty.
pub const NO_COLLISION: u64 = 1 << 8;
/// The fluid state is a source.
pub const FLUID_SOURCE: u64 = 1 << 9;
/// The fluid state is not empty.
pub const FLUID: u64 = 1 << 10;
/// The fluid is falling.
pub const FLUID_FALLING: u64 = 1 << 11;
/// First of six bits: the face is sturdy (down, up, north, south, west, east).
pub const STURDY_SHIFT: u32 = 12;
/// Shift of the fluid amount (4 bits).
pub const AMOUNT_SHIFT: u32 = 18;
/// The fluid is lava.
pub const LAVA: u64 = 1 << 22;
/// First of six bits: the face supports the centre.
pub const CENTER_SHIFT: u32 = 23;
/// First of six bits: the face supports the rim.
pub const RIGID_SHIFT: u32 = 29;
/// Carries redstone power through itself.
pub const CONDUCTOR: u64 = 1 << 35;
/// First of five bits: vanilla's ordinal of the instrument that a note block takes from it.
pub const INSTRUMENT_SHIFT: u32 = 36;
