//! NBT and JSON, converted as vanilla converts them.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

use orewyn::nbt::Tag;
use orewyn::nbt_data::Tag as DataTag;
use serde_json::{Map, Number, Value};

/// A tag as JSON. An array becomes a list of numbers. A float that JSON cannot
/// hold becomes `null`.
#[must_use]
pub fn to_json(tag: &Tag) -> Value {
    let float = |v: f64| Number::from_f64(v).map_or(Value::Null, Value::Number);
    match tag {
        Tag::Byte(v) => Value::from(*v),
        Tag::Short(v) => Value::from(*v),
        Tag::Int(v) => Value::from(*v),
        Tag::Long(v) => Value::from(*v),
        Tag::Float(v) => float(f64::from(*v)),
        Tag::Double(v) => float(*v),
        Tag::String(v) => Value::from(v.as_str()),
        Tag::Bytes(v) => Value::from(v.as_slice()),
        Tag::Ints(v) => Value::from(v.as_slice()),
        Tag::Longs(v) => Value::from(v.as_slice()),
        Tag::List(items) => Value::Array(items.iter().map(to_json).collect()),
        Tag::Compound(entries) => Value::Object(
            entries
                .iter()
                .map(|(k, v)| (k.clone(), to_json(v)))
                .collect::<Map<_, _>>(),
        ),
    }
}

/// JSON as NBT, as vanilla converts it: the smallest number type that holds the
/// value. `null` is no tag.
#[must_use]
pub fn from_json(value: &Value) -> Option<Tag> {
    Some(match value {
        Value::Null => return None,
        Value::Bool(b) => Tag::Byte(i8::from(*b)),
        Value::Number(n) => match n.as_i64() {
            Some(v) => integer(v),
            None => fraction(n.as_f64()?),
        },
        Value::String(s) => Tag::String(s.clone()),
        Value::Array(items) => list(items.iter().filter_map(from_json).collect()),
        Value::Object(map) => Tag::Compound(
            map.iter()
                .filter_map(|(k, v)| Some((k.clone(), from_json(v)?)))
                .collect(),
        ),
    })
}

fn integer(v: i64) -> Tag {
    if let Ok(b) = i8::try_from(v) {
        Tag::Byte(b)
    } else if let Ok(s) = i16::try_from(v) {
        Tag::Short(s)
    } else {
        i32::try_from(v).map_or(Tag::Long(v), Tag::Int)
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::float_cmp,
    reason = "a number gets the narrowest tag that holds it exactly"
)]
fn fraction(d: f64) -> Tag {
    if f64::from(d as f32) == d {
        Tag::Float(d as f32)
    } else {
        Tag::Double(d)
    }
}

/// A list of NBT holds one kind: mixed entries are wrapped in compounds under
/// an empty name, as vanilla writes them.
fn list(items: Vec<Tag>) -> Tag {
    let kind = |t: &Tag| core::mem::discriminant(t);
    if items.windows(2).all(|w| kind(&w[0]) == kind(&w[1])) {
        return Tag::List(items);
    }
    let wrap = |t| match t {
        Tag::Compound(c) => Tag::Compound(c),
        other => Tag::Compound(Vec::from([(String::new(), other)])),
    };
    Tag::List(items.into_iter().map(wrap).collect())
}

/// JSON as the tag of an item component or of entity data, as [`from_json`] converts it.
#[must_use]
pub fn data_from_json(value: &Value) -> Option<DataTag> {
    Some(match value {
        Value::Null => return None,
        Value::Bool(b) => DataTag::Byte(i8::from(*b)),
        Value::Number(_) => match from_json(value)? {
            Tag::Byte(v) => DataTag::Byte(v),
            Tag::Short(v) => DataTag::Short(v),
            Tag::Int(v) => DataTag::Int(v),
            Tag::Long(v) => DataTag::Long(v),
            Tag::Float(v) => DataTag::Float(v),
            Tag::Double(v) => DataTag::Double(v),
            _ => return None,
        },
        Value::String(s) => DataTag::String(s.clone()),
        Value::Array(items) => DataTag::List(items.iter().filter_map(data_from_json).collect()),
        Value::Object(map) => DataTag::Compound(
            map.iter()
                .filter_map(|(k, v)| Some((k.clone(), data_from_json(v)?)))
                .collect(),
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::{from_json, to_json};

    #[test]
    fn a_config_survives_both_ways() {
        let json = serde_json::json!({"a": 1, "b": 2.5, "c": [{"d": "e"}], "f": 100_000});
        assert_eq!(from_json(&json).map(|t| to_json(&t)), Some(json));
    }
}
