//! The block entity of a container that has its loot still to roll.

use alloc::string::String;
use alloc::vec::Vec;

use orewyn::loot::LootStack;
use orewyn::nbt::{self, Tag};
use orewyn::random::Random;
use serde_json::Value;

use crate::place::place;

/// The slots of a container block that vanilla fills from a loot table, or
/// `None` for another block. `block` is the name, such as `minecraft:barrel`.
#[must_use]
pub fn slots(block: &str) -> Option<u8> {
    let name = block.strip_prefix("minecraft:")?;
    match name {
        "dispenser" | "dropper" => Some(9),
        "hopper" => Some(5),
        "barrel" => Some(27),
        "ender_chest" => None,
        _ => (name.ends_with("chest") || name.ends_with("shulker_box")).then_some(27),
    }
}

/// Where the other half of a double chest stands, seen from the block of the
/// state `state`, such as `minecraft:chest[facing=north,type=left]`; `None`
/// for a single block.
#[must_use]
pub fn twin(state: &str) -> Option<[i32; 3]> {
    let properties = state.split_once('[')?.1.strip_suffix(']')?;
    let get = |name: &str| {
        properties
            .split(',')
            .find_map(|p| p.strip_prefix(name)?.strip_prefix('='))
    };
    // Clockwise of where the chest faces, which is where the twin of a left half is.
    let [x, y, z]: [i32; 3] = match get("facing")? {
        "north" => [1, 0, 0],
        "south" => [-1, 0, 0],
        "west" => [0, 0, -1],
        "east" => [0, 0, 1],
        _ => return None,
    };
    match get("type")? {
        "left" => Some([x, y, z]),
        "right" => Some([-x, y, -z]),
        _ => None,
    }
}

/// A block entity with a `LootTable`, as vanilla saves it until the container
/// is first used.
#[derive(Debug, Clone, PartialEq)]
pub struct Unfilled {
    /// The loot table.
    pub table: String,
    /// The loot seed; 0 when the block entity names none.
    pub seed: i64,
    /// The entries of the block entity without the two.
    rest: Vec<(String, Tag)>,
}

impl Unfilled {
    /// Reads the NBT of a block entity as `host:blocks` gives it. `None` when
    /// it names no loot table.
    #[must_use]
    pub fn read(bytes: &[u8]) -> Option<Self> {
        let Tag::Compound(mut rest) = nbt::read_unnamed(bytes).ok()? else {
            return None;
        };
        let mut take = |name: &str| {
            let at = rest.iter().position(|(n, _)| n == name)?;
            Some(rest.remove(at).1)
        };
        let Tag::String(table) = take("LootTable")? else {
            return None;
        };
        let seed = take("LootTableSeed").and_then(|t| t.int()).unwrap_or(0);
        Some(Self { table, seed, rest })
    }

    /// The NBT of the block entity with `stacks` in the free ones of its
    /// `slots` slots, and without the loot table.
    #[must_use]
    pub fn filled(mut self, stacks: Vec<LootStack>, slots: u8, random: &mut Random) -> Vec<u8> {
        let at = self.rest.iter().position(|(n, _)| n == "Items");
        let mut items = match at.map(|i| self.rest.remove(i).1) {
            Some(Tag::List(items)) => items,
            _ => Vec::new(),
        };
        let taken = |slot: u8| {
            items
                .iter()
                .any(|i| i.get("Slot").and_then(Tag::int) == Some(i64::from(slot)))
        };
        let free = (0..slots).filter(|s| !taken(*s)).collect();
        let placed = place(stacks, free, random);
        items.extend(placed.into_iter().map(|(slot, s)| item(slot, s)));
        self.rest.push((String::from("Items"), Tag::List(items)));
        let mut out = Vec::from([10]);
        nbt::write_payload(&Tag::Compound(self.rest), &mut out);
        out
    }
}

/// One entry of the `Items` list of a container.
fn item(slot: u8, stack: LootStack) -> Tag {
    let mut entries = Vec::from([
        ("Slot".into(), Tag::Byte(i8::from_le_bytes([slot]))),
        ("id".into(), Tag::String(stack.item)),
        (
            "count".into(),
            Tag::Int(i32::try_from(stack.count).unwrap_or(i32::MAX)),
        ),
    ]);
    let components: Option<Value> = serde_json::from_str(&stack.components).ok();
    if let Some(Tag::Compound(c)) = components.as_ref().and_then(tag)
        && !c.is_empty()
    {
        entries.push(("components".into(), Tag::Compound(c)));
    }
    Tag::Compound(entries)
}

/// JSON as NBT, as vanilla converts it: the smallest number type that holds the
/// value.
fn tag(value: &Value) -> Option<Tag> {
    Some(match value {
        Value::Null => return None,
        Value::Bool(b) => Tag::Byte(i8::from(*b)),
        Value::Number(n) => match n.as_i64() {
            Some(v) => integer(v),
            None => fraction(n.as_f64()?),
        },
        Value::String(s) => Tag::String(s.clone()),
        Value::Array(items) => list(items.iter().filter_map(tag).collect()),
        Value::Object(map) => Tag::Compound(
            map.iter()
                .filter_map(|(k, v)| Some((k.clone(), tag(v)?)))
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
