//! `/execute`: runs a command as others, at other places and only if something holds.
//!
//! A chain is read step by step. Where a step names selectors, positions or a function, the
//! instance resolves them, and the chain goes on when `#[orewyn::resolved]` has the answer.

mod apply;
mod asker;
mod chain;
mod conditions;
mod place;
mod step;

use alloc::format;

use orewyn::cmd::{Arg, Resolved, Words};
use orewyn::events::CommandSource;
use orewyn::prelude::*;

pub use asker::{Asker, EXECUTE_TAG};
use chain::{Op, Step};
use place::facing;

/// The most that `max_command_forks` counts for, sixteen times its default.
const CEILING: usize = 1 << 20;
/// What `if blocks`, which reads many blocks, takes of the budget.
const BLOCKS_COST: usize = 1024;

/// What the words of one request are for.
enum Wanted {
    /// The step, for the source of this number.
    Step(usize),
    /// Where the eyes of one target of `facing entity` are, to turn `next` from `from`.
    Eyes {
        source: usize,
        next: Box<CommandSource>,
        from: Vec3,
    },
}

/// A chain under way.
pub struct Execution {
    steps: Vec<Step>,
    at: usize,
    run: Option<String>,
    sources: Vec<CommandSource>,
    /// What follows from each source at this step, in the order of the sources.
    out: Vec<Vec<CommandSource>>,
    wanted: Vec<(Ticket, Wanted)>,
    /// What is left of the sources that `max_command_forks` gives the line, of `most`.
    left: usize,
    most: usize,
    sender: Option<PlayerHandle>,
}

/// The words that a step needs resolved.
fn words(step: &Step) -> Vec<Words<'_>> {
    let one = |word| Vec::from([word]);
    match step.op {
        Op::As | Op::At | Op::PositionedAs | Op::RotatedAs | Op::Entity => {
            one(Words::Entities(step.arg(0)))
        }
        Op::FacingEntity => Vec::from([Words::Entities(step.arg(0)), Words::Position("^ ^ ^")]),
        Op::Facing => Vec::from([Words::Position(step.arg(0)), Words::Position("^ ^ ^")]),
        Op::Positioned => one(Words::Position(step.arg(0))),
        Op::Rotated => one(Words::Rotation(step.arg(0))),
        Op::Block | Op::Biome | Op::Loaded => one(Words::BlockPos(step.arg(0))),
        Op::Blocks => (0..3).map(|i| Words::BlockPos(step.arg(i))).collect(),
        Op::Function => one(Words::Function(step.arg(0))),
        Op::Align | Op::Anchored | Op::In | Op::Dimension => Vec::new(),
    }
}

impl Execution {
    /// Starts `execute <line>` for the source of the command.
    ///
    /// Returns the chain while it waits for words, and `None` once it is done.
    ///
    /// # Errors
    ///
    /// When the chain cannot be read or goes over `max_command_forks`.
    pub fn start(
        ctx: &mut Ctx,
        asker: &impl Asker,
        source: &CommandSource,
        sender: Option<PlayerHandle>,
        line: &str,
    ) -> Result<Option<Self>, Error> {
        let (steps, run) = chain::parse(line)?;
        let world = ctx.world(&source.world)?;
        let forks = ctx.game_rule(world, "max_command_forks")?;
        let most = forks.parse().unwrap_or(0_usize).min(CEILING);
        let mut execution = Self {
            steps,
            at: 0,
            run,
            sources: Vec::from([source.clone()]),
            out: Vec::new(),
            wanted: Vec::new(),
            left: most,
            most,
            sender,
        };
        Ok(execution.drive(ctx, asker)?.then_some(execution))
    }

    /// Whether the chain waits for the answer with `ticket`.
    #[must_use]
    pub fn waits_for(&self, ticket: Ticket) -> bool {
        self.wanted.iter().any(|(wanted, _)| *wanted == ticket)
    }

    /// Goes on with an answer. Says whether the chain still waits.
    ///
    /// # Errors
    ///
    /// When the chain goes over `max_command_forks` or a line cannot be run.
    pub fn resolved(&mut self, ctx: &mut Ctx, resolved: &Resolved) -> Result<bool, Error> {
        let ticket = resolved.answer.ticket;
        let Some(found) = self.wanted.iter().position(|(t, _)| *t == ticket) else {
            return Ok(!self.wanted.is_empty());
        };
        let (_, wanted) = self.wanted.remove(found);
        let answer = match &resolved.answer.result {
            Ok(values) => Ok(values.clone()),
            // No target is no failure: nothing follows, and `if entity` does not hold.
            Err(why) if why.message() == "No entity was found" => {
                Ok(Vec::from([Arg::Entities(Vec::new())]))
            }
            Err(why) => Err(why.clone()),
        };
        match (wanted, answer) {
            (Wanted::Step(source), Ok(values)) => self.apply(ctx, resolved, source, &values)?,
            (Wanted::Eyes { source, next, from }, Ok(values)) => {
                if let (Some(Arg::Position(eyes)), Some(out)) =
                    (values.first(), self.out.get_mut(source))
                {
                    let mut next = *next;
                    next.rotation = facing(from, *eyes);
                    out.push(next);
                }
            }
            (Wanted::Step(source) | Wanted::Eyes { source, .. }, Err(why)) => {
                self.fail(ctx, resolved, source, &why);
            }
        }
        if !self.wanted.is_empty() {
            return Ok(true);
        }
        self.advance();
        self.drive(ctx, resolved)
    }

    /// Takes the sources that follow to the next step.
    fn advance(&mut self) {
        let out = core::mem::take(&mut self.out);
        // More than the budget can never be run.
        let most = self.most.saturating_add(1);
        self.sources = out.into_iter().flatten().take(most).collect();
        self.at += 1;
    }

    fn take(&mut self, cost: usize) -> Result<(), Error> {
        let left = self.left.checked_sub(cost);
        self.left = left.ok_or_else(|| {
            Error::from(format!("Too many command forks (maximum {})", self.most))
        })?;
        Ok(())
    }

    /// Goes through the steps until one waits for words or the chain is done.
    fn drive(&mut self, ctx: &mut Ctx, asker: &impl Asker) -> Result<bool, Error> {
        while let Some(step) = self.steps.get(self.at).cloned() {
            self.out = self.sources.iter().map(|_| Vec::new()).collect();
            let cost = if step.op == Op::Blocks {
                BLOCKS_COST
            } else {
                1
            };
            for source in 0..self.sources.len() {
                self.take(cost)?;
                let words = words(&step);
                let Some(by) = self.sources.get(source) else {
                    continue;
                };
                if words.is_empty() {
                    self.apply(ctx, asker, source, &[])?;
                } else {
                    let ticket = asker.resolve(ctx, by, &words)?;
                    self.wanted.push((ticket, Wanted::Step(source)));
                }
            }
            if !self.wanted.is_empty() {
                return Ok(true);
            }
            self.advance();
        }
        self.finish(ctx, asker)?;
        Ok(false)
    }

    /// Runs the command at the end of the chain.
    fn finish(&mut self, ctx: &mut Ctx, asker: &impl Asker) -> Result<(), Error> {
        let Some(line) = self.run.take() else {
            return Ok(());
        };
        // A `return run execute` that runs nothing has failed, as in vanilla.
        if self.sources.is_empty() {
            asker.result(ctx, 0);
        }
        for source in core::mem::take(&mut self.sources) {
            self.take(1)?;
            asker.run(ctx, &source, &line)?;
        }
        Ok(())
    }
}
