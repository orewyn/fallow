//! Who the holder words of `/scoreboard players` mean. A name or `*` is read at once, and
//! a selector the instance reads for the plugin.

use fallow_commands::{Picked, Said, ScoreOp, ScoreStore};
use orewyn::cmd::{Arg, Later, Resolved, Words};
use orewyn::prelude::*;

/// Answers a command that changed something.
pub(super) fn changed(ctx: &mut Ctx, cmd: &Command, answer: Said) {
    cmd.set_result(ctx, answer.result);
    cmd.succeed(ctx, answer.said);
}

/// Answers a question, which other operators do not hear of.
pub(super) fn told(ctx: &mut Ctx, cmd: &Command, answer: Said) {
    cmd.set_result(ctx, answer.result);
    cmd.reply(ctx, answer.said);
}

/// The holders that `word` means, or `None` for a selector that the instance has to read.
fn read_now(
    ctx: &mut Ctx,
    cmd: &Command,
    store: &mut ScoreStore,
    word: &str,
) -> Result<Option<Vec<Picked>>, Error> {
    Ok(Some(match word {
        "*" => store.tracked(ctx)?,
        "@s" => {
            let entity = cmd
                .executor()
                .ok_or_else(|| Error::new("No entity was found"))?;
            Vec::from([Picked::of(ctx, entity)?])
        }
        "@a" => {
            let mut all = Vec::new();
            for player in ctx.online_players()? {
                all.push(Picked::named(&ctx.player_name(player)?));
            }
            all
        }
        selector if selector.starts_with('@') => return Ok(None),
        name => Vec::from([Picked::named(name)]),
    }))
}

/// A command that waits for its selectors.
struct Pending {
    ticket: Ticket,
    op: ScoreOp,
    /// The targets and the sources, `None` where a selector is to be read.
    holders: [Option<Vec<Picked>>; 2],
    later: Later,
}

/// The commands that wait for their selectors.
#[derive(Default)]
pub(super) struct Waiting(Vec<Pending>);

impl Waiting {
    /// Runs `op` for the holders that `words` name, the targets and then the sources.
    pub(super) fn run(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        store: &mut ScoreStore,
        op: ScoreOp,
        words: [&str; 2],
    ) -> Result<(), Error> {
        let mut holders = [None, None];
        let mut selectors = Vec::new();
        for (into, word) in holders.iter_mut().zip(words) {
            if word.is_empty() {
                *into = Some(Vec::new());
                continue;
            }
            *into = read_now(ctx, cmd, store, word)?;
            if into.is_none() {
                selectors.push(Words::Entities(word));
            }
        }
        if selectors.is_empty() {
            let [targets, sources] = holders.map(Option::unwrap_or_default);
            let answer = store.players(ctx, &op, &targets, &sources)?;
            let answered = if op.asks() { told } else { changed };
            answered(ctx, cmd, answer);
            return Ok(());
        }
        let source = cmd.source();
        let source = source.ok_or_else(|| Error::new("A selector needs a source"))?;
        let ticket = cmd.resolve(ctx, source, &selectors)?;
        let later = cmd.later(ctx);
        self.0.push(Pending {
            ticket,
            op,
            holders,
            later,
        });
        Ok(())
    }

    /// Finishes the command whose selectors the instance has read.
    pub(super) fn resolved(&mut self, ctx: &mut Ctx, store: &mut ScoreStore, resolved: &Resolved) {
        let ticket = resolved.answer.ticket;
        let Some(at) = self.0.iter().position(|p| p.ticket == ticket) else {
            return;
        };
        let pending = self.0.remove(at);
        let later = pending.later.clone();
        match finish(ctx, store, pending, resolved) {
            Ok(answer) => {
                later.set_result(ctx, answer.result);
                later.reply(ctx, answer.said);
            }
            Err(why) => {
                later.set_result(ctx, 0);
                later.reply(ctx, Text::plain(why.message()).color("red"));
            }
        }
        later.done(ctx);
    }
}

fn finish(
    ctx: &mut Ctx,
    store: &mut ScoreStore,
    pending: Pending,
    resolved: &Resolved,
) -> Result<Said, Error> {
    let values = resolved.answer.result.as_ref();
    let mut values = values.map_err(|why| Error::new(why.message()))?.iter();
    let mut holders = [Vec::new(), Vec::new()];
    for (into, known) in holders.iter_mut().zip(pending.holders) {
        if let Some(known) = known {
            *into = known;
        } else if let Some(Arg::Entities(entities)) = values.next() {
            for entity in entities {
                into.push(Picked::of(ctx, entity)?);
            }
        }
    }
    let [targets, sources] = holders;
    store.players(ctx, &pending.op, &targets, &sources)
}
