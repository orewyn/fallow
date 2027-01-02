//! The block classes and properties that the rules of world generation ask for, each with a
//! number, so that a rule compares no text while it places blocks.

use alloc::string::String;

use super::{State, StateRegistry};

/// The position of a property that a block lacks.
pub(super) const ABSENT: u8 = u8::MAX;

/// An enum of names, each variant documented by the name that it stands for.
macro_rules! named {
    ($(#[$about:meta])* $kind:ident { $($variant:ident = $name:literal,)+ }) => {
        $(#[$about])*
        #[derive(Debug, Clone, Copy)]
        pub enum $kind {
            $(#[doc = concat!("`", $name, "`")]
            $variant,)+
        }

        impl $kind {
            /// The names, in the order of the numbers.
            pub(super) const NAMES: &'static [&'static str] = &[$($name),+];
            /// Every variant, in the order of the numbers.
            #[cfg(test)]
            pub(super) const ALL: &'static [Self] = &[$(Self::$variant),+];
        }
    };
}

named! {
    /// A Java class of blocks.
    Class {
        Liquid = "LiquidBlock",
        Falling = "FallingBlock",
        DoublePlant = "DoublePlantBlock",
        MossyCarpet = "MossyCarpetBlock",
        Multiface = "MultifaceBlock",
        Vine = "VineBlock",
        Snowy = "SnowyBlock",
        Vegetation = "VegetationBlock",
        Carpet = "CarpetBlock",
        SnowLayer = "SnowLayerBlock",
        SporeBlossom = "SporeBlossomBlock",
        Seagrass = "SeagrassBlock",
        TallSeagrass = "TallSeagrassBlock",
        Azalea = "AzaleaBlock",
        NetherWart = "NetherWartBlock",
        WitherRose = "WitherRoseBlock",
        Crop = "CropBlock",
        MangrovePropagule = "MangrovePropaguleBlock",
        DryVegetation = "DryVegetationBlock",
        LilyPad = "LilyPadBlock",
        SmallDripleaf = "SmallDripleafBlock",
        BigDripleaf = "BigDripleafBlock",
        NetherRoots = "NetherRootsBlock",
        NetherFungus = "NetherFungusBlock",
        NetherSprouts = "NetherSproutsBlock",
        SugarCane = "SugarCaneBlock",
        Cactus = "CactusBlock",
        Fire = "FireBlock",
        SoulFire = "SoulFireBlock",
        Mushroom = "MushroomBlock",
        LeafLitter = "LeafLitterBlock",
        CactusFlower = "CactusFlowerBlock",
        SeaPickle = "SeaPickleBlock",
        Fence = "FenceBlock",
        IronBars = "IronBarsBlock",
        WallTorch = "WallTorchBlock",
        Ladder = "LadderBlock",
        Torch = "TorchBlock",
        Stair = "StairBlock",
        Wall = "WallBlock",
        FenceGate = "FenceGateBlock",
        Door = "DoorBlock",
        WallBanner = "WallBannerBlock",
        Chest = "ChestBlock",
        CopperChest = "CopperChestBlock",
        Leaves = "LeavesBlock",
        Barrel = "BarrelBlock",
        Dispenser = "DispenserBlock",
        Hopper = "HopperBlock",
        ShulkerBox = "ShulkerBoxBlock",
        Crafter = "CrafterBlock",
        DecoratedPot = "DecoratedPotBlock",
    }
}

named! {
    /// A property of block states.
    Property {
        Half = "half",
        Waterlogged = "waterlogged",
        Down = "down",
        Up = "up",
        North = "north",
        South = "south",
        West = "west",
        East = "east",
        Snowy = "snowy",
        Type = "type",
        Facing = "facing",
        Shape = "shape",
        InWall = "in_wall",
        Hanging = "hanging",
        Layers = "layers",
        Thickness = "thickness",
        VerticalDirection = "vertical_direction",
        Bottom = "bottom",
    }
}

const _: () = assert!(
    Class::NAMES.len() <= 64,
    "a block holds its classes in 64 bits"
);

/// A class, by number or by its name.
pub trait ClassKey: Copy {
    /// Whether the block of `state` is of the class.
    fn holds(self, registry: &StateRegistry, state: State) -> bool;
}

/// A property, by number or by its name.
pub trait PropertyKey: Copy {
    /// Where the block of `state` keeps the property, if it has it.
    fn position(self, registry: &StateRegistry, state: State) -> Option<usize>;
}

impl StateRegistry {
    /// Whether the block of a state is of the Java class (or a subclass of it).
    #[must_use]
    pub fn is_class(&self, state: State, class: impl ClassKey) -> bool {
        class.holds(self, state)
    }

    /// The value of a property, if the block has it.
    #[must_use]
    pub fn get(&self, state: State, property: impl PropertyKey) -> Option<&str> {
        let at = property.position(self, state)?;
        let value = self.states[state as usize].1[at] as usize;
        Some(&self.block(state).properties[at].1[value])
    }

    /// Whether the block has the property.
    #[must_use]
    pub fn has_property(&self, state: State, property: impl PropertyKey) -> bool {
        property.position(self, state).is_some()
    }

    /// The state with one property changed; the same state if the block lacks the property or
    /// the value.
    #[must_use]
    pub fn with(&self, state: State, property: impl PropertyKey, value: &str) -> State {
        let Some(at) = property.position(self, state) else {
            return state;
        };
        let block = self.block(state);
        let Some(new) = block.properties[at].1.iter().position(|v| v == value) else {
            return state;
        };
        let old = &self.states[state as usize].1;
        let mut radix = 0;
        for (i, (_, all)) in block.properties.iter().enumerate() {
            let value = if i == at { new } else { old[i] as usize };
            radix = radix * all.len() + value;
        }
        block.ids[radix]
    }
}

impl ClassKey for Class {
    fn holds(self, registry: &StateRegistry, state: State) -> bool {
        registry.block(state).class_bits & (1 << self as u32) != 0
    }
}

impl<T: AsRef<str> + Copy> ClassKey for T {
    fn holds(self, registry: &StateRegistry, state: State) -> bool {
        let chain = &registry.classes[registry.states[state as usize].0 as usize];
        chain.iter().any(|c| c == self.as_ref())
    }
}

impl PropertyKey for Property {
    fn position(self, registry: &StateRegistry, state: State) -> Option<usize> {
        let at = registry.block(state).positions[self as usize];
        (at != ABSENT).then(|| usize::from(at))
    }
}

impl<T: AsRef<str> + Copy> PropertyKey for T {
    fn position(self, registry: &StateRegistry, state: State) -> Option<usize> {
        let properties = &registry.block(state).properties;
        properties.iter().position(|p| p.0 == self.as_ref())
    }
}

/// The bits of the classes of `chain` that have a number.
pub(super) fn class_bits(chain: &[String]) -> u64 {
    (Class::NAMES.iter().enumerate())
        .filter(|(_, name)| chain.iter().any(|c| c == *name))
        .fold(0, |bits, (number, _)| bits | (1 << number))
}

#[cfg(test)]
mod tests {
    use super::{Class, Property};
    use crate::features::region::tests::shared;

    /// A name with a typo would give a number that no block answers to, and the rule that asks
    /// for it would silently never run.
    #[test]
    fn a_number_answers_as_its_name_does() {
        let shared = shared();
        let registry = &shared.registry;
        let states = || (0..).take(registry.len());
        for (&class, name) in Class::ALL.iter().zip(Class::NAMES) {
            let of_it = |state| registry.is_class(state, *name);
            assert!(states().any(of_it), "no block is a {name}");
            assert!(states().all(|state| registry.is_class(state, class) == of_it(state)));
        }
        for (&property, name) in Property::ALL.iter().zip(Property::NAMES) {
            let value = |state| registry.get(state, *name);
            assert!(
                states().any(|state| value(state).is_some()),
                "no block has {name}"
            );
            assert!(states().all(|state| registry.get(state, property) == value(state)));
        }
    }
}
