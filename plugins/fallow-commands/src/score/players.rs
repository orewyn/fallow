//! `/scoreboard players`: what the commands ask.

use alloc::collections::BTreeSet;
use alloc::format;

use orewyn::prelude::*;

use super::ScoreStore;
use super::picked::{Picked, ScoreOp};
use crate::common::Said;

/// The one of `targets` that a command for one holder means.
fn one(targets: &[Picked]) -> Result<&Picked, Error> {
    match targets {
        [only] => Ok(only),
        [] => Err(Error::new("No relevant score holders could be found")),
        _ => Err(Error::new(
            "Only one entity is allowed, but the provided selector allows more than one",
        )),
    }
}

impl ScoreStore {
    /// Every holder that has a score, which `*` means.
    ///
    /// # Errors
    ///
    /// When a permission is missing.
    pub fn tracked(&mut self, ctx: &mut Ctx) -> Result<Vec<Picked>, Error> {
        let mut scores = BTreeSet::new();
        for name in self.listed(ctx)?.into_keys() {
            let held = ctx.scores(&name)?.into_iter();
            scores.extend(held.map(|(holder, _)| (holder, name.clone())));
        }
        for ((objective, holder), score) in &self.written(ctx).scores {
            let key = (holder.clone(), objective.clone());
            if score.is_some() {
                scores.insert(key);
            } else {
                scores.remove(&key);
            }
        }
        // A holder has a score in several objectives and is named once.
        let holders: BTreeSet<_> = scores.into_iter().map(|(holder, _)| holder).collect();
        Ok(holders.iter().map(|h| Picked::named(h)).collect())
    }

    /// `list` without a target.
    ///
    /// # Errors
    ///
    /// When a permission is missing.
    pub fn list_holders(&mut self, ctx: &mut Ctx) -> Result<Said, Error> {
        let holders = self.tracked(ctx)?;
        let count = holders.len();
        if count == 0 {
            return Ok(Said::new(text!("There are no tracked entities"), 0));
        }
        let names: Vec<_> = holders.iter().map(|h| h.called.as_str()).collect();
        let names = names.join(", ");
        let said = text!("There are {count} tracked entity/entities: {names}");
        Ok(Said::new(said, count))
    }

    /// Does `op` for `targets`, and with `sources` for an operation.
    ///
    /// # Errors
    ///
    /// Vanilla's refusals, such as an unknown or read-only objective.
    pub fn players(
        &mut self,
        ctx: &mut Ctx,
        op: &ScoreOp,
        targets: &[Picked],
        sources: &[Picked],
    ) -> Result<Said, Error> {
        if targets.is_empty() {
            return Err(Error::new("No relevant score holders could be found"));
        }
        match op {
            ScoreOp::List => self.list_of(ctx, one(targets)?),
            ScoreOp::Get(objective) => self.get(ctx, one(targets)?, objective),
            ScoreOp::Set(objective, value) => self.set_all(ctx, targets, objective, *value),
            ScoreOp::Add(objective, by) => self.add_all(ctx, targets, objective, *by, false),
            ScoreOp::Remove(objective, by) => self.add_all(ctx, targets, objective, *by, true),
            ScoreOp::Reset(objective) => self.reset(ctx, targets, objective.as_deref()),
            ScoreOp::Enable(objective) => self.enable(ctx, targets, objective),
            ScoreOp::Operation(into, operation, from) => {
                self.operate(ctx, (targets, into), *operation, (sources, from))
            }
        }
    }

    fn list_of(&mut self, ctx: &mut Ctx, target: &Picked) -> Result<Said, Error> {
        let mut scores = Vec::new();
        for (name, objective) in self.listed(ctx)? {
            if let Some(score) = self.score(ctx, &target.holder, &name)? {
                scores.push((objective, score.value));
            }
        }
        let called = &target.called;
        let count = scores.len();
        if count == 0 {
            return Ok(Said::new(text!("{called} has no scores to show"), 0));
        }
        let mut said = text!("{called} has {count} score(s):");
        for (objective, value) in scores {
            said = said
                .then(text!("\n"))
                .then(objective.shown())
                .then(text!(": {value}"));
        }
        Ok(Said::new(said, count))
    }

    fn get(&mut self, ctx: &mut Ctx, target: &Picked, objective: &str) -> Result<Said, Error> {
        let shown = self.objective(ctx, objective)?.shown();
        let called = &target.called;
        let Some(score) = self.score(ctx, &target.holder, objective)? else {
            return Err(Error::from(format!(
                "Can't get value of {objective} for {called}; none is set"
            )));
        };
        let value = score.value;
        let said = text!("{called} has {value} ").then(shown);
        Ok(Said {
            said,
            result: value,
        })
    }
}
