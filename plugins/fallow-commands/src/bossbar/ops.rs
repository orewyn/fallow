//! `/bossbar add`, `remove`, `list` and `get`, and a player who joins.

use alloc::format;

use orewyn::prelude::*;

use super::{Bar, BarAnswer, BarQuestion, BarViewer, BossBarStore, said};
use crate::common::full_id;

impl BossBarStore {
    /// `/bossbar add <id> <name>`.
    ///
    /// # Errors
    ///
    /// When the ID is taken or `name` is no text component.
    pub fn add(&mut self, ctx: &mut Ctx, id: &str, name: &str) -> Result<BarAnswer, Error> {
        let id = full_id(id);
        let mut bars = self.bars(ctx)?.clone();
        if bars.bars.iter().any(|bar| bar.id == id) {
            let why = format!("A bossbar already exists with the ID '{id}'");
            return Err(Error::from(why));
        }
        ctx.parse_text(name)?;
        let bar = Bar {
            id,
            number: bars.next,
            name: String::from(name),
            color: BarColor::White,
            notches: 0,
            value: 0,
            max: 100,
            visible: true,
            players: Vec::new(),
        };
        let said = said::about(ctx, "Created custom bossbar ", &bar, "")?;
        bars.next = bars.next.wrapping_add(1);
        bars.bars.push(bar);
        let result = said::number(bars.bars.len());
        self.keep(ctx, bars)?;
        Ok(BarAnswer { said, result })
    }

    /// `/bossbar remove <id>`.
    ///
    /// # Errors
    ///
    /// When there is no such bar.
    pub fn remove(
        &mut self,
        ctx: &mut Ctx,
        id: &str,
        online: &[BarViewer],
    ) -> Result<BarAnswer, Error> {
        let mut bars = self.bars(ctx)?.clone();
        let at = bars.index(id)?;
        let bar = bars.bars.remove(at);
        let said = said::about(ctx, "Removed custom bossbar ", &bar, "")?;
        let result = said::number(bars.bars.len());
        self.keep(ctx, bars)?;
        for viewer in online.iter().filter(|v| bar.shows_to(v.uuid)) {
            ctx.remove_boss_bar(viewer.player, bar.number)?;
        }
        Ok(BarAnswer { said, result })
    }

    /// `/bossbar list`.
    ///
    /// # Errors
    ///
    /// When the bars cannot be read.
    pub fn list(&mut self, ctx: &mut Ctx) -> Result<BarAnswer, Error> {
        let bars = &self.bars(ctx)?.bars;
        let result = said::number(bars.len());
        if bars.is_empty() {
            let said = text!("There are no custom bossbars active");
            return Ok(BarAnswer { said, result });
        }
        let mut said = text!("There are {result} custom bossbar(s) active: ");
        for (i, bar) in bars.iter().enumerate() {
            if i > 0 {
                said = said.then(Text::plain(", "));
            }
            said = said.then(said::display(ctx, bar)?);
        }
        Ok(BarAnswer { said, result })
    }

    /// `/bossbar get <id> <question>`.
    ///
    /// # Errors
    ///
    /// When there is no such bar.
    pub fn get(
        &mut self,
        ctx: &mut Ctx,
        id: &str,
        question: BarQuestion,
        online: &[BarViewer],
    ) -> Result<BarAnswer, Error> {
        let bars = self.bars(ctx)?;
        let bar = &bars.bars[bars.index(id)?];
        said::answer(ctx, bar, question, online)
    }

    /// Shows a player who joined the bars that they are on.
    ///
    /// # Errors
    ///
    /// When the bars cannot be read or shown.
    pub fn joined(&mut self, ctx: &mut Ctx, viewer: BarViewer) -> Result<(), Error> {
        let bars = self.bars(ctx)?;
        for bar in bars.bars.iter().filter(|b| b.shows_to(viewer.uuid)) {
            bar.show(ctx, viewer.player)?;
        }
        Ok(())
    }
}
