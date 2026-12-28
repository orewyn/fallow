//! Who sleeps, and the night that is skipped when enough do.

use alloc::collections::BTreeMap;

use orewyn::chunks::sleep::Sleepers;
use orewyn::prelude::*;

use super::{Sleep, beds, report, say, say_with};

impl Sleep {
    /// One tick: counts the sleepers of each world, wakes them by day and skips the night.
    pub fn tick(&mut self, ctx: &mut Ctx) {
        let mut worlds: BTreeMap<String, Vec<PlayerHandle>> = BTreeMap::new();
        for (&player, world) in &self.players {
            worlds.entry(world.clone()).or_default().push(player);
        }
        for (world, players) in worlds {
            let done = self.night(ctx, &world, &players);
            report(ctx, done);
        }
    }

    fn night(&mut self, ctx: &mut Ctx, world: &str, players: &[PlayerHandle]) -> Result<(), Error> {
        let now = ctx.tick();
        let mut count = Sleepers::default();
        let mut sleepers = Vec::new();
        for &player in players {
            let slept = if ctx.bed(player)?.is_some() {
                sleepers.push(player);
                let since = *self.since.entry(player).or_insert(now);
                Some(u32::try_from(now.saturating_sub(since)).unwrap_or(u32::MAX))
            } else {
                self.since.remove(&player);
                None
            };
            let spectator = ctx.game_mode(player)? == GameMode::Spectator;
            count.count(spectator, slept);
        }
        if sleepers.is_empty() && !self.told.contains_key(world) {
            return Ok(());
        }
        let handle = ctx.world(world)?;
        if !beds::dark(ctx, handle)? {
            self.told.remove(world);
            return wake(ctx, &sleepers);
        }
        let percentage = ctx.game_rule(handle, "players_sleeping_percentage")?;
        let percentage: i32 = percentage.parse().unwrap_or(100);
        let needed = count.needed(percentage);
        self.announce(ctx, world, players, (&count, needed, percentage));
        if count.sleeping < needed || count.deep < needed {
            return Ok(());
        }
        if ctx.game_rule(handle, "advance_weather")? == "true" {
            // Ends rain and thunder as vanilla does, and keeps the time of `/weather clear`.
            let mut timers = ctx.weather_timers(handle)?;
            timers.reset();
            ctx.set_world_weather_timers(handle, timers)?;
        }
        if ctx.game_rule(handle, "advance_time")? == "true" {
            let morning = (ctx.world_time(handle)? / 24_000 + 1) * 24_000;
            ctx.set_world_time(handle, morning)?;
        }
        self.told.remove(world);
        wake(ctx, &sleepers)
    }

    fn announce(
        &mut self,
        ctx: &mut Ctx,
        world: &str,
        players: &[PlayerHandle],
        (count, needed, percentage): (&Sleepers, u32, i32),
    ) {
        let seen = (count.active, count.sleeping);
        let before = self.told.get(world).copied();
        if count.sleeping == 0 {
            self.told.remove(world);
        } else {
            self.told.insert(world.to_string(), seen);
        }
        let moved = before.is_some_and(|b| b != seen) || (before.is_none() && count.sleeping > 0);
        if percentage > 100 || !moved {
            return;
        }
        for &player in players {
            if count.sleeping >= needed {
                say(ctx, player, "sleep.skipping_night");
            } else {
                let numbers = [count.sleeping, needed];
                say_with(ctx, player, "sleep.players_sleeping", &numbers);
            }
        }
    }
}

fn wake(ctx: &mut Ctx, sleepers: &[PlayerHandle]) -> Result<(), Error> {
    for &player in sleepers {
        ctx.wake(player)?;
    }
    Ok(())
}
