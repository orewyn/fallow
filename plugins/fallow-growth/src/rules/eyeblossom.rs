//! Eyeblossoms, in the ground and in a flower pot, which open at night and close by day.

use alloc::vec::Vec;

use orewyn::chunks::behaviour::{Effect, Pos};
use orewyn::chunks::ticks::{Reaction, TickPriority};

use super::{Cx, Dice, Growth};
use fallow_world_gen::features::State;
use fallow_world_gen::running::World;

/// What differs between a flower that opens and one that closes: how it is after the change.
struct Turned {
    block: &'static str,
    potted: &'static str,
    /// The color of the particle.
    color: u32,
    /// The sound of the flower that a random tick turns, and of each that follows it.
    sounds: [&'static str; 2],
}

const OPEN: Turned = Turned {
    block: "minecraft:open_eyeblossom",
    potted: "minecraft:potted_open_eyeblossom",
    color: 0x00FC_7812,
    sounds: ["block.eyeblossom.open_long", "block.eyeblossom.open"],
};

const CLOSED: Turned = Turned {
    block: "minecraft:closed_eyeblossom",
    potted: "minecraft:potted_closed_eyeblossom",
    color: 0x005F_5F5F,
    sounds: ["block.eyeblossom.close_long", "block.eyeblossom.close"],
};

/// How far the flowers that follow one that turned can be, on each axis.
const NEAR: [i32; 3] = [3, 2, 3];

/// What the flower or pot here turns into now, if the time of day asks for the other one.
fn due(cx: Cx<'_>) -> Option<&'static Turned> {
    let name = cx.w.name(cx.state);
    let open = name == OPEN.block || name == OPEN.potted;
    let want = cx.w.view.eyeblossom_open()?;
    (want != open).then_some(if want { &OPEN } else { &CLOSED })
}

/// A number from 0 to 1, without 1.
fn unit(dice: &mut Dice<'_>) -> f64 {
    f64::from(dice.below(1 << 16)) / f64::from(1_u32 << 16)
}

/// The particle that rises from a flower that turned.
fn trail(pos: Pos, color: u32, dice: &mut Dice<'_>) -> Effect {
    let reach = 0.5 + unit(dice);
    let toward = [unit(dice) - 0.5, unit(dice) + 1.0, unit(dice) - 0.5];
    let mut target = pos.map(|v| f64::from(v) + 0.5);
    for (at, by) in target.iter_mut().zip(toward) {
        *at += by * reach;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "from 10 to 30, as vanilla casts it"
    )]
    let ticks = (20.0 * reach) as u32;
    Effect::Trail {
        target,
        color,
        ticks,
    }
}

/// The block here becomes `block`, with the particle and the sound.
fn turn(cx: Cx<'_>, block: &str, to: &Turned, sound: usize, dice: &mut Dice<'_>) -> Reaction {
    let mut heard = cx.nest.heard.borrow_mut();
    heard.extend(to.sounds.get(sound).map(|&name| (cx.pos, name)));
    Reaction {
        blocks: Vec::from([(cx.pos, cx.default_of(block))]),
        effects: Vec::from([(cx.pos, trail(cx.pos, to.color, dice))]),
        ..Reaction::default()
    }
}

/// The ticks of the flowers near that are still as this one was: the farther, the later.
fn followers(cx: Cx<'_>, dice: &mut Dice<'_>) -> Vec<(Pos, u32, TickPriority)> {
    let [dx, dy, dz] = NEAR;
    let mut ticks = Vec::new();
    for x in -dx..=dx {
        for y in -dy..=dy {
            for z in -dz..=dz {
                let at = super::off(cx.pos, x, y, z);
                if at == cx.pos || cx.w.view.state(at) != Some(cx.state) {
                    continue;
                }
                // Vanilla waits 5 to 10 ticks for each block of the distance.
                let squared = u32::try_from(x * x + y * y + z * z).unwrap_or(0);
                let [first, last] = [(25 * squared).isqrt(), (100 * squared).isqrt()];
                let delay = first + dice.below(last - first + 1);
                ticks.push((at, delay, TickPriority::Normal));
            }
        }
    }
    ticks
}

/// Turns the flower if it is time, with the sound `sound` of the two.
fn change(cx: Cx<'_>, sound: usize, dice: &mut Dice<'_>) -> Reaction {
    let Some(to) = due(cx) else {
        return Reaction::default();
    };
    let mut out = turn(cx, to.block, to, sound, dice);
    out.ticks = followers(cx, dice);
    out
}

pub(crate) struct Flower;

impl Growth for Flower {
    fn random(&self, cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
        change(cx, 0, dice)
    }

    fn scheduled(&self, cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
        change(cx, 1, dice)
    }
}

/// A flower pot, of which only those with an eyeblossom change. No flower follows one.
pub(crate) struct Potted;

fn holds_eyeblossom(w: &World<'_>, state: State) -> bool {
    let name = w.name(state);
    name == OPEN.potted || name == CLOSED.potted
}

impl Growth for Potted {
    fn ticks(&self, w: &World<'_>, state: State) -> bool {
        holds_eyeblossom(w, state)
    }

    fn random(&self, cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
        match due(cx) {
            Some(to) if holds_eyeblossom(&cx.w, cx.state) => turn(cx, to.potted, to, 0, dice),
            _ => Reaction::default(),
        }
    }
}
