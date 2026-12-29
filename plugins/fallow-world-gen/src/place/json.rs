//! A structure file as the JSON in which the vanilla data keeps its templates: plain,
//! but each value of the data of a block or an entity names its NBT type.

use alloc::vec::Vec;

use orewyn::nbt::{Compound, Tag};
use serde_json::{Map, Value};

/// The template of the root compound of a structure file.
pub(super) fn template(root: &Tag) -> Value {
    let mut out = plain(root);
    for key in ["blocks", "entities"] {
        let Some(Tag::List(entries)) = root.get(key) else {
            continue;
        };
        for (at, entry) in entries.iter().enumerate() {
            if let Some(nbt) = entry.get("nbt") {
                out[key][at]["nbt"] = typed(nbt);
            }
        }
    }
    out
}

fn object(entries: &Compound, value: fn(&Tag) -> Value) -> Value {
    let entries = entries.iter().map(|(k, v)| (k.clone(), value(v)));
    Value::Object(entries.collect::<Map<_, _>>())
}

fn plain(tag: &Tag) -> Value {
    match tag {
        Tag::Byte(v) => (*v).into(),
        Tag::Short(v) => (*v).into(),
        Tag::Int(v) => (*v).into(),
        Tag::Long(v) => (*v).into(),
        Tag::Float(v) => f64::from(*v).into(),
        Tag::Double(v) => (*v).into(),
        Tag::String(v) => v.as_str().into(),
        Tag::ByteArray(v) => v.as_slice().into(),
        Tag::IntArray(v) => v.as_slice().into(),
        Tag::LongArray(v) => v.as_slice().into(),
        Tag::List(v) => v.iter().map(plain).collect::<Vec<_>>().into(),
        Tag::Compound(entries) => object(entries, plain),
    }
}

/// The value under the name of its type, as [`orewyn::chunks::tag::from_json`] reads it.
fn typed(tag: &Tag) -> Value {
    let (kind, value) = match tag {
        Tag::Byte(_) => ("byte", plain(tag)),
        Tag::Short(_) => ("short", plain(tag)),
        Tag::Int(_) => ("int", plain(tag)),
        Tag::Long(_) => ("long", plain(tag)),
        Tag::Float(_) => ("float", plain(tag)),
        Tag::Double(_) => ("double", plain(tag)),
        Tag::String(_) => ("string", plain(tag)),
        Tag::ByteArray(_) => ("byte_array", plain(tag)),
        Tag::IntArray(_) => ("int_array", plain(tag)),
        Tag::LongArray(_) => ("long_array", plain(tag)),
        Tag::List(v) => ("list", v.iter().map(typed).collect::<Vec<_>>().into()),
        Tag::Compound(entries) => ("compound", object(entries, typed)),
    };
    Value::Object(Map::from_iter([(kind.into(), value)]))
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use serde_json::json;

    use super::{Tag, template};

    #[test]
    fn a_structure_file_is_plain_but_for_the_data_of_blocks() {
        let compound = |entries: &[(&str, Tag)]| {
            let entries = entries.iter().map(|(k, v)| ((*k).into(), v.clone()));
            Tag::Compound(entries.collect())
        };
        let data = compound(&[("Count", Tag::Byte(2))]);
        let block = compound(&[("state", Tag::Int(0)), ("nbt", data)]);
        let size = [1, 1, 1].map(Tag::Int).into();
        let root = compound(&[
            ("size", Tag::List(size)),
            ("blocks", Tag::List(vec![block])),
        ]);
        // Compared as values: the order of the keys depends on the features of `serde_json`.
        let expected = json!({
            "size": [1, 1, 1],
            "blocks": [{"state": 0, "nbt": {"compound": {"Count": {"byte": 2}}}}],
        });
        assert_eq!(template(&root), expected);
    }
}
