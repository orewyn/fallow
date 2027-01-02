//! The hunger of the players that one plugin looks after.

use alloc::collections::BTreeMap;

use orewyn::prelude::*;

use crate::chorus::{self, Jump};
use crate::omen;
use crate::{FoodData, FoodEffect, Living, food, peaceful_regeneration, stew};

/// What Orewyn does not keep for a plugin.
#[derive(Debug, Default)]
struct Player {
    world: String,
    exhaustion: f32,
    timer: u32,
    age: u64,
    /// Food points and saturation modifier of what it ate since the last tick.
    meals: Vec<(u32, f32)>,
    /// The teleport of a chorus fruit that has not happened yet.
    jump: Option<Jump>,
}

/// The hunger of every player of one plugin. Orewyn keeps health, food and saturation;
/// this keeps the rest, in memory.
#[derive(Debug, Default)]
pub struct Hunger {
    players: BTreeMap<PlayerHandle, Player>,
    /// Meals with an effect so far, so that each one rolls its own chance.
    rolled: u64,
}

impl Hunger {
    /// The player is in `world`. Call it when a player enters a world, and from the other
    /// events of a player, so that one is known after a reload.
    pub fn entered(&mut self, player: PlayerHandle, world: &str) {
        let known = self.players.entry(player).or_default();
        if known.world != world {
            known.world = String::from(world);
        }
    }

    /// The player left the instance.
    pub fn left(&mut self, player: PlayerHandle) {
        self.players.remove(&player);
    }

    /// What `orewyn:player/exertion` says the player spent.
    pub fn exertion(&mut self, world: &str, event: &PlayerExertion) {
        self.entered(event.player, world);
        if let Some(player) = self.players.get_mut(&event.player) {
            player.exhaustion = (player.exhaustion + event.total()).min(40.0);
        }
    }

    /// What `orewyn:player/consume-item` says the player finished. It feeds in the next
    /// [`Hunger::tick`].
    pub fn consumed(&mut self, world: &str, event: &PlayerConsumeItem) {
        self.entered(event.player, world);
        if let (Some(player), Some(meal)) = (self.players.get_mut(&event.player), food(&event.item))
        {
            player
                .meals
                .push((meal.nutrition, meal.saturation_modifier));
            let saturation = stew::saturation(&event.stack);
            if saturation > 0 {
                player.meals.push((saturation, 1.0));
            }
        }
    }

    /// Gives, takes or clears the effects, or teleports, as what `orewyn:player/consume-item`
    /// says the player finished, also what a suspicious stew holds and an ominous bottle. The
    /// manifest claims those items in `[plugin.items]`.
    ///
    /// # Errors
    ///
    /// The handle is stale, or a permission is missing: `host:players/change`, and for the
    /// bottle also `host:players/read`, `host:worlds/read` and `host:display/write`.
    pub fn effects(&mut self, ctx: &mut Ctx, event: &PlayerConsumeItem) -> Result<(), Error> {
        if event.item == omen::BOTTLE {
            return omen::drink(ctx, event.player, &event.stack);
        }
        for (effect, ticks) in stew::effects(&event.stack) {
            ctx.add_effect(event.player, effect, 0, ticks, true)?;
        }
        let Some(effect) = food(&event.item).and_then(|food| food.effect) else {
            return Ok(());
        };
        self.rolled += 1;
        #[expect(clippy::cast_possible_truncation, reason = "a number in 0..1")]
        let roll = ctx.random(self.rolled).unit() as f32;
        let FoodEffect::Teleport(diameter) = effect else {
            return effect.apply(ctx, event.player, roll);
        };
        let jump = chorus::scatter(ctx, event.player, diameter, self.rolled)?;
        if let Some(player) = self.players.get_mut(&event.player) {
            player.jump = jump;
        }
        Ok(())
    }

    /// What `orewyn:player/teleport` says of a teleport that no plugin cancelled: a chorus
    /// fruit's is heard and seen.
    ///
    /// # Errors
    ///
    /// `host:display/write` or `host:blocks/write` is missing.
    pub fn teleported(&mut self, ctx: &mut Ctx, event: &PlayerTeleport) -> Result<(), Error> {
        let jump = self
            .players
            .get_mut(&event.player)
            .and_then(|player| player.jump.take_if(|jump| jump.happened(event)));
        jump.map_or(Ok(()), |jump| jump.show(ctx))
    }

    /// One tick: every player eats, spends, heals and starves.
    ///
    /// # Errors
    ///
    /// A permission is missing: `host:players/state`, `host:players/change`,
    /// `host:worlds/read` or `host:clients/read`.
    pub fn tick(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        for (&handle, player) in &mut self.players {
            // A stale handle: the player leaves in this tick.
            let Ok(vitals) = ctx.vitals(handle) else {
                continue;
            };
            if vitals.health <= 0.0 {
                // One who is dead comes back fed.
                (player.exhaustion, player.timer) = (0.0, 0);
                player.meals.clear();
                continue;
            }
            let world = ctx.world(&player.world)?;
            let difficulty = ctx.difficulty(world)?;
            let regenerates = ctx.game_rule(world, "natural_health_regeneration")? == "true";
            let mut data = FoodData {
                food: vitals.food,
                saturation: vitals.saturation,
                exhaustion: player.exhaustion,
                timer: player.timer,
            };
            for (nutrition, saturation_modifier) in player.meals.drain(..) {
                data.eat(nutrition, saturation_modifier);
            }
            let mut living = Living {
                health: vitals.health,
                max_health: vitals.max_health,
            };
            player.age += 1;
            if difficulty == Difficulty::Peaceful {
                peaceful_regeneration(&mut data, &mut living, player.age, regenerates);
            }
            let starve = data.tick(&mut living, difficulty, regenerates);
            (player.exhaustion, player.timer) = (data.exhaustion, data.timer);
            if data.food != vitals.food {
                ctx.set_food(handle, data.food)?;
            }
            if data.saturation.to_bits() != vitals.saturation.to_bits() {
                ctx.set_saturation(handle, data.saturation)?;
            }
            if living.health.to_bits() != vitals.health.to_bits() {
                ctx.set_health(handle, living.health)?;
            }
            if let Some(starve) = starve {
                let mode = ctx.game_mode(handle)?;
                if !matches!(mode, GameMode::Creative | GameMode::Spectator) {
                    ctx.damage_player(handle, "starve", starve.0)?;
                }
            }
        }
        Ok(())
    }
}
