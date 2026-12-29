//! `data merge`, `modify` and `remove` on data that was read.

use alloc::format;

use orewyn::nbt_data::{Compound, Edited, Tag, TagEdit};
use orewyn::prelude::*;

use super::read::nothing_found;

/// How `data modify` changes the tags that the target path selects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataEdit {
    /// `set`: they become the last source value.
    Set,
    /// `merge`: the source compounds go into them.
    Merge,
    /// `append`: the source values go to the end of the lists.
    Append,
    /// `prepend`: they go to the start of the lists.
    Prepend,
    /// `insert`: they go before the element at this index.
    Insert(i32),
}

/// Where the values of `data modify` come from. `S` is how the data of a source is named.
#[derive(Debug, Clone)]
pub enum DataFrom<S> {
    /// `value`: this tag.
    Value(Tag),
    /// `from` and `string`: what a source holds, at a path or all of it.
    Data {
        /// The source.
        source: S,
        /// The source path.
        path: Option<String>,
        /// `string`: each value becomes a string, cut to this slice.
        string: Option<DataSlice>,
    },
}

/// The part of a string that `modify ... string` takes. A negative end of it counts from
/// the end of the string.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DataSlice {
    /// Where it starts.
    pub start: Option<i32>,
    /// Where it ends.
    pub end: Option<i32>,
}

/// The values that `from` or `string` takes from the data of its source.
pub(super) fn values(
    ctx: &mut Ctx,
    data: Compound,
    path: Option<&str>,
    string: Option<DataSlice>,
) -> Result<Vec<Tag>, Error> {
    let found = match path {
        None => Vec::from([Tag::Compound(data)]),
        Some(path) => ctx.select_tag(&data, path)?,
    };
    if found.is_empty() {
        return Err(nothing_found(path.unwrap_or_default()));
    }
    let Some(slice) = string else {
        return Ok(found);
    };
    found
        .iter()
        .map(|tag| Ok(Tag::String(cut(&stringify(ctx, tag)?, slice)?)))
        .collect()
}

/// A value as `modify ... string` reads it: a string as it is, a number as SNBT.
fn stringify(ctx: &mut Ctx, tag: &Tag) -> Result<String, Error> {
    match tag {
        Tag::String(text) => Ok(text.clone()),
        Tag::Byte(_)
        | Tag::Short(_)
        | Tag::Int(_)
        | Tag::Long(_)
        | Tag::Float(_)
        | Tag::Double(_) => Ok(ctx.show_tag(tag)?.plain_text()),
        _ => Err(expected(ctx, "a value", tag)?),
    }
}

/// The slice of a string, counted in UTF-16 units as Java does.
fn cut(text: &str, slice: DataSlice) -> Result<String, Error> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let length = i64::try_from(units.len()).unwrap_or(i64::MAX);
    let at = |index: i32| {
        let index = i64::from(index);
        if index < 0 { length + index } else { index }
    };
    let start = slice.start.map_or(0, at);
    let end = slice.end.map_or(length, at);
    let part = usize::try_from(start)
        .ok()
        .zip(usize::try_from(end).ok())
        .and_then(|(start, end)| units.get(start..end));
    let part =
        part.ok_or_else(|| Error::from(format!("Invalid substring indices '{start}' to '{end}'")))?;
    Ok(String::from_utf16_lossy(part))
}

/// Changes `data` at `path` as `modify` does. It says how many tags changed, and for `set`
/// and `merge` the value that went in.
pub(super) fn modify(
    ctx: &mut Ctx,
    data: &mut Compound,
    path: &str,
    edit: DataEdit,
    values: &[Tag],
) -> Result<(usize, Option<Tag>), Error> {
    let index = match edit {
        DataEdit::Set => {
            let Some(last) = values.last() else {
                return Ok((0, None));
            };
            let count = apply(ctx, data, path, TagEdit::Set(last))?;
            return Ok((count, Some(last.clone())));
        }
        DataEdit::Merge => {
            let merged = Tag::Compound(combined(ctx, values)?);
            let count = apply(ctx, data, path, TagEdit::Merge(&merged))?;
            return Ok((count, Some(merged)));
        }
        DataEdit::Append => -1,
        DataEdit::Prepend => 0,
        DataEdit::Insert(index) => index,
    };
    let mut changed = 0;
    // One after the other: an index from the start moves on, one from the end does not.
    for (nth, value) in (0..).zip(values) {
        let at = if index < 0 { index } else { index + nth };
        changed = changed.max(apply(ctx, data, path, TagEdit::Insert(at, value))?);
    }
    Ok((changed, None))
}

/// The source compounds as one.
fn combined(ctx: &mut Ctx, values: &[Tag]) -> Result<Compound, Error> {
    let mut merged = Compound::new();
    for value in values {
        if !matches!(value, Tag::Compound(_)) {
            return Err(expected(ctx, "an object", value)?);
        }
        ctx.write_tag(&mut merged, "", TagEdit::Merge(value))?;
    }
    Ok(merged)
}

/// One change, with vanilla's messages for a path that does not fit.
pub(super) fn apply(
    ctx: &mut Ctx,
    data: &mut Compound,
    path: &str,
    edit: TagEdit<'_>,
) -> Result<usize, Error> {
    let index = match edit {
        TagEdit::Insert(index, _) => index,
        _ => 0,
    };
    let what = match ctx.write_tag(data, path, edit)? {
        Edited::Changed(count) => return Ok(count),
        Edited::NothingFound => return Err(nothing_found(path)),
        Edited::BadIndex => {
            return Err(Error::from(format!("Invalid list index '{index}'")));
        }
        Edited::NotCompound => "an object",
        Edited::NotList => "a list",
        // Vanilla changes nothing where a value does not fit.
        Edited::WrongType => return Ok(0),
    };
    // The message names the tag that is in the way.
    let found = ctx.select_tag(data, path)?;
    let wrong = found.iter().find(|tag| match what {
        "a list" => !matches!(
            tag,
            Tag::List(_) | Tag::ByteArray(_) | Tag::IntArray(_) | Tag::LongArray(_)
        ),
        _ => !matches!(tag, Tag::Compound(_)),
    });
    let wrong = wrong
        .cloned()
        .unwrap_or_else(|| Tag::Compound(data.clone()));
    Err(expected(ctx, what, &wrong)?)
}

/// `Expected a list: got 5`.
fn expected(ctx: &mut Ctx, what: &str, got: &Tag) -> Result<Error, Error> {
    let got = ctx.show_tag(got)?.plain_text();
    Ok(Error::from(format!("Expected {what}: got {got}")))
}
