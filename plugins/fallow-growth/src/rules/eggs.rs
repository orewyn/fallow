//! Turtle eggs, sniffer eggs and frogspawn: cracking, hatching and trampling.

use alloc::string::ToString as _;

use orewyn::chunks::behaviour::{Effect, Pos, Side};
use orewyn::chunks::ticks::{Reaction, TickPriority};
use orewyn::nbt_data::{Compound, Tag};

use super::{Cx, Dice, Growth, Lander, destroyed, set};
use fallow_world_gen::features::{State, flag};
use fallow_world_gen::running::World;

/// Vanilla's level event of the green sparkles of bone meal and of eggs on sand.
const SPARKLES: i32 = 2012;
/// Vanilla's level event of a sniffer egg on a block that speeds it.
const SNIFFER_BOOST: i32 = 3009;

/// A baby that a rule hatched, which the plugin summons.
pub(crate) struct Young {
    pub kind: &'static str,
    pub at: [f64; 3],
    pub yaw: f32,
    pub data: Compound,
}

/// What hatching asks of the world, and what it gives back.
#[derive(Default)]
pub(crate) struct Nest {
    /// Whether it is the time before dawn in which turtle eggs crack at once.
    pub night: bool,
    pub young: core::cell::RefCell<alloc::vec::Vec<Young>>,
    /// The sounds of blocks that a rule makes, by position and name.
    pub heard: core::cell::RefCell<alloc::vec::Vec<(Pos, &'static str)>>,
}

/// Whether turtle eggs crack on every random tick at this world time: vanilla's
/// `turtle_egg_hatch_chance` of the day timeline.
// ponytail: also in worlds with no day timeline. Upgrade path: ask the dimension.
pub(crate) const fn hatching_hour(time: u64) -> bool {
    matches!(time % 24_000, 21_062..21_905)
}

/// A fraction from 0 up to 1.
fn fraction(dice: &mut Dice<'_>) -> f64 {
    f64::from(dice.below(1 << 16)) / f64::from(1_u32 << 16)
}

/// A yaw of any whole degree.
fn any_yaw(dice: &mut Dice<'_>) -> f32 {
    f32::from(u16::try_from(dice.below(360)).unwrap_or(0))
}

fn aged(age: i32) -> (alloc::string::String, Tag) {
    ("Age".to_string(), Tag::Int(age))
}

fn crack(cx: Cx<'_>) -> Reaction {
    let hatch = cx.number(cx.state, "hatch");
    cx.grow(vec![(cx.pos, cx.set_number(cx.state, "hatch", hatch + 1))])
}

/// Mobs that land on turtle eggs without breaking them: the zombies go for eggs on purpose.
const LIGHT: [&str; 7] = [
    "bat",
    "turtle",
    "drowned",
    "husk",
    "zombie",
    "zombie_villager",
    "zombified_piglin",
];

pub(crate) struct Turtle;

/// Takes one egg of the cluster away, broken.
fn lose_egg(cx: Cx<'_>) -> Reaction {
    let eggs = cx.number(cx.state, "eggs");
    if eggs <= 1 {
        return destroyed(cx);
    }
    let mut out = set(vec![(cx.pos, cx.set_number(cx.state, "eggs", eggs - 1))]);
    let effect = Effect::broken(cx.state).map(|e| (cx.pos, e));
    out.effects.extend(effect);
    out
}

/// The eggs are gone and as many turtles stand there, at home.
fn hatch_turtles(cx: Cx<'_>) -> Reaction {
    let [x, y, z] = cx.pos;
    let mut out = set(vec![(cx.pos, cx.w.left(cx.state))]);
    for egg in 0..cx.number(cx.state, "eggs") {
        let effect = Effect::broken(cx.state).map(|e| (cx.pos, e));
        out.effects.extend(effect);
        let home = ("home_pos".to_string(), Tag::IntArray(cx.pos.to_vec()));
        cx.nest.young.borrow_mut().push(Young {
            kind: "turtle",
            at: [
                f64::from(x) + 0.3 + f64::from(egg) * 0.2,
                f64::from(y),
                f64::from(z) + 0.3,
            ],
            yaw: 0.0,
            data: Compound::from([aged(-24_000), home]),
        });
    }
    out
}

fn on_sand(cx: Cx<'_>) -> bool {
    cx.w.tagged(cx.at(Side::Down.from(cx.pos)), "sand")
}

impl Growth for Turtle {
    fn random(&self, cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
        if !(cx.nest.night || dice.one_in(500)) || !on_sand(cx) {
            Reaction::default()
        } else if cx.number(cx.state, "hatch") < 2 {
            crack(cx)
        } else {
            hatch_turtles(cx)
        }
    }

