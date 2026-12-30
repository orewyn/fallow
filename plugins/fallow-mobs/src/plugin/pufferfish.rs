//! What a player hears of pufferfish. `think` plays no sound, so a timer plays what the answers
//! of the minds say.

use alloc::collections::BTreeMap;

use orewyn::chunks::mobs::{MobAnswer, MobBatch};
use orewyn::chunks::tag::Tag;
use orewyn::prelude::*;
use orewyn::world::host::types::handles::WorldHandle as Handle;

/// The most sounds that wait for the timer.
const MOST: usize = 64;

#[derive(Default)]
pub(crate) struct Puffs {
    /// How puffed up each was told to be, by the instance's number.
    states: BTreeMap<u64, i32>,
    queued: Vec<(Handle, Vec3, &'static str)>,
}

impl Puffs {
    /// Takes note of what the pufferfish of `batch` do in `answers`.
    pub(crate) fn note(&mut self, world: Handle, batch: &MobBatch, answers: &[MobAnswer]) {
        for answer in answers {
            let Some(mob) = batch.mobs.iter().find(|m| m.number == answer.number) else {
                continue;
            };
            if mob.kind != "pufferfish" {
                continue;
            }
            let Vec3 { x, y, z } = mob.feet;
            let at = Vec3 { x, y, z };
            let state = match answer.action.looks.values().get("puff_state") {
                Some(&Tag::Int(state)) => Some(state),
                _ => None,
            };
            if let Some(state) = state {
                let was = self.states.insert(mob.number, state).unwrap_or(0);
                if state != was {
                    let name = if state > was {
                        "entity.puffer_fish.blow_up"
                    } else {
                        "entity.puffer_fish.blow_out"
                    };
                    self.queue(world, at, name);
                }
            }
            if answer.action.attack.is_some() {
                self.queue(world, at, "entity.puffer_fish.sting");
            }
        }
    }

    fn queue(&mut self, world: Handle, at: Vec3, name: &'static str) {
        if self.queued.len() < MOST {
            self.queued.push((world, at, name));
        }
    }

    /// Plays what waits to the players near.
    pub(crate) fn play(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        if self.queued.is_empty() {
            return Ok(());
        }
        // Only a world with a player in it has someone to hear.
        let players: Vec<PlayerHandle> = ctx
            .query("players")
            .map(|q| q.players().collect())
            .unwrap_or_default();
        let worlds: Vec<WorldHandle> = players
            .into_iter()
            .filter_map(|player| ctx.world_of(player).ok())
            .collect();
        for (world, at, name) in core::mem::take(&mut self.queued) {
            let found = worlds.iter().find(|w| {
                let w = w.to_wit();
                (w.slot, w.generation) == (world.slot, world.generation)
            });
            if let Some(&world) = found {
                let sound = Sound::new(name).category(SoundCategory::Neutral);
                fallow_nearby::hear(ctx, world, at, &sound)?;
            }
        }
        Ok(())
    }
}
