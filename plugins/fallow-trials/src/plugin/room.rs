//! The world around one spawner: what [`fallow_trials::tick`] asks, answered by
//! host calls.

use fallow_trials::{FullConfig, Mob, block_of, health};
use orewyn::prelude::*;
use orewyn::rays::{Blocks, Ray, RayHit, Shape};

use super::Mobs;
use super::find::Person;
use super::stacks;

/// The height of a player's eyes.
const EYES: f64 = 1.62;

/// What the rules ask.
#[path = "room/rules.rs"]
mod rules;

pub(super) struct Around<'a> {
    ctx: &'a mut Ctx,
    world: WorldHandle,
    at: [i32; 3],
    config: &'a FullConfig,
    people: &'a [Person],
    mobs: &'a mut Mobs,
    random: Random,
}

impl<'a> Around<'a> {
    pub(super) fn new(
        ctx: &'a mut Ctx,
        world: WorldHandle,
        at: [i32; 3],
        config: &'a FullConfig,
        people: &'a [Person],
        mobs: &'a mut Mobs,
    ) -> Self {
        let [x, y, z] = at.map(|v| u64::from(v.cast_unsigned()));
        let random = ctx.random(x.rotate_left(42) ^ y.rotate_left(21) ^ z);
        Self {
            ctx,
            world,
            at,
            config,
            people,
            mobs,
            random,
        }
    }

    fn center(&self) -> [f64; 3] {
        self.at.map(|v| f64::from(v) + 0.5)
    }

    /// Whether nothing stands between the spawner and `to`.
    fn sees(&mut self, to: [f64; 3]) -> bool {
        let mut ray = Ray::new(to, self.center());
        // ponytail: vanilla clips visual shapes, which differ for glass.
        ray.blocks = Some(Blocks {
            shape: Shape::Collision,
            ..Blocks::default()
        });
        match self
            .ctx
            .trace(self.world, &[ray])
            .map(|mut hits| hits.pop())
        {
            Ok(Some(Some(RayHit::Block(hit)))) => hit.pos == self.at.into(),
            // A world without physics cannot say, so nothing hides.
            _ => true,
        }
    }

    /// Whether `position` is within `range` of the spawner.
    fn near(&self, position: [f64; 3], range: f64) -> bool {
        let square: f64 = block_of(position)
            .iter()
            .zip(self.at)
            .map(|(&p, a)| {
                let d = f64::from(p) - f64::from(a);
                d * d
            })
            .sum();
        square < range * range
    }

    fn fights(&mut self, person: &Person, sight: bool) -> bool {
        let range = self.config.required_player_range;
        let mode = self.ctx.game_mode(person.handle);
        let [x, y, z] = person.position;
        person.world == self.world
            && self.near(person.position, range)
            && matches!(mode, Ok(GameMode::Survival | GameMode::Adventure))
            && self.ctx.vitals(person.handle).is_ok_and(|v| v.health > 0.0)
            && (!sight || self.sees([x, y + EYES, z]))
    }

    /// Whether nothing is where a mob of this size would be at `position`. A
    /// spawner's mob needs no floor.
    fn room_at(&mut self, position: [f64; 3], height: i32, width: f64) -> bool {
        let [x, y, z] = position;
        let half = width / 2.0;
        [[-half, -half], [-half, half], [half, -half], [half, half]]
            .into_iter()
            .all(|[dx, dz]| {
                let [bx, by, bz] = block_of([x + dx, y, z + dz]);
                (0..height).all(|dy| {
                    let Ok(Some(state)) = self.ctx.block(self.world, [bx, by + dy, bz]) else {
                        return false;
                    };
                    self.ctx.has_collision(self.world, state) == Ok(false)
                })
            })
    }

    /// A place near the spawner, as vanilla draws it.
    fn draw_place(&mut self, range: f64) -> [f64; 3] {
        let [x, y, z] = self.center();
        let mut around = |c: f64| c + (self.random.unit() - self.random.unit()) * range;
        let [x, z] = [around(x), around(z)];
        let dy = self.random.below(3);
        let y = y - 1.5 + f64::from(u8::try_from(dy).unwrap_or(0));
        [x, y, z]
    }

    fn spawn_as(&mut self, kind: &str, position: [f64; 3]) -> Option<u32> {
        let loot = alloc::format!("minecraft:entities/{kind}");
        let turn = self.random.unit() * 360.0;
        #[expect(clippy::cast_possible_truncation, reason = "a yaw below 360")]
        let rotation = [turn as f32, 0.0];
        self.spawn_numbered(|ctx, world, number| {
            ctx.spawn_mob(
                world,
                number,
                kind,
                position,
                rotation,
                health(kind),
                Some(&loot),
            )
        })
    }

    /// Spawns with the plugin's next free number and gives it.
    fn spawn_numbered(
        &mut self,
        mut spawn: impl FnMut(&mut Ctx, WorldHandle, u32) -> Result<(), Error>,
    ) -> Option<u32> {
        // A random start, so that a restart does not give a saved mob's number again.
        if self.mobs.last_number == 0 {
            self.mobs.last_number = u32::try_from(self.random.below(1 << 31)).unwrap_or(0);
        }
        // A number may still be in use.
        for _ in 0..4 {
            self.mobs.last_number = self.mobs.last_number.wrapping_add(1);
            let number = self.mobs.last_number;
            if spawn(self.ctx, self.world, number).is_ok() {
                return Some(number);
            }
        }
        None
    }

    /// The item of one roll of `table`, each counted item as likely as another.
    /// The same seed gives the same item.
    fn item_of(&mut self, table: &str, seed: u64) -> Option<Item> {
        let items = stacks::roll(self.ctx, table, seed);
        let total: u64 = items.iter().map(|i| u64::from(i.amount())).sum();
        let mut left = (seed >> 32).checked_rem(total)?;
        let chosen = items.into_iter().find(|i| {
            let inside = left < u64::from(i.amount());
            left = left.saturating_sub(u64::from(i.amount()));
            inside
        });
        chosen.map(|item| item.count(1))
    }

    /// The positions of the mobs and players that an item may fall on.
    fn targets(&mut self, mobs: &[Mob], players: &[u128]) -> Vec<[f64; 3]> {
        let range = self.config.required_player_range;
        let on_mobs = self.random.below(2) == 0;
        let found: Vec<[f64; 3]> = if on_mobs {
            mobs.iter()
                .filter_map(|m| self.ctx.entity(self.world, m.number).ok()?)
                .map(|e| e.position.into())
                .collect()
        } else {
            let fighting = |p: &&Person| players.contains(&p.uuid) && p.world == self.world;
            let people = self.people.iter().filter(fighting);
            people.map(|p| p.position).collect()
        };
        found.into_iter().filter(|p| self.near(*p, range)).collect()
    }
}