    fn placed(&self, cx: Cx<'_>, _: &mut Dice<'_>) -> Reaction {
        let mut out = Reaction::default();
        if on_sand(cx) {
            let sparkles = Effect::Level {
                event: SPARKLES,
                data: 15,
            };
            out.effects.push((cx.pos, sparkles));
        }
        out
    }

    fn landed(&self, cx: Cx<'_>, dice: &mut Dice<'_>, lander: &Lander<'_>) -> Reaction {
        let breaks = lander
            .mob
            .is_none_or(|kind| lander.griefing && !LIGHT.contains(&kind));
        if breaks {
            self.trampled(cx, dice, 3)
        } else {
            Reaction::default()
        }
    }

    fn trampled(&self, cx: Cx<'_>, dice: &mut Dice<'_>, chance: u32) -> Reaction {
        if dice.one_in(chance) {
            lose_egg(cx)
        } else {
            Reaction::default()
        }
    }
}

pub(crate) struct Sniffer;

fn boosted(cx: Cx<'_>) -> bool {
    cx.w.tagged(cx.at(Side::Down.from(cx.pos)), "sniffer_egg_hatch_boost")
}

impl Growth for Sniffer {
    fn ticks(&self, _: &World<'_>, _: State) -> bool {
        false
    }

    // Also runs after each crack, which starts the next of the three stages.
    fn placed(&self, cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
        let boost = boosted(cx);
        let stage = if boost { 4000 } else { 8000 };
        let mut out = Reaction::default();
        out.ticks
            .push((cx.pos, stage + dice.below(300), TickPriority::Normal));
        if boost {
            let shown = Effect::Level {
                event: SNIFFER_BOOST,
                data: 0,
            };
            out.effects.push((cx.pos, shown));
        }
        out
    }

    fn scheduled(&self, cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
        if cx.number(cx.state, "hatch") < 2 {
            return crack(cx);
        }
        let [x, y, z] = cx.pos;
        cx.nest.young.borrow_mut().push(Young {
            kind: "sniffer",
            at: [f64::from(x) + 0.5, f64::from(y) + 0.5, f64::from(z) + 0.5],
            yaw: any_yaw(dice),
            data: Compound::from([aged(-48_000)]),
        });
        destroyed(cx)
    }
}

pub(crate) struct Frogspawn;

/// Frogspawn lies on a water source, with no fluid where it is above it.
fn afloat(cx: Cx<'_>) -> bool {
    cx.w.water_source(Side::Down.from(cx.pos)) && !cx.w.flag(cx.state, flag::FLUID)
}

/// Two to five tadpoles, just under the surface.
fn tadpoles(cx: Cx<'_>, dice: &mut Dice<'_>) {
    let [x, y, z] = cx.pos;
    for _ in 0..2 + dice.below(4) {
        let dx = fraction(dice).clamp(0.2, 0.8);
        let dz = fraction(dice).clamp(0.2, 0.8);
        let persists = ("PersistenceRequired".to_string(), Tag::Byte(1));
        cx.nest.young.borrow_mut().push(Young {
            kind: "tadpole",
            at: [f64::from(x) + dx, f64::from(y) - 0.5, f64::from(z) + dz],
            yaw: any_yaw(dice),
            data: Compound::from([persists]),
        });
    }
}

impl Growth for Frogspawn {
    fn ticks(&self, _: &World<'_>, _: State) -> bool {
        false
    }

    fn placed(&self, cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
        let delay = 3600 + dice.below(8400);
        let mut out = Reaction::default();
        out.ticks.push((cx.pos, delay, TickPriority::Normal));
        out
    }

    fn scheduled(&self, cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
        if afloat(cx) {
            tadpoles(cx, dice);
        }
        destroyed(cx)
    }
}
