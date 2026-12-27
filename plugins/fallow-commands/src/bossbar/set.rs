//! `/bossbar set`.

use alloc::format;

use orewyn::prelude::*;

use super::{Bar, BarAnswer, BarViewer, BossBarStore, said};

/// One `/bossbar set <id> ...`.
#[derive(Debug, Clone, Copy)]
pub enum BarSetting<'a> {
    /// `name <component>`.
    Name(&'a str),
    /// `color <color>`.
    Color(BarColor),
    /// `style`, as the number of notches: 0, 6, 10, 12 or 20.
    Notches(u8),
    /// `value <value>`.
    Value(i32),
    /// `max <max>`.
    Max(i32),
    /// `visible <visible>`.
    Visible(bool),
    /// `players [targets]`, each of them online.
    Players(&'a [BarViewer]),
}

fn same<T: PartialEq>(old: &mut T, new: T, what: &str) -> Result<(), Error> {
    if *old == new {
        return Err(Error::from(format!("Nothing changed. {what}")));
    }
    *old = new;
    Ok(())
}

fn color_or_look(bar: &mut Bar, setting: BarSetting<'_>) -> Result<&'static str, Error> {
    match setting {
        BarSetting::Color(color) => {
            let what = "That's already the color of this bossbar";
            same(&mut bar.color, color, what)?;
            Ok(" has changed color")
        }
        BarSetting::Notches(notches) => {
            let what = "That's already the style of this bossbar";
            same(&mut bar.notches, notches, what)?;
            Ok(" has changed style")
        }
        _ => Err(Error::from(String::from("not a look"))),
    }
}

fn players(ctx: &mut Ctx, bar: &mut Bar, targets: &[BarViewer]) -> Result<BarAnswer, Error> {
    let new: Vec<[u8; 16]> = targets.iter().map(|v| v.uuid).collect();
    let unchanged =
        new.iter().all(|u| bar.players.contains(u)) && bar.players.iter().all(|u| new.contains(u));
    if unchanged {
        return Err(Error::from(String::from(
            "Nothing changed. Those players are already on the bossbar with nobody to add or \
             remove",
        )));
    }
    bar.players = new;
    let result = said::number(targets.len());
    let said = if targets.is_empty() {
        said::about(ctx, "Custom bossbar ", bar, " no longer has any players")?
    } else {
        let names = said::names(ctx, targets)?;
        let after = format!(" now has {result} player(s): {names}");
        said::about(ctx, "Custom bossbar ", bar, &after)?
    };
    Ok(BarAnswer { said, result })
}

/// Changes `bar` and says so.
fn change(ctx: &mut Ctx, bar: &mut Bar, setting: BarSetting<'_>) -> Result<BarAnswer, Error> {
    let mut result = 0;
    let after = match setting {
        BarSetting::Name(name) => {
            if ctx.parse_text(name)? == ctx.parse_text(&bar.name)? {
                let why = "Nothing changed. That's already the name of this bossbar";
                return Err(Error::from(String::from(why)));
            }
            bar.name = String::from(name);
            String::from(" has been renamed")
        }
        BarSetting::Color(_) | BarSetting::Notches(_) => String::from(color_or_look(bar, setting)?),
        BarSetting::Value(value) => {
            let what = "That's already the value of this bossbar";
            same(&mut bar.value, value, what)?;
            result = value;
            format!(" has changed value to {value}")
        }
        BarSetting::Max(max) => {
            same(&mut bar.max, max, "That's already the max of this bossbar")?;
            result = max;
            format!(" has changed maximum to {max}")
        }
        BarSetting::Visible(visible) => {
            let now = if visible { "visible" } else { "hidden" };
            let what = format!("The bossbar is already {now}");
            same(&mut bar.visible, visible, &what)?;
            format!(" is now {now}")
        }
        BarSetting::Players(targets) => return players(ctx, bar, targets),
    };
    let said = said::about(ctx, "Custom bossbar ", bar, &after)?;
    Ok(BarAnswer { said, result })
}

/// Sends what changed from `old` to `new` to those who are online.
fn resend(ctx: &mut Ctx, old: &Bar, new: &Bar, online: &[BarViewer]) -> Result<(), Error> {
    for viewer in online {
        if new.shows_to(viewer.uuid) {
            new.show(ctx, viewer.player)?;
        } else if old.shows_to(viewer.uuid) {
            ctx.remove_boss_bar(viewer.player, old.number)?;
        }
    }
    Ok(())
}

impl BossBarStore {
    /// `/bossbar set <id> <setting>`.
    ///
    /// # Errors
    ///
    /// When there is no such bar or the setting changes nothing, with vanilla's message.
    pub fn set(
        &mut self,
        ctx: &mut Ctx,
        id: &str,
        setting: BarSetting<'_>,
        online: &[BarViewer],
    ) -> Result<BarAnswer, Error> {
        let mut bars = self.bars(ctx)?.clone();
        let at = bars.index(id)?;
        let old = bars.bars[at].clone();
        let answer = change(ctx, &mut bars.bars[at], setting)?;
        let new = bars.bars[at].clone();
        self.keep(ctx, bars)?;
        resend(ctx, &old, &new, online)?;
        Ok(answer)
    }
}
