//! The plugins `fallow:mobs` and `fallow:mobs/<name>`, which this package and `plugins/fallow`
//! compile. `fallow:mobs` runs the mobs of each world that names it; a `fallow:mobs/<name>` holds
//! no code and only says that the mob of that name is on.

#![expect(
    clippy::used_underscore_binding,
    reason = "the macro `provides` passes every argument of the contract on, the unused ones too"
)]

use fallow_mobs::{Kind, call_packs, mob_types, morning_gifts, spawn_lists};
use orewyn::chunks::db::{decode, encode};
use orewyn::chunks::mobs::{MobAnswer, MobBatch};
use orewyn::mob_provider::{Minds, spawns, types};
use orewyn::prelude::*;
// The handle of the contract, not the `WorldHandle` of the prelude.
use orewyn::world::host::types::handles::WorldHandle as Handle;

// The type that `provides` implements the contract on: `export!` defines it at the root of
// the crate.
use crate::__OrewynExports;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:mobs")]
#[derive(Default)]
pub(crate) struct Mobs {
    minds: Minds,
    /// The beds that players got up from in the morning, until a batch has them.
    woken: Vec<[i32; 3]>,
    /// Counts the mornings' gifts apart.
    calls: u64,
}

/// The most beds that wait for a batch of their world.
const MOST_WOKEN: usize = 64;

#[orewyn::handlers(id = "fallow:mobs")]
impl Mobs {
    #[orewyn::react("orewyn:player/wake")]
    fn got_up(&mut self, _: &mut Ctx, woke: &Reaction<PlayerWake>) {
        if woke.event.reason == WakeReason::Day && self.woken.len() < MOST_WOKEN {
            self.woken.push(woke.event.bed.into());
        }
    }
}

#[orewyn::provides("orewyn:mobs/api@0.1")]
#[allow(
    clippy::unused_self,
    clippy::unnecessary_wraps,
    clippy::needless_pass_by_value,
    reason = "the contract gives the signatures, and the macro calls them"
)]
impl Mobs {
    fn types(&mut self, ctx: &mut Ctx, _world: Handle) -> Result<Vec<u8>, String> {
        let on = ctx.running_plugins();
        let is_on = |name: &str| {
            on.iter()
                .any(|id| id.strip_prefix("fallow:mobs/") == Some(name))
        };
        Ok(types(&mob_types(is_on)))
    }

    fn spawns(&mut self, _world: Handle) -> Result<Vec<u8>, String> {
        Ok(spawns(&spawn_lists()))
    }

    fn think(&mut self, world: Handle, mobs: Vec<u8>) -> Result<Vec<u8>, String> {
        let mut batch: MobBatch = decode(&mobs).ok_or("the mobs are not valid")?;
        call_packs(&mut batch);
        self.calls = self.calls.wrapping_add(1);
        let givers = morning_gifts(&batch, &mut self.woken, self.calls);
        let answers = self.minds.think(world, &encode(&batch), |name, seed| {
            Kind::of(name).map(|kind| kind.mind(seed))
        })?;
        if givers.is_empty() {
            return Ok(answers);
        }
        let mut answers: Vec<MobAnswer> = decode(&answers).ok_or("the answers are not valid")?;
        for answer in &mut answers {
            answer.action.lays |= givers.contains(&answer.number);
        }
        Ok(encode(&answers))
    }
}

/// The plugins that turn one mob on, each with its struct.
macro_rules! switches {
    ($($name:ident = $id:literal),* $(,)?) => {$(
        /// A switch of one mob.
        #[orewyn::plugin(id = $id)]
        #[derive(Default)]
        pub(crate) struct $name;

        #[orewyn::handlers(id = $id)]
        impl $name {}
    )*};
}

switches!(
    Armadillo = "fallow:mobs/armadillo",
    Bat = "fallow:mobs/bat",
    Bee = "fallow:mobs/bee",
    Cat = "fallow:mobs/cat",
    Chicken = "fallow:mobs/chicken",
    Cod = "fallow:mobs/cod",
    Cow = "fallow:mobs/cow",
    GlowSquid = "fallow:mobs/glow_squid",
    Goat = "fallow:mobs/goat",
    Mooshroom = "fallow:mobs/mooshroom",
    Ocelot = "fallow:mobs/ocelot",
    Pig = "fallow:mobs/pig",
    PolarBear = "fallow:mobs/polar_bear",
    Pufferfish = "fallow:mobs/pufferfish",
    Rabbit = "fallow:mobs/rabbit",
    Salmon = "fallow:mobs/salmon",
    Sheep = "fallow:mobs/sheep",
    Squid = "fallow:mobs/squid",
    TropicalFish = "fallow:mobs/tropical_fish",
    Wolf = "fallow:mobs/wolf",
);
