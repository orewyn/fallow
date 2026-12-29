//! `data get`.

use alloc::format;

use orewyn::nbt_data::{Compound, Tag};
use orewyn::prelude::*;

use super::{DataDone, DataSpot};

/// What `get` answers for `data`, at a path and with a scale or without.
pub(super) fn get(
    ctx: &mut Ctx,
    spot: &DataSpot,
    data: Compound,
    path: Option<&str>,
    scale: Option<f64>,
) -> Result<DataDone, Error> {
    let Some(path) = path else {
        return show(ctx, spot, &Tag::Compound(data), 1);
    };
    let tag = single(ctx, &data, path)?;
    let Some(scale) = scale else {
        let result = result_of(&tag)
            .ok_or_else(|| Error::from(format!("Can't get {path}; tag doesn't exist")))?;
        return show(ctx, spot, &tag, result);
    };
    let number = number(&tag)
        .ok_or_else(|| Error::from(format!("Can't get {path}; only numeric tags are allowed")))?;
    let result = floor(number * scale);
    let said = spot.scaled(ctx, path, scale, result)?;
    Ok(DataDone {
        result,
        said: Text::plain(said),
        changed: false,
    })
}

fn show(ctx: &mut Ctx, spot: &DataSpot, tag: &Tag, result: i32) -> Result<DataDone, Error> {
    let before = spot.query(ctx)?;
    let shown = ctx.show_tag(tag)?;
    Ok(DataDone {
        result,
        said: Text::plain(before).then(shown),
        changed: false,
    })
}

/// The one tag that the path selects.
fn single(ctx: &mut Ctx, data: &Compound, path: &str) -> Result<Tag, Error> {
    let mut found = ctx.select_tag(data, path)?;
    if found.len() > 1 {
        return Err(Error::new("This argument accepts a single NBT value"));
    }
    found.pop().ok_or_else(|| nothing_found(path))
}

pub(super) fn nothing_found(path: &str) -> Error {
    Error::from(format!("Found no elements matching {path}"))
}

/// What `execute store` reads: a number rounded down, or how much a tag holds.
fn result_of(tag: &Tag) -> Option<i32> {
    let length = |n: usize| i32::try_from(n).unwrap_or(i32::MAX);
    Some(match tag {
        Tag::List(list) => length(list.len()),
        Tag::ByteArray(array) => length(array.len()),
        Tag::IntArray(array) => length(array.len()),
        Tag::LongArray(array) => length(array.len()),
        Tag::Compound(compound) => length(compound.len()),
        // Java counts UTF-16 units.
        Tag::String(text) => length(text.encode_utf16().count()),
        _ => floor(number(tag)?),
    })
}

/// The value of a numeric tag.
#[allow(
    clippy::cast_precision_loss,
    reason = "vanilla reads a long as a double"
)]
fn number(tag: &Tag) -> Option<f64> {
    Some(match tag {
        Tag::Byte(v) => f64::from(*v),
        Tag::Short(v) => f64::from(*v),
        Tag::Int(v) => f64::from(*v),
        Tag::Long(v) => *v as f64,
        Tag::Float(v) => f64::from(*v),
        Tag::Double(v) => *v,
        _ => return None,
    })
}

#[allow(
    clippy::cast_possible_truncation,
    reason = "vanilla narrows it this way"
)]
fn floor(value: f64) -> i32 {
    libm::floor(value) as i32
}
