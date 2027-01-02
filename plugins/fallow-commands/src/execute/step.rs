//! What one source's answer to the words of a step makes of it.

use alloc::format;

use orewyn::cmd::{Arg, Words};
use orewyn::events::{CommandHeard, CommandSource};
use orewyn::prelude::*;

use super::chain::{Op, Step};
use super::place::facing;
use super::{Asker, Execution, Wanted, apply, conditions};

impl Execution {
    /// Takes the answer for one source of this step.
    pub(super) fn apply(
        &mut self,
        ctx: &mut Ctx,
        asker: &impl Asker,
        source: usize,
        values: &[Arg],
    ) -> Result<(), Error> {
        let (Some(step), Some(by)) = (
            self.steps.get(self.at).cloned(),
            self.sources.get(source).cloned(),
        ) else {
            return Ok(());
        };
        let followed = if step.op.is_condition() {
            let end = self.run.is_none() && self.at + 1 == self.steps.len();
            match conditions::holds(ctx, &by, &step, values) {
                Ok(held) if end => {
                    self.answer(ctx, asker, &by, &step, &held);
                    return Ok(());
                }
                Ok(held) => Ok((held.yes != step.not).then_some(by.clone()).into_iter()),
                Err(why) => Err(why),
            }
            .map(Iterator::collect)
        } else if step.op == Op::FacingEntity {
            return self.face(ctx, asker, source, &step, values);
        } else {
            apply::modify(ctx, &by, &step, values)
        };
        match followed {
            Ok(followed) => {
                if let Some(out) = self.out.get_mut(source) {
                    out.extend::<Vec<CommandSource>>(followed);
                }
            }
            Err(why) => self.fail(ctx, asker, source, &why),
        }
        Ok(())
    }

    /// `facing entity`: turns to the feet of each target at once, and asks where its eyes
    /// are for `eyes`.
    fn face(
        &mut self,
        ctx: &mut Ctx,
        asker: &impl Asker,
        source: usize,
        step: &Step,
        values: &[Arg],
    ) -> Result<(), Error> {
        let (Some(by), [Arg::Entities(found), rest @ ..]) = (self.sources.get(source), values)
        else {
            return Ok(());
        };
        let Some(Arg::Position(from)) = rest.first() else {
            return Ok(());
        };
        let turned = apply::fan_out(by, step, found);
        for (target, mut next) in found.iter().zip(turned) {
            if step.arg(1) == "eyes" {
                let mut eyes = next.clone();
                eyes.executor = Some(target.clone());
                eyes.position = target.position;
                eyes.eyes = true;
                let ticket = asker.resolve(ctx, &eyes, &[Words::Position("^ ^ ^")])?;
                let next = Box::new(next);
                let from = *from;
                self.wanted
                    .push((ticket, Wanted::Eyes { source, next, from }));
            } else if let Some(out) = self.out.get_mut(source) {
                next.rotation = facing(*from, target.position);
                out.push(next);
            }
        }
        Ok(())
    }

    /// Tells why a source goes no further.
    pub(super) fn fail(&self, ctx: &mut Ctx, asker: &impl Asker, source: usize, why: &Error) {
        let heard = self.sources.get(source).map(|s| s.heard);
        if heard == Some(CommandHeard::All) {
            let text = Text::plain(why.message()).color("red");
            asker.say(ctx, self.sender, text);
        }
    }

    /// Answers a chain that ends in a condition, in vanilla's words.
    fn answer(
        &self,
        ctx: &mut Ctx,
        asker: &impl Asker,
        by: &CommandSource,
        step: &Step,
        held: &conditions::Held,
    ) {
        let passed = held.yes != step.not;
        let word = if passed { "passed" } else { "failed" };
        // `unless` that fails counts what it found, `if` that passes what matched.
        let counted = held.count.filter(|_| held.yes);
        let said = counted.map_or_else(
            || format!("Test {word}"),
            |n| format!("Test {word}. Count: {n}"),
        );
        let value = counted
            .filter(|_| passed)
            .unwrap_or_else(|| i64::from(passed));
        asker.result(ctx, i32::try_from(value).unwrap_or(i32::MAX));
        let heard = match by.heard {
            CommandHeard::All => true,
            CommandHeard::NoFailures => passed,
            _ => false,
        };
        if heard {
            let text = Text::plain(said);
            let text = if passed { text } else { text.color("red") };
            asker.say(ctx, self.sender, text);
        }
    }
}
