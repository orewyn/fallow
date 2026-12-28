//! The scores that the game changes: statistics, deaths and health.

use alloc::collections::BTreeMap;

use orewyn::prelude::*;

use super::ScoreStore;
use super::criteria::Criterion;

/// What a tick last read of the statistics that raise no event, by player and objective.
#[derive(Debug, Default)]
pub struct Counted(BTreeMap<(String, String), i32>);

impl ScoreStore {
    /// The objectives that count something that `wanted` accepts.
    fn counting(
        &mut self,
        ctx: &mut Ctx,
        wanted: impl Fn(&Criterion) -> bool,
    ) -> Result<Vec<(String, Criterion)>, Error> {
        let meta = self.meta(ctx);
        let found: Vec<_> = meta
            .iter()
            .filter_map(|(name, m)| {
                let criterion = Criterion::parse(&m.criterion).ok()?;
                wanted(&criterion).then(|| (name.clone(), criterion))
            })
            .collect();
        if found.is_empty() {
            return Ok(found);
        }
        // An objective that something else removed counts no more.
        let listed = self.listed(ctx)?;
        Ok(found
            .into_iter()
            .filter(|(name, _)| listed.contains_key(name))
            .collect())
    }

    /// Counts a change of a statistic.
    ///
    /// # Errors
    ///
    /// When the player left or a permission is missing.
    pub fn count_statistic(
        &mut self,
        ctx: &mut Ctx,
        change: &StatisticChange,
    ) -> Result<(), Error> {
        let counts = |c: &Criterion| matches!(c, Criterion::Statistic(kind, key) if *kind == change.kind && *key == change.key);
        let found = self.counting(ctx, counts)?;
        if found.is_empty() {
            return Ok(());
        }
        let holder = ctx.player_name(change.player)?;
        for (objective, _) in found {
            self.add(ctx, &holder, &objective, change.amount)?;
        }
        Ok(())
    }

    /// Counts a death.
    ///
    /// # Errors
    ///
    /// As [`Self::count_statistic`].
    pub fn count_death(&mut self, ctx: &mut Ctx, player: PlayerHandle) -> Result<(), Error> {
        let found = self.counting(ctx, |c| *c == Criterion::Deaths)?;
        if found.is_empty() {
            return Ok(());
        }
        let holder = ctx.player_name(player)?;
        for (objective, _) in found {
            self.add(ctx, &holder, &objective, 1)?;
        }
        Ok(())
    }

    /// Writes the health of every player who is online, and counts the distances and times
    /// since the last tick. Call it each tick.
    ///
    /// # Errors
    ///
    /// As [`Self::count_statistic`].
    pub fn count_tick(&mut self, ctx: &mut Ctx, counted: &mut Counted) -> Result<(), Error> {
        let found = self.counting(ctx, |c| *c == Criterion::Health || c.polled())?;
        if found.is_empty() {
            counted.0.clear();
            return Ok(());
        }
        for player in ctx.online_players()? {
            let holder = ctx.player_name(player)?;
            for (objective, criterion) in &found {
                match criterion {
                    Criterion::Statistic(kind, key) => {
                        let now = ctx.statistic(player, *kind, key)?;
                        let seen = (holder.clone(), objective.clone());
                        self.counted(ctx, counted, seen, now)?;
                    }
                    _ => self.health(ctx, player, &holder, objective)?,
                }
            }
        }
        Ok(())
    }

    /// Adds what a statistic grew by since it was last seen. One that fell was reset, which
    /// sets the score as vanilla does.
    fn counted(
        &mut self,
        ctx: &mut Ctx,
        counted: &mut Counted,
        seen: (String, String),
        now: i32,
    ) -> Result<(), Error> {
        let (holder, objective) = seen.clone();
        match counted.0.insert(seen, now) {
            Some(before) if now > before => {
                self.add(ctx, &holder, &objective, now - before)?;
            }
            Some(before) if now < before => {
                self.set(ctx, &holder, &objective, now)?;
            }
            _ => {}
        }
        Ok(())
    }

    #[allow(
        clippy::cast_possible_truncation,
        reason = "health is at most 1024 and more than the score holds saturates"
    )]
    fn health(
        &mut self,
        ctx: &mut Ctx,
        player: PlayerHandle,
        holder: &str,
        objective: &str,
    ) -> Result<(), Error> {
        let vitals = ctx.vitals(player)?;
        let health = libm::ceilf(vitals.health + vitals.absorption) as i32;
        if self.score(ctx, holder, objective)?.map(|s| s.value) != Some(health) {
            self.set(ctx, holder, objective, health)?;
        }
        Ok(())
    }
}
