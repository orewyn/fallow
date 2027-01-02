//! Farmland gets wet near water and dries without it; farmland and paths under a solid block
//! turn back to dirt,
//! and what falls onto farmland tramples it.

use orewyn::chunks::behaviour::Side;
use orewyn::chunks::ticks::Reaction;

use super::{Cx, Dice, Growth, off, set};
use fallow_world_gen::features::flag;

/// Whether water is within 4 blocks on the level of the farmland or one above.
fn near_water(cx: Cx<'_>) -> bool {
    (-4..=4).any(|dx| {
        (-4..=4)
            .any(|dz| (0..=1).any(|dy| cx.w.holds_fluid(cx.at(off(cx.pos, dx, dy, dz)), "water")))
    })
}

/// Whether a solid block that the ground cannot carry sits on top.
fn covered(cx: Cx<'_>) -> bool {
    let above = cx.at(Side::Up.from(cx.pos));
    cx.w.flag(above, flag::SOLID)
}

fn dirt(cx: Cx<'_>) -> Reaction {
    cx.fade(cx.default_of("minecraft:dirt"))
}

/// Dirt when the ground wants the tick that came, and nothing when it no longer does.
fn dirt_if_due(ground: &impl Growth, cx: Cx<'_>) -> Reaction {
    if ground.wants_tick(cx).is_some() {
        dirt(cx)
    } else {
        Reaction::default()
    }
}

/// A player or a mob that fell onto a block.
pub(crate) struct Lander<'a> {
    /// The kind of a mob, such as `cow`; `None` for a player.
    pub mob: Option<&'a str>,
    /// Whether mobs may change blocks: the game rule `mob_griefing`.
    pub griefing: bool,
    /// How far it fell, in blocks.
    pub fallen: f64,
}

/// The mobs too small to trample farmland: vanilla asks for a width times width times height
/// above 0.512 blocks.
// ponytail: by the size of a grown mob, so a baby or a small slime counts as its kind does.
// Upgrade path: the box of the mob over the SDK.
const SMALL: [&str; 25] = [
    "allay",
    "armadillo",
    "armor_stand",
    "axolotl",
    "bat",
    "bee",
    "cat",
    "cave_spider",
    "chicken",
    "cod",
    "copper_golem",
    "endermite",
    "fox",
    "frog",
    "ocelot",
    "parrot",
    "phantom",
    "pufferfish",
    "rabbit",
    "salmon",
    "silverfish",
    "tadpole",
    "tropical_fish",
    "vex",
    "wolf",
];

pub(crate) struct Farmland;

impl Farmland {
    fn kept(cx: Cx<'_>) -> bool {
        cx.w.tagged(cx.at(Side::Up.from(cx.pos)), "maintains_farmland")
    }
}

impl Growth for Farmland {
    fn random(&self, cx: Cx<'_>, _: &mut Dice<'_>) -> Reaction {
        let moisture = cx.number(cx.state, "moisture");
        if near_water(cx) || cx.w.rains_at(Side::Up.from(cx.pos)) {
            if moisture == 7 {
                return Reaction::default();
            }
            return set(vec![(cx.pos, cx.set_number(cx.state, "moisture", 7))]);
        }
        if moisture > 0 {
            let drier = cx.set_number(cx.state, "moisture", moisture - 1);
            return set(vec![(cx.pos, drier)]);
        }
        if Self::kept(cx) {
            Reaction::default()
        } else {
            dirt(cx)
        }
    }

    fn wants_tick(&self, cx: Cx<'_>) -> Option<u32> {
        (covered(cx) && !Self::kept(cx)).then_some(1)
    }

    fn landed(&self, cx: Cx<'_>, dice: &mut Dice<'_>, lander: &Lander<'_>) -> Reaction {
        let heavy = lander
            .mob
            .is_none_or(|kind| lander.griefing && !SMALL.contains(&kind));
        #[expect(clippy::cast_possible_truncation, reason = "a chance, as Java's float")]
        let chance = (lander.fallen - 0.5) as f32;
        if heavy && dice.chance(chance) {
            dirt(cx)
        } else {
            Reaction::default()
        }
    }

    fn scheduled(&self, cx: Cx<'_>, _: &mut Dice<'_>) -> Reaction {
        dirt_if_due(self, cx)
    }
}

pub(crate) struct Path;

impl Growth for Path {
    fn ticks(&self, _: &fallow_world_gen::running::World<'_>, _: u32) -> bool {
        false
    }

    fn wants_tick(&self, cx: Cx<'_>) -> Option<u32> {
        let gate = cx.w.is(cx.at(Side::Up.from(cx.pos)), "FenceGateBlock");
        (covered(cx) && !gate).then_some(1)
    }

    fn scheduled(&self, cx: Cx<'_>, _: &mut Dice<'_>) -> Reaction {
        dirt_if_due(self, cx)
    }
}
