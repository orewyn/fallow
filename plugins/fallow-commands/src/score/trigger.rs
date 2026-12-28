//! `/trigger`.

use orewyn::prelude::*;
use orewyn::scoreboard::Score;

use super::ScoreStore;
use crate::common::Said;

impl ScoreStore {
    /// `trigger <objective> [add|set <value>]` by the player `holder`: `add` is `None` for
    /// the command without a value, which adds 1.
    ///
    /// # Errors
    ///
    /// When there is no such objective, it is no trigger, or it is not enabled for the
    /// player.
    pub fn trigger(
        &mut self,
        ctx: &mut Ctx,
        holder: &str,
        objective: &str,
        change: Option<(bool, i32)>,
    ) -> Result<Said, Error> {
        let listed = self.objective(ctx, objective)?;
        if !listed.trigger {
            return Err(Error::new(
                "You can only trigger objectives that are 'trigger' type",
            ));
        }
        let score = self.score(ctx, holder, objective)?;
        let Some(score) = score.filter(|s| s.enabled) else {
            return Err(Error::new("You cannot trigger this objective yet"));
        };
        let (add, amount) = change.unwrap_or((true, 1));
        let value = if add {
            ctx.take_trigger_add(holder, objective, amount)?;
            score.value.wrapping_add(amount)
        } else {
            ctx.take_trigger_set(holder, objective, amount)?;
            amount
        };
        let used = Score {
            value,
            enabled: false,
        };
        self.note(ctx, holder, objective, Some(used));
        let done = text!("Triggered ").then(listed.shown());
        let said = match change {
            None => done,
            Some((true, _)) => done.then(text!(" (added {amount} to value)")),
            Some((false, _)) => done.then(text!(" (set value to {amount})")),
        };
        Ok(Said {
            said,
            result: value,
        })
    }

    /// The triggers that `holder` can use now, which the client completes.
    ///
    /// # Errors
    ///
    /// When a permission is missing.
    pub fn triggers(&mut self, ctx: &mut Ctx, holder: &str) -> Result<Vec<String>, Error> {
        let mut usable = Vec::new();
        for (name, objective) in self.listed(ctx)? {
            let score = self.score(ctx, holder, &name)?;
            if objective.trigger && score.is_some_and(|s| s.enabled) {
                usable.push(name);
            }
        }
        Ok(usable)
    }
}
