//! Vanilla's answer of `/loot`.

use alloc::format;

use orewyn::prelude::*;

use crate::item::said::named;

/// The answer after the target took `used`, from the table that vanilla names.
pub(super) fn said(ctx: &mut Ctx, used: &[Option<Item>], table: Option<&str>) -> Text {
    let start = match used {
        [one] => {
            let empty = Item::new("air").count(0);
            let item = one.as_ref().unwrap_or(&empty);
            let name = named(ctx, item);
            Text::plain(format!("Dropped {} ", item.amount())).then(name)
        }
        many => Text::plain(format!("Dropped {} items", many.len())),
    };
    match table {
        Some(table) => start.then(Text::plain(format!(" from loot table {table}"))),
        None => start,
    }
}
