//! `/scoreboard` and `/trigger`, with vanilla's messages. The scoreboard is that of the
//! instance. The store here holds no second board, only what the instance does not give
//! back: what it wrote in this tick, and what each objective counts.

mod change;
mod count;
mod criteria;
mod kept;
mod objectives;
mod picked;
mod players;
mod trigger;

use alloc::collections::BTreeMap;
use alloc::format;

use orewyn::prelude::*;
use orewyn::scoreboard::Score;

pub use count::Counted;
pub use objectives::{Modify, slot};
pub use picked::{Operation, Picked, ScoreOp};

use kept::Meta;

/// An objective as the commands see it.
#[derive(Debug, Clone)]
struct Listed {
    title: Text,
    hearts: bool,
    trigger: bool,
}

impl Listed {
    /// The name as vanilla shows it in a message: the display name in brackets.
    fn shown(&self) -> Text {
        text!("[").then(self.title.clone()).then(text!("]"))
    }
}

/// What the plugin wrote in one tick, which the instance applies after it.
#[derive(Debug, Default)]
struct Written {
    tick: u64,
    objectives: BTreeMap<String, Option<Listed>>,
    /// By objective and holder.
    scores: BTreeMap<(String, String), Option<Score>>,
    slots: BTreeMap<String, Option<String>>,
}

/// The scoreboard of the instance, as `/scoreboard` and `/trigger` read and change it.
#[derive(Debug, Default)]
pub struct ScoreStore {
    written: Written,
    /// What each objective counts, once read from the world.
    meta: Option<BTreeMap<String, Meta>>,
    /// What stands for `meta` while the world cannot be read.
    nothing: BTreeMap<String, Meta>,
}

impl ScoreStore {
    /// What this tick wrote, which starts empty in each new tick.
    fn written(&mut self, ctx: &Ctx) -> &mut Written {
        let tick = ctx.tick();
        if self.written.tick != tick {
            self.written = Written {
                tick,
                ..Written::default()
            };
        }
        &mut self.written
    }

    fn listed(&mut self, ctx: &mut Ctx) -> Result<BTreeMap<String, Listed>, Error> {
        let mut listed = BTreeMap::new();
        for info in ctx.objectives()? {
            let title = self.title(ctx, &info.name, &info.title);
            let (hearts, trigger) = (info.hearts, info.trigger);
            let found = Listed {
                title,
                hearts,
                trigger,
            };
            listed.insert(info.name, found);
        }
        for (name, written) in &self.written(ctx).objectives {
            match written {
                Some(objective) => listed.insert(name.clone(), objective.clone()),
                None => listed.remove(name),
            };
        }
        Ok(listed)
    }

    fn objective(&mut self, ctx: &mut Ctx, name: &str) -> Result<Listed, Error> {
        self.listed(ctx)?
            .remove(name)
            .ok_or_else(|| Error::from(format!("Unknown scoreboard objective '{name}'")))
    }

    /// The score of a holder, with what this tick wrote.
    fn score(&mut self, ctx: &Ctx, holder: &str, objective: &str) -> Result<Option<Score>, Error> {
        let key = (String::from(objective), String::from(holder));
        match self.written(ctx).scores.get(&key) {
            Some(written) => Ok(*written),
            None => ctx.score(holder, objective),
        }
    }

    fn note(&mut self, ctx: &Ctx, holder: &str, objective: &str, score: Option<Score>) {
        let key = (String::from(objective), String::from(holder));
        self.written(ctx).scores.insert(key, score);
    }

    /// Sets a score and returns it.
    fn set(
        &mut self,
        ctx: &mut Ctx,
        holder: &str,
        objective: &str,
        value: i32,
    ) -> Result<i32, Error> {
        let old = self.score(ctx, holder, objective)?;
        ctx.set_score(holder, objective, value)?;
        let enabled = old.is_some_and(|s| s.enabled);
        self.note(ctx, holder, objective, Some(Score { value, enabled }));
        Ok(value)
    }

    /// Adds to a score and returns what it is now.
    fn add(
        &mut self,
        ctx: &mut Ctx,
        holder: &str,
        objective: &str,
        amount: i32,
    ) -> Result<i32, Error> {
        let old = self.score(ctx, holder, objective)?;
        ctx.add_score(holder, objective, amount)?;
        let value = old.map_or(0, |s| s.value).wrapping_add(amount);
        let enabled = old.is_some_and(|s| s.enabled);
        self.note(ctx, holder, objective, Some(Score { value, enabled }));
        Ok(value)
    }
}
