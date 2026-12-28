//! The `players` commands that change scores: `set`, `add`, `remove`, `reset`,
//! `enable` and `operation`.

use alloc::format;

use orewyn::prelude::*;
use orewyn::scoreboard::Score;

use super::ScoreStore;
use super::picked::{Operation, Picked};
use crate::common::{Said, unchanged};

impl ScoreStore {
    /// The objective, unless the game alone writes it.
    fn writable(&mut self, ctx: &mut Ctx, objective: &str) -> Result<Text, Error> {
        let shown = self.objective(ctx, objective)?.shown();
        if self.criterion(ctx, objective).read_only() {
            return Err(Error::from(format!(
                "Scoreboard objective '{objective}' is read-only"
            )));
        }
        Ok(shown)
    }

    pub(super) fn set_all(
        &mut self,
        ctx: &mut Ctx,
        targets: &[Picked],
        objective: &str,
        value: i32,
    ) -> Result<Said, Error> {
        let shown = self.writable(ctx, objective)?;
        for target in targets {
            self.set(ctx, &target.holder, objective, value)?;
        }
        let count = targets.len();
        let said = if let [only] = targets {
            let called = &only.called;
            text!("Set ")
                .then(shown)
                .then(text!(" for {called} to {value}"))
        } else {
            text!("Set ")
                .then(shown)
                .then(text!(" for {count} entities to {value}"))
        };
        let result = value.wrapping_mul(i32::try_from(count).unwrap_or(i32::MAX));
        Ok(Said { said, result })
    }

    pub(super) fn add_all(
        &mut self,
        ctx: &mut Ctx,
        targets: &[Picked],
        objective: &str,
        by: i32,
        remove: bool,
    ) -> Result<Said, Error> {
        let shown = self.writable(ctx, objective)?;
        let amount = if remove { by.wrapping_neg() } else { by };
        let mut sum = 0_i32;
        let mut now = 0;
        for target in targets {
            now = self.add(ctx, &target.holder, objective, amount)?;
            sum = sum.wrapping_add(now);
        }
        let (verb, to) = if remove {
            ("Removed", "from")
        } else {
            ("Added", "to")
        };
        let said = text!("{verb} {by} {to} ").then(shown);
        let said = if let [only] = targets {
            let called = &only.called;
            said.then(text!(" for {called} (now {now})"))
        } else {
            let count = targets.len();
            said.then(text!(" for {count} entities"))
        };
        Ok(Said { said, result: sum })
    }

    pub(super) fn reset(
        &mut self,
        ctx: &mut Ctx,
        targets: &[Picked],
        objective: Option<&str>,
    ) -> Result<Said, Error> {
        let names: Vec<String> = match objective {
            Some(name) => Vec::from([String::from(name)]),
            None => self.listed(ctx)?.into_keys().collect(),
        };
        let shown = match objective {
            Some(name) => Some(self.objective(ctx, name)?.shown()),
            None => None,
        };
        for target in targets {
            match objective {
                Some(name) => ctx.remove_score(&target.holder, name)?,
                None => ctx.remove_scores(&target.holder)?,
            }
            for name in &names {
                self.note(ctx, &target.holder, name, None);
            }
        }
        let count = targets.len();
        let said = match shown {
            Some(shown) => text!("Reset ").then(shown).then(text!(" for ")),
            None => text!("Reset all scores for "),
        };
        let said = if let [only] = targets {
            let called = &only.called;
            said.then(text!("{called}"))
        } else {
            said.then(text!("{count} entities"))
        };
        Ok(Said::new(said, count))
    }

    pub(super) fn enable(
        &mut self,
        ctx: &mut Ctx,
        targets: &[Picked],
        objective: &str,
    ) -> Result<Said, Error> {
        let listed = self.objective(ctx, objective)?;
        if !listed.trigger {
            return Err(Error::new("Enable only works on trigger-objectives"));
        }
        let mut enabled = 0;
        for target in targets {
            let old = self.score(ctx, &target.holder, objective)?;
            if old.is_some_and(|s| s.enabled) {
                continue;
            }
            ctx.set_trigger(&target.holder, objective, true)?;
            let value = old.map_or(0, |s| s.value);
            let score = Score {
                value,
                enabled: true,
            };
            self.note(ctx, &target.holder, objective, Some(score));
            enabled += 1;
        }
        if enabled == 0 {
            return Err(unchanged("That trigger is already enabled"));
        }
        let said = text!("Enabled trigger ")
            .then(listed.shown())
            .then(text!(" for "));
        let said = if let [only] = targets {
            let called = &only.called;
            said.then(text!("{called}"))
        } else {
            let count = targets.len();
            said.then(text!("{count} entities"))
        };
        Ok(Said::new(said, enabled))
    }

    pub(super) fn operate(
        &mut self,
        ctx: &mut Ctx,
        (targets, into): (&[Picked], &str),
        operation: Operation,
        (sources, from): (&[Picked], &str),
    ) -> Result<Said, Error> {
        let shown = self.writable(ctx, into)?;
        if operation == Operation::Swap {
            self.writable(ctx, from)?;
        } else {
            self.objective(ctx, from)?;
        }
        if sources.is_empty() {
            return Err(Error::new("No relevant score holders could be found"));
        }
        let mut sum = 0_i32;
        let mut now = 0;
        for target in targets {
            now = self
                .score(ctx, &target.holder, into)?
                .map_or(0, |s| s.value);
            for source in sources {
                let other = self
                    .score(ctx, &source.holder, from)?
                    .map_or(0, |s| s.value);
                let next = operation.apply(now, other)?;
                if operation == Operation::Swap {
                    self.set(ctx, &source.holder, from, now)?;
                }
                now = self.set(ctx, &target.holder, into, next)?;
            }
            sum = sum.wrapping_add(now);
        }
        let said = if let [only] = targets {
            let called = &only.called;
            text!("Set ")
                .then(shown)
                .then(text!(" for {called} to {now}"))
        } else {
            let count = targets.len();
            text!("Updated ")
                .then(shown)
                .then(text!(" for {count} entities"))
        };
        Ok(Said { said, result: sum })
    }
}
