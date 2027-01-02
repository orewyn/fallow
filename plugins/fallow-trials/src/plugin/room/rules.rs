//! The answers to [`fallow_trials::Room`].

use fallow_trials::{Config, Cue, Falling, Hover, Mob, Offer, Room, block_of, height, width};
use orewyn::entities::EntityData;
use orewyn::prelude::*;

use super::super::stacks;
/// The level event of an item that leaves an ominous item spawner.
const SPAWNED_ITEM: i32 = 3021;
use super::Around;

/// The ticks of Trial Omen for each level of Bad Omen.
const TRIAL_OMEN_PER_LEVEL: i32 = 18_000;
/// How far a mob may go before the fight counts it as gone.
const TRACKED: f64 = 47.0;

impl Room for Around<'_> {
    fn now(&self) -> u64 {
        self.ctx.game_time(self.world).unwrap_or(0)
    }

    fn allowed(&mut self) -> bool {
        let rule = |name| {
            let value = self.ctx.game_rule(self.world, name);
            value.map_or(true, |v: String| v != "false")
        };
        let peaceful = matches!(self.ctx.difficulty(self.world), Ok(Difficulty::Peaceful));
        !peaceful && rule("spawner_blocks_work") && rule("spawn_mobs")
    }

    fn looks(&self) -> bool {
        let [x, y, z] = self.at.map(|v| u64::from(v.cast_unsigned()));
        let offset = x.wrapping_add(y).wrapping_add(z);
        self.now().wrapping_add(offset).is_multiple_of(20)
    }

    fn players(&mut self, sight: bool) -> Vec<u128> {
        let people = self.people;
        people
            .iter()
            .filter(|p| self.fights(p, sight))
            .map(|p| p.uuid)
            .collect()
    }

    fn take_omen(&mut self, players: &[u128]) -> bool {
        let mut bad = None;
        for person in self.people.iter().filter(|p| players.contains(&p.uuid)) {
            let effects = self.ctx.effects(person.handle).unwrap_or_default();
            if effects.iter().any(|e| e.name == "trial_omen") {
                return true;
            }
            if let Some(e) = effects.iter().find(|e| e.name == "bad_omen") {
                bad = Some((person.handle, i32::from(e.amplifier) + 1));
            }
        }
        let Some((player, level)) = bad else {
            return false;
        };
        let ticks = TRIAL_OMEN_PER_LEVEL * level;
        self.ctx.remove_effect(player, "minecraft:bad_omen").is_ok()
            && self
                .ctx
                .add_effect(player, "minecraft:trial_omen", 0, ticks, true)
                .is_ok()
    }

    fn spawn(&mut self, config: &Config, offer: Offer<'_>) -> Option<u32> {
        let kind = offer.kind;
        let position = self.draw_place(config.spawn_range);
        let middle = [position[0], position[1] + 0.5, position[2]];
        if !self.room_at(position, height(kind), width(kind)) || !self.sees(middle) {
            return None;
        }
        let number = self.spawn_as(kind, position)?;
        if let Some(table) = offer.equipment {
            let seed = self.random.next_u64();
            let gear = fallow_trials::worn(stacks::roll(self.ctx, table, seed));
            self.mobs.gear.insert(number, gear);
        }
        Some(number)
    }

    fn gone(&mut self, mob: u32) -> bool {
        match self.ctx.entity(self.world, mob) {
            Ok(Some(e)) => !self.near(e.position.into(), TRACKED),
            Ok(None) => true,
            Err(_) => false,
        }
    }

    fn discard(&mut self, mob: u32) {
        let _ = self.ctx.remove_entity(self.world, mob);
    }

    fn eject(&mut self, table: &str) {
        let [x, y, z] = self.center();
        let seed = self.random.next_u64();
        for item in stacks::roll(self.ctx, table, seed) {
            let mut drift = || (self.random.unit() - self.random.unit()) * 0.05;
            let velocity = [drift(), 0.2, drift()];
            let at = [x, y + 0.7, z];
            if let Err(e) = self.ctx.spawn_item(self.world, at, velocity, &item, 10) {
                self.ctx.warn(alloc::format!("a reward was lost: {e}"));
            }
        }
        self.sound("block.trial_spawner.eject_item");
    }

    fn hover(&mut self, table: &str, mobs: &[Mob], players: &[u128]) -> Hover {
        let targets = self.targets(mobs, players);
        if targets.is_empty() {
            return Hover::NoPlace;
        }
        let pick = self.random.below(targets.len() as u64);
        let Some(&[x, y, z]) = targets.get(usize::try_from(pick).unwrap_or(0)) else {
            return Hover::NoPlace;
        };
        let up = f64::from(u8::try_from(self.random.below(4)).unwrap_or(0));
        let at = [x, y + 4.0 + up, z];
        if !self.room_at(at, 1, 0.25) {
            return Hover::NoPlace;
        }
        let seed = self.random.next_u64();
        let Some(item) = self.item_of(table, seed) else {
            return Hover::Nothing;
        };
        let data = EntityData::new().item(item);
        let Some(number) = self.spawn_numbered(|ctx, world, number| {
            ctx.spawn_entity(world, number, "ominous_item_spawner", at, [0.0, 0.0])?;
            ctx.describe_entity(world, number, &data)
        }) else {
            return Hover::NoPlace;
        };
        Hover::Item(Falling {
            number,
            drops_at: 0,
            seed,
            at,
        })
    }

    fn fall(&mut self, table: &str, falling: &Falling) {
        let _ = self.ctx.remove_entity(self.world, falling.number);
        let Some(item) = self.item_of(table, falling.seed) else {
            return;
        };
        let down = [0.0, -0.5, 0.0];
        let shot = self
            .ctx
            .spawn_projectile(self.world, falling.at, down, &item, None);
        let at = block_of(falling.at);
        if let Err(e) =
            shot.and_then(|()| self.ctx.play_level_event(self.world, at, SPAWNED_ITEM, 1))
        {
            self.ctx
                .warn(alloc::format!("an ominous item was lost: {e}"));
        }
    }

    fn cue(&mut self, cue: Cue) {
        self.sound(match cue {
            Cue::Detect => "block.trial_spawner.detect_player",
            Cue::Ominous => "block.trial_spawner.ominous_activate",
            Cue::Spawn => "block.trial_spawner.spawn_mob",
            Cue::ItemSoon => "block.trial_spawner.about_to_spawn_item",
            Cue::Open => "block.trial_spawner.open_shutter",
            Cue::Close => "block.trial_spawner.close_shutter",
        });
    }

    fn below(&mut self, bound: u64) -> u64 {
        self.random.below(bound)
    }
}

impl Around<'_> {
    /// A sound of the spawner for every player who can hear it.
    fn sound(&mut self, name: &str) {
        let center = self.center();
        let sound = Sound::new(&alloc::format!("minecraft:{name}"));
        for person in self.people {
            if person.world == self.world && self.near(person.position, 16.0) {
                let _ = self.ctx.play_sound(person.handle, &sound, center);
            }
        }
    }
}
