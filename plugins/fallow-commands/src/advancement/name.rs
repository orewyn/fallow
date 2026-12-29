//! How vanilla names an advancement in a message: `[Title]`, which the client translates.

use alloc::format;

use orewyn::prelude::*;
use orewyn::vanilla_data;
use serde_json::Value;

fn translated(value: &Value) -> Option<Text> {
    let key = value.get("translate")?.as_str()?;
    Some(Text::translate(key, []))
}

fn titled(id: &str) -> Option<Text> {
    let path = id.strip_prefix("minecraft:")?;
    let file = vanilla_data::read(&format!("data/minecraft/advancement/{path}.json")).ok()?;
    let json: Value = serde_json::from_slice(&file).ok()?;
    let display = json.get("display")?;
    let title = translated(display.get("title")?)?;
    let color = match display.get("frame").and_then(Value::as_str) {
        Some("challenge") => "dark_purple",
        _ => "green",
    };
    let about = translated(display.get("description")?)?;
    let hover = title
        .clone()
        .then(Text::plain("\n"))
        .then(about)
        .color(color);
    let shown = Text::plain("[").then(title).then(Text::plain("]"));
    Some(shown.color(color).hover(hover))
}

/// The title of a vanilla advancement, or else the ID: one without a display, or one of a
/// data pack or plugin, whose files a plugin does not read.
pub(super) fn of(id: &str) -> Text {
    titled(id).unwrap_or_else(|| Text::plain(id))
}
