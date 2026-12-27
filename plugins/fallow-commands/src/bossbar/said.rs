//! The words of `/bossbar`.

use alloc::format;

use orewyn::prelude::*;

use super::{Bar, BarAnswer, BarQuestion, BarViewer};

pub(super) fn number(count: usize) -> i32 {
    i32::try_from(count).unwrap_or(i32::MAX)
}

/// The chat colour of a bar, as vanilla pairs them.
fn chat_color(color: BarColor) -> &'static str {
    match color {
        BarColor::Pink => "red",
        BarColor::Blue => "blue",
        BarColor::Red => "dark_red",
        BarColor::Green => "green",
        BarColor::Yellow => "yellow",
        BarColor::Purple => "dark_blue",
        BarColor::White => "white",
    }
}

/// A bar as a message shows it: its name in brackets and its colour, which tells its ID.
pub(super) fn display(ctx: &mut Ctx, bar: &Bar) -> Result<Text, Error> {
    let name = ctx.parse_text(&bar.name)?;
    let shown = Text::plain("[").then(name).then(Text::plain("]"));
    Ok(shown
        .color(chat_color(bar.color))
        .insertion(bar.id.clone())
        .hover(bar.id.as_str()))
}

/// `before`, the bar and `after`.
pub(super) fn about(ctx: &mut Ctx, before: &str, bar: &Bar, after: &str) -> Result<Text, Error> {
    let shown = display(ctx, bar)?;
    Ok(Text::plain(before).then(shown).then(Text::plain(after)))
}

pub(super) fn names(ctx: &mut Ctx, players: &[BarViewer]) -> Result<String, Error> {
    let names: Result<Vec<String>, Error> =
        players.iter().map(|v| ctx.player_name(v.player)).collect();
    Ok(names?.join(", "))
}

pub(super) fn answer(
    ctx: &mut Ctx,
    bar: &Bar,
    question: BarQuestion,
    online: &[BarViewer],
) -> Result<BarAnswer, Error> {
    let (result, after) = match question {
        BarQuestion::Value => (bar.value, format!(" has a value of {}", bar.value)),
        BarQuestion::Max => (bar.max, format!(" has a maximum of {}", bar.max)),
        BarQuestion::Visible if bar.visible => (1, String::from(" is currently shown")),
        BarQuestion::Visible => (0, String::from(" is currently hidden")),
        BarQuestion::Players => {
            let on: Vec<BarViewer> = online
                .iter()
                .filter(|v| bar.players.contains(&v.uuid))
                .copied()
                .collect();
            let count = number(on.len());
            if on.is_empty() {
                (count, String::from(" has no players currently online"))
            } else {
                let names = names(ctx, &on)?;
                let after = format!(" has {count} player(s) currently online: {names}");
                (count, after)
            }
        }
    };
    let said = about(ctx, "Custom bossbar ", bar, &after)?;
    Ok(BarAnswer { said, result })
}
