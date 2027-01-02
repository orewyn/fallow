//! The rule by which a block takes its shape from its neighbours, resolved once for each block
//! when the registry loads, so that a shape update asks for no class.

use super::Class;

/// The shape rule of a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    /// No update changes the block.
    Still,
    Fence,
    Bars,
    Stairs,
    Wall,
    FenceGate,
    Door,
    WallBanner,
    Chest,
    /// Hangs on the side of the block that holds it.
    HungOnSide,
    Torch,
    Speleothem,
    DoublePlant,
    MossyCarpet,
    Multiface,
    Vine,
    Snowy,
    /// Breaks where it cannot survive.
    Fragile,
}

/// The rules of the blocks that join or hang on their neighbours. The first that fits wins.
const JOINING: [(Class, Shape); 11] = [
    (Class::Fence, Shape::Fence),
    (Class::IronBars, Shape::Bars),
    (Class::Stair, Shape::Stairs),
    (Class::Wall, Shape::Wall),
    (Class::FenceGate, Shape::FenceGate),
    (Class::Door, Shape::Door),
    (Class::WallBanner, Shape::WallBanner),
    (Class::Chest, Shape::Chest),
    (Class::WallTorch, Shape::HungOnSide),
    (Class::Ladder, Shape::HungOnSide),
    (Class::Torch, Shape::Torch),
];

/// The rules of the other blocks. The first that fits wins.
const OTHERS: [(Class, Shape); 9] = [
    (Class::DoublePlant, Shape::DoublePlant),
    (Class::MossyCarpet, Shape::MossyCarpet),
    (Class::Multiface, Shape::Multiface),
    (Class::Vine, Shape::Vine),
    (Class::Snowy, Shape::Snowy),
    (Class::Vegetation, Shape::Fragile),
    (Class::Carpet, Shape::Fragile),
    (Class::SnowLayer, Shape::Fragile),
    (Class::SporeBlossom, Shape::Fragile),
];

impl Shape {
    /// The rule of a block with the classes of `class_bits`; `pointed` for a block with a
    /// thickness.
    pub(super) fn of(class_bits: u64, pointed: bool) -> Self {
        let is = |class: Class| class_bits & (1 << class as u32) != 0;
        let first = |rules: &[(Class, Shape)]| rules.iter().find(|r| is(r.0)).map(|r| r.1);
        if is(Class::Liquid) {
            return Shape::Still;
        }
        first(&JOINING)
            .or_else(|| pointed.then_some(Shape::Speleothem))
            .or_else(|| first(&OTHERS))
            .unwrap_or(Shape::Still)
    }
}

#[cfg(test)]
mod tests {
    use super::Shape;
    use crate::features::region::tests::shared;

    #[test]
    fn a_block_takes_the_rule_of_its_classes() {
        let shared = shared();
        let registry = &shared.registry;
        for (block, shape) in [
            ("water", Shape::Still),
            ("stone", Shape::Still),
            ("trapped_chest", Shape::Chest),
            ("wall_torch", Shape::HungOnSide),
            ("torch", Shape::Torch),
            ("glass_pane", Shape::Bars),
            ("pointed_dripstone", Shape::Speleothem),
            ("grass_block", Shape::Snowy),
            ("short_grass", Shape::Fragile),
        ] {
            let state = registry.default_state(&format!("minecraft:{block}"));
            assert_eq!(
                state.map(|state| registry.shape(state)),
                Some(shape),
                "{block}"
            );
        }
    }
}
