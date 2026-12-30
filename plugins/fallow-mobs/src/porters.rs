//! The copper golems of a plugin that runs them: they carry from copper chests to chests,
//! weather, take wax and turn to statues. The rules are those of vanilla 26.4.1.
//!
//! The minds only walk. What needs the instance happens here, before and after they choose:
//! [`Porters::think`] then [`Porters::apply`].
//!
//! `ponytail:` no golem waits for another at a chest, the lid of a chest stays shut, lightning
//! takes no stage off and an empty hand takes nothing from a golem. Upgrade path: the others
//! in the same call, and a block event, a strike and an empty-handed click from orewyn.

mod chest;
mod golem;
pub(crate) mod load;
mod statue;
mod trip;
mod weather;

use alloc::collections::{BTreeMap, BTreeSet};

use orewyn::chunks::mobs::{ClickAnswer, MobAnswer, MobBatch, MobLooks};
use orewyn::nbt_data::Tag;
use orewyn::prelude::*;
// The handle of the contract, not the `WorldHandle` of the prelude.
use orewyn::world::host::types::handles::WorldHandle as Handle;

use golem::Golem;

/// The type that carries.
pub(crate) const KIND: &str = "copper_golem";
/// The most worlds that are remembered.
const MOST_WORLDS: usize = 64;

/// What one golem does in this tick, besides walking.
#[derive(Debug)]
pub struct Order {
    number: u64,
    looks: MobLooks,
    answer: Option<ClickAnswer>,
    throws: Option<Vec3>,
    keeps: bool,
}

/// The golems of a plugin that runs them.
#[derive(Debug, Default)]
pub struct Porters {
    golems: BTreeMap<u128, Golem>,
    worlds: BTreeSet<String>,
}

impl Porters {
    /// Takes note of a world, so that its golems can be told apart by the handle of `think`.
    pub fn world(&mut self, name: &str) {
        if self.worlds.len() < MOST_WORLDS && !self.worlds.contains(name) {
            self.worlds.insert(name.to_string());
        }
    }

    /// Takes in the data of a golem that was asked for. Says whether it was one of its asks.
    pub fn read(&mut self, reply: &Answer<Vec<Tag>>) -> bool {
        let data = reply.result.as_ref().ok().and_then(|d| d.first());
        self.golems
            .values_mut()
            .any(|golem| golem.read(reply.ticket, data))
    }

    fn handle(&self, ctx: &mut Ctx, world: Handle) -> Option<WorldHandle> {
        let is = |found: &WorldHandle| {
            let it = found.to_wit();
            (it.slot, it.generation) == (world.slot, world.generation)
        };
        if let Ok(name) = ctx.default_world()
            && let Ok(found) = ctx.world(&name)
            && is(&found)
        {
            return Some(found);
        }
        self.worlds
            .iter()
            .filter_map(|name| ctx.world(name).ok())
            .find(is)
    }

    /// One tick of the golems of `batch`, the mobs of `world`: chooses where each walks, which
    /// it writes into the batch as its `target`, and does what it has arrived for.
    ///
    /// # Errors
    ///
    /// When the host refuses a call.
    pub fn think(
        &mut self,
        ctx: &mut Ctx,
        world: Handle,
        batch: &mut MobBatch,
    ) -> Result<Vec<Order>, Error> {
        if !batch.mobs.iter().any(|m| m.kind == KIND) {
            return Ok(Vec::new());
        }
        let Some(world) = self.handle(ctx, world) else {
            return Ok(Vec::new());
        };
        let now = ctx.game_time(world)?;
        let mut orders = Vec::new();
        for mob in batch.mobs.iter_mut().filter(|m| m.kind == KIND) {
            let golem = match self.golems.entry(mob.id) {
                alloc::collections::btree_map::Entry::Occupied(found) => found.into_mut(),
                alloc::collections::btree_map::Entry::Vacant(free) => {
                    free.insert(Golem::new(ctx, mob.id, now)?)
                }
            };
            orders.push(golem.tick(ctx, world, now, mob)?);
        }
        // `ponytail:` a golem that is gone or far is forgotten only when there are many.
        // Upgrade path: the removals of the instance.
        if self.golems.len() > 1024 {
            let here: BTreeSet<u128> = batch.mobs.iter().map(|m| m.id).collect();
            self.golems.retain(|id, _| here.contains(id));
        }
        Ok(orders)
    }

    /// Adds what the orders say to the answers of the minds.
    pub fn apply(orders: Vec<Order>, answers: &mut [MobAnswer]) {
        for order in orders {
            let Some(answer) = answers.iter_mut().find(|a| a.number == order.number) else {
                continue;
            };
            answer.action.looks = order.looks;
            answer.action.answer = order.answer;
            answer.action.throw_item = order.throws;
            answer.action.keep = order.keeps;
        }
    }
}
