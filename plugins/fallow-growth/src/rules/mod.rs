//! Blocks that grow, spread, age and decay by themselves.
//!
//! Each rule does what a random tick (and the scheduled tick that goes with it) does to the blocks
//! that the table names. The chances are vanilla's; the random numbers are not.

use alloc::vec::Vec;
use orewyn::chunks::behaviour::{Effect, Pos, Side};
use orewyn::chunks::ticks::{Reaction, TickPriority};

use fallow_world_gen::features::State;
use fallow_world_gen::running::World;

mod bamboo;
mod bonemeal;
mod chorus;
mod column;
mod coral;
mod crop;
mod cx;
mod decay;
mod eggs;
mod eyeblossom;
mod farmland;
mod ghast;
mod minerals;
mod plants;
mod speleothem;
mod spread;
mod stem;
mod tree;
mod vine;
mod weather;

pub(crate) use bonemeal::{bonemeal, tree_now};
pub(crate) use cx::{Cx, Dice};
pub(crate) use eggs::{Nest, Young, hatching_hour};
pub(crate) use farmland::Lander;
pub(crate) use tree::Trees;
pub(crate) use weather::{Column, weathered};

/// The rules of one kind of growing block.
pub(crate) trait Growth: Sync {
    /// Whether the block takes random ticks.
    fn ticks(&self, _w: &World<'_>, _state: State) -> bool {
        true
    }

    /// What a random tick does.
    fn random(&self, _cx: Cx<'_>, _dice: &mut Dice<'_>) -> Reaction {
        Reaction::default()
    }

    /// The delay of the scheduled tick that the block wants after it or a neighbour changed.
    fn wants_tick(&self, _cx: Cx<'_>) -> Option<u32> {
        None
    }

    /// `onPlace`: what follows a block of this kind being set.
    fn placed(&self, cx: Cx<'_>, _dice: &mut Dice<'_>) -> Reaction {
        later(cx, self.wants_tick(cx))
    }

    /// A player or a mob is on the block, which breaks it with one chance in `chance`.
    fn trampled(&self, _cx: Cx<'_>, _dice: &mut Dice<'_>, _chance: u32) -> Reaction {
        Reaction::default()
    }

    /// A player or a mob fell onto the block.
    fn landed(&self, _cx: Cx<'_>, _dice: &mut Dice<'_>, _lander: &Lander<'_>) -> Reaction {
        Reaction::default()
    }

    /// `tick`.
    fn scheduled(&self, _cx: Cx<'_>, _dice: &mut Dice<'_>) -> Reaction {
        Reaction::default()
    }

    /// `updateShape`: what a change beside the block does to it. Only for a block that claims
    /// `shape`, which takes this from Orewyn.
    fn shaped(&self, cx: Cx<'_>) -> Reaction {
        later(cx, self.wants_tick(cx))
    }
}

/// The scheduled tick of the block at hand in `delay` ticks; nothing for `None`.
pub(crate) fn later(cx: Cx<'_>, delay: Option<u32>) -> Reaction {
    Reaction {
        ticks: delay
            .map(|delay| (cx.pos, delay, TickPriority::Normal))
            .into_iter()
            .collect(),
        ..Reaction::default()
    }
}

/// Java classes and their rules. The first class that a block is of wins.
const TABLE: &[(&str, &dyn Growth)] = &[
    ("BeetrootBlock", &crop::Slow),
    ("TorchflowerCropBlock", &crop::Slow),
    ("CropBlock", &crop::Crop),
    ("PitcherCropBlock", &crop::Pitcher),
    ("NetherWartBlock", &crop::NetherWart),
    ("CocoaBlock", &crop::Cocoa),
    ("SweetBerryBushBlock", &crop::SweetBerry),
    ("StemBlock", &stem::Stem),
    ("AttachedStemBlock", &stem::Attached),
    ("FarmlandBlock", &farmland::Farmland),
    ("PathBlock", &farmland::Path),
    ("SugarCaneBlock", &column::SugarCane),
    ("CactusBlock", &column::Cactus),
    ("BambooSaplingBlock", &bamboo::Shoot),
    ("BambooStalkBlock", &bamboo::Stalk),
    ("GrowingPlantHeadBlock", &plants::Head),
    ("GrowingPlantBodyBlock", &plants::Body),
    ("MangrovePropaguleBlock", &tree::Propagule),
    ("SaplingBlock", &tree::Sapling),
    ("VineBlock", &vine::Vine),
    ("SpreadingSnowyBlock", &spread::Grass),
    ("NyliumBlock", &spread::Nylium),
    ("MushroomBlock", &spread::Mushroom),
    ("LeavesBlock", &decay::Leaves),
    ("FrostedIceBlock", &decay::FrostedIce),
    ("IceBlock", &decay::Ice),
    ("SnowLayerBlock", &decay::Snow),
    ("BuddingAmethystBlock", &minerals::BuddingAmethyst),
    ("TurtleEggBlock", &eggs::Turtle),
    ("SnifferEggBlock", &eggs::Sniffer),
    ("FrogspawnBlock", &eggs::Frogspawn),
    ("ChorusFlowerBlock", &chorus::ChorusFlower),
    ("BaseCoralPlantTypeBlock", &coral::Coral),
    ("CoralBlock", &coral::Coral),
    ("SpeleothemBlock", &speleothem::Speleothem),
    ("AbstractCauldronBlock", &speleothem::Cauldron),
    ("EyeblossomBlock", &eyeblossom::Flower),
    ("FlowerPotBlock", &eyeblossom::Potted),
    ("DriedGhastBlock", &ghast::DriedGhast),
];

/// The rules of the block of a state; `None` for a block that does not change by itself.
pub(crate) fn rules(w: &World<'_>, state: State) -> Option<&'static dyn Growth> {
    TABLE
        .iter()
        .find(|(class, _)| w.is(state, class))
        .map(|(_, rules)| *rules)
}

/// The block at hand breaks by its tick, which players see and hear
/// and which leaves the fluid of the block.
pub(crate) fn destroyed(cx: Cx<'_>) -> Reaction {
    let left = cx.w.left(cx.state);
    let mut out = set(vec![(cx.pos, left)]);
    let effect = Effect::broken(cx.state).map(|e| (cx.pos, e));
    out.effects.extend(effect);
    out
}

/// Blocks that change with no event: ageing and decay.
pub(crate) fn set(blocks: Vec<(Pos, State)>) -> Reaction {
    Reaction {
        blocks,
        ..Reaction::default()
    }
}

/// Offsets `pos` by the three steps.
pub(crate) const fn off([x, y, z]: Pos, dx: i32, dy: i32, dz: i32) -> Pos {
    [
        x.saturating_add(dx),
        y.saturating_add(dy),
        z.saturating_add(dz),
    ]
}

/// The six sides, down and up first.
pub(crate) const SIDES: [Side; 6] = [
    Side::Down,
    Side::Up,
    Side::North,
    Side::South,
    Side::West,
    Side::East,
];

/// The four horizontal directions, in vanilla's order.
pub(crate) const HORIZONTAL: [Side; 4] = [Side::North, Side::East, Side::South, Side::West];

/// The name of a horizontal or vertical side, as block properties use it.
pub(crate) const fn side_name(side: Side) -> &'static str {
    match side {
        Side::Down => "down",
        Side::Up => "up",
        Side::North => "north",
        Side::South => "south",
        Side::West => "west",
        Side::East => "east",
    }
}
