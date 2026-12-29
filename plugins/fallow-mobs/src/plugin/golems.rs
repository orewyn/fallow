//! What the golems need of the instance, before and after their minds choose: repairs, the
//! anger of a village, the fling of a hit, and the snow and the melting of a snow golem.
//!
//! `ponytail:` one hit on any villager angers golems, none swings an arm or offers a poppy, and
//! a repair heals 24, not 25. Upgrade paths: gossip, an entity event and a heal of orewyn.

use alloc::collections::BTreeMap;
use alloc::format;

use fallow_nearby::feet;
use orewyn::chunks::mobs::{ClickAnswer, MobAnswer, MobAttack, MobBatch, MobTarget};
use orewyn::nbt_data::Tag;
use orewyn::prelude::*;
// The handle of the contract, not the `WorldHandle` of the prelude.
use orewyn::world::host::types::handles::WorldHandle as Handle;

#[path = "golems/iron.rs"]
mod iron;
#[path = "golems/snow.rs"]
mod snow;

use iron::Iron;

const IRON: &str = "iron_golem";
const SNOW: &str = "snow_golem";
/// How far from a hit villager a golem takes offence, to the sides and up or down.
const VILLAGE: [f64; 2] = [10.0, 8.0];
/// The most golems and worlds that are remembered.
const MOST: usize = 1024;

/// The golems of the plugin.
#[derive(Debug, Default)]
pub(super) struct Golems {
    irons: BTreeMap<u128, Iron>,
    /// The players who hit a villager since the last batch, and where the villager was.
    hits: Vec<(PlayerHandle, Vec3)>,
    worlds: Vec<String>,
}

/// What the plugin adds to the answer of one mob.
pub(super) struct Order {
    number: u64,
    answer: ClickAnswer,
}

fn uuid(id: u128) -> String {
    format!("{id:032x}")
}

fn warn(ctx: &mut Ctx, done: Result<(), Error>) {
    if let Err(e) = done {
        ctx.warn(format!("could not run a golem: {e}"));
    }
}

impl Golems {
    /// Takes note of a world, so that its golems can be told apart by the handle of `think`.
    pub(super) fn world(&mut self, name: &str) {
        if self.worlds.len() < MOST && !self.worlds.iter().any(|w| w == name) {
            self.worlds.push(name.to_string());
        }
    }

    /// Takes note of a player who hit the villager at `at`.
    pub(super) fn offended(&mut self, by: PlayerHandle, at: Vec3) {
        if self.hits.len() < MOST {
            self.hits.push((by, at));
        }
    }

    /// Takes in the data of a golem that was asked for.
    pub(super) fn read(&mut self, reply: &Answer<Vec<Tag>>) {
        let asked = |iron: &&mut Iron| iron.asked == Some(reply.ticket);
        let Some(iron) = self.irons.values_mut().find(asked) else {
            return;
        };
        iron.read(reply);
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
        let mut known = self.worlds.iter().filter_map(|name| ctx.world(name).ok());
        known.find(is)
    }

    /// One tick of the golems of `batch`, the mobs of `world`, before the minds choose. It
    /// sets who offended an iron golem as who hurt it.
    pub(super) fn before(
        &mut self,
        ctx: &mut Ctx,
        world: Handle,
        batch: &mut MobBatch,
    ) -> Vec<Order> {
        let hits = core::mem::take(&mut self.hits);
        if !batch.mobs.iter().any(|m| m.kind == IRON || m.kind == SNOW) {
            return Vec::new();
        }
        let Some(world) = self.handle(ctx, world) else {
            return Vec::new();
        };
        // The players of the batch who hit a villager, and where.
        let offenders: Vec<(u128, Vec3)> = hits
            .into_iter()
            .filter_map(|(player, villager)| {
                let at = feet(ctx, player)?;
                let same = |p: &[f64; 3]| {
                    (p[0] - at.x).abs() < 1.0
                        && (p[1] - at.y).abs() < 1.0
                        && (p[2] - at.z).abs() < 1.0
                };
                let found = batch.players.iter().find(|p| same(&p.feet))?;
                Some((found.id, villager))
            })
            .collect();
        let mut orders = Vec::new();
        for mob in &mut batch.mobs {
            if mob.kind == SNOW {
                let done = snow::tick(ctx, world, mob);
                warn(ctx, done);
            }
            if mob.kind != IRON {
                continue;
            }
            let near = |at: Vec3| {
                (mob.feet[0] - at.x).abs() <= VILLAGE[0]
                    && (mob.feet[2] - at.z).abs() <= VILLAGE[0]
                    && (mob.feet[1] - at.y).abs() <= VILLAGE[1]
            };
            if let Some(&(by, _)) = offenders.iter().find(|&&(_, at)| near(at)) {
                mob.hurt_by = Some(by);
            }
            let iron = self.irons.entry(mob.id).or_default();
            let done = iron.tick(ctx, world, mob, &mut orders);
            warn(ctx, done);
            let player = |id| batch.players.iter().any(|p| p.id == id);
            if self.irons.get(&mob.id).is_some_and(|i| i.made) {
                mob.hurt_by = mob.hurt_by.filter(|&id| !player(id));
            }
        }
        // `ponytail:` a golem that is gone is forgotten only when there are many. Upgrade
        // path: the removals of the instance.
        if self.irons.len() > MOST {
            self.irons
                .retain(|id, _| batch.mobs.iter().any(|m| m.id == *id));
        }
        orders
    }

    /// Adds the orders to the answers of the minds, and throws up whom an iron golem hits.
    pub(super) fn after(
        ctx: &mut Ctx,
        batch: &MobBatch,
        orders: Vec<Order>,
        answers: &mut [MobAnswer],
    ) {
        for order in orders {
            if let Some(answer) = answers.iter_mut().find(|a| a.number == order.number) {
                answer.action.answer = Some(order.answer);
            }
        }
        for answer in answers {
            let (Some(MobAttack::Hit(_)), MobTarget::Entity(target)) =
                (&answer.action.attack, &answer.action.target)
            else {
                continue;
            };
            let golem = batch.mobs.iter().find(|m| m.number == answer.number);
            let Some(golem) = golem.filter(|m| m.kind == IRON) else {
                continue;
            };
            let player = batch.players.iter().find(|p| p.id == *target);
            let at = player.map(|p| p.feet).or_else(|| {
                let mob = golem.near.iter().find(|m| m.id == *target);
                mob.map(|m| m.feet)
            });
            let Some(at) = at else {
                continue;
            };
            let [dx, dz] = [at[0] - golem.feet[0], at[2] - golem.feet[2]];
            let long = dx.abs().max(dz.abs()).max(0.001);
            let away = Vec3::new(0.4 * dx / long, 0.5, 0.4 * dz / long);
            let done = ctx.push_any(&uuid(*target), away);
            warn(ctx, done);
        }
    }
}
