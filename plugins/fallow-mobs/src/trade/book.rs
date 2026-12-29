//! The offers that the data of the game gives a villager: `trade_set`, `villager_trade` and
//! their tags.
//!
//! `ponytail:` a trade that runs a loot function, such as an enchanted book, dyed leather or a
//! map, is left out, so a level may draw fewer offers than vanilla's, as in Orewyn. Upgrade
//! path: run the function with `host:loot`.

use alloc::format;

use fallow_nbt::data_from_json;
use fallow_tags::Tags;
use orewyn::nbt_data::Tag;
use orewyn::prelude::*;
use serde_json::Value;

use super::{Merchant, Offer};

const DATA: &str = "data/minecraft";

/// The path of the file of `name`, such as `minecraft:farmer/level_1`, in `folder`.
fn path(folder: &str, name: &str) -> String {
    let name = name
        .trim_start_matches('#')
        .trim_start_matches("minecraft:");
    format!("{DATA}/{folder}/{name}.json")
}

fn parse(path: &str, bytes: &[u8]) -> Result<Value, Error> {
    serde_json::from_slice(bytes).map_err(|e| Error::new(format!("{path}: {e}")))
}

/// The offers that a villager of this job and type draws for `level`: as many as its set
/// says, none twice. `read` reads a file of the vanilla data, as
/// [`orewyn::vanilla_data::read`] does.
///
/// # Errors
///
/// When the set of the job and level, one of its tags or one of its trades does not parse,
/// or a tag does not read. A job and level with no set draws nothing.
pub fn draw(
    merchant: &Merchant,
    level: u32,
    read: impl Fn(&str) -> Result<Vec<u8>, Error>,
    random: &mut Random,
) -> Result<Vec<Offer>, Error> {
    let set = format!("{}/level_{level}", merchant.job());
    let set = path("trade_set", &set);
    // A job of a pack or a mod has no set in the vanilla data, so it draws nothing.
    let Ok(bytes) = read(&set) else {
        return Ok(Vec::new());
    };
    let set = parse(&set, &bytes)?;
    let amount = set.get("amount").and_then(Value::as_u64).unwrap_or(0);
    let mut tags = Tags::default();
    let named: Vec<&str> = match set.get("trades") {
        Some(Value::String(one)) => [one.as_str()].into(),
        Some(Value::Array(all)) => all.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    };
    while let Some(tag) = tags.missing(named.iter().copied()).map(String::from) {
        let file = read(&path("tags/villager_trade", &tag))?;
        tags.add(&tag, &file)
            .map_err(|e| Error::new(format!("{tag}: {e}")))?;
    }
    let mut left: Vec<Offer> = Vec::new();
    for name in named.iter().copied() {
        let members = if name.starts_with('#') {
            tags.members(name)
        } else {
            [name].into()
        };
        for trade in members {
            // A tag of a pack can name a trade that there is not.
            let file = path("villager_trade", trade);
            if let Ok(bytes) = read(&file) {
                left.extend(offer(&parse(&file, &bytes)?, &merchant.villager_type));
            }
        }
    }
    let mut drawn = Vec::new();
    while (drawn.len() as u64) < amount && !left.is_empty() {
        let at = usize::try_from(random.below(left.len() as u64)).unwrap_or(0);
        drawn.push(left.remove(at));
    }
    Ok(drawn)
}

/// The offer of a trade of the data, or `None` when villagers of `villager_type` do not
/// offer it or the rules cannot give it.
fn offer(trade: &Value, villager_type: &str) -> Option<Offer> {
    if trade.get("given_item_modifier").is_some() || !offered_by(trade, villager_type) {
        return None;
    }
    let number = |key, or| trade.get(key).and_then(Value::as_i64).unwrap_or(or);
    let int = |v: i64| i32::try_from(v).ok().map(Tag::Int);
    let multiplier = trade.get("reputation_discount").and_then(Value::as_f64);
    #[expect(clippy::cast_possible_truncation, reason = "vanilla reads a float")]
    let multiplier = multiplier.unwrap_or(0.0).max(0.0) as f32;
    let mut recipe = [
        ("buy", stack(trade.get("wants")?)?),
        ("sell", stack(trade.get("gives")?)?),
        ("uses", Tag::Int(0)),
        ("maxUses", int(number("max_uses", 4).max(1))?),
        ("rewardExp", Tag::Byte(1)),
        ("xp", int(number("xp", 1).max(0))?),
        ("specialPrice", Tag::Int(0)),
        ("priceMultiplier", Tag::Float(multiplier)),
        ("demand", Tag::Int(0)),
    ]
    .map(|(k, v)| (String::from(k), v))
    .into_iter()
    .collect::<alloc::collections::BTreeMap<_, _>>();
    if let Some(second) = trade.get("additional_wants") {
        recipe.insert("buyB".into(), stack(second)?);
    }
    Offer::read(&Tag::Compound(recipe))
}

fn offered_by(trade: &Value, villager_type: &str) -> bool {
    let Some(predicate) = trade.get("merchant_predicate") else {
        return true;
    };
    let types = predicate.pointer("/predicate/minecraft:predicates/minecraft:villager~1variant");
    match types {
        Some(Value::String(one)) => one == villager_type,
        Some(Value::Array(all)) => all.iter().any(|t| t.as_str() == Some(villager_type)),
        _ => false,
    }
}

/// A stack of a trade file, as an offer saves it.
fn stack(value: &Value) -> Option<Tag> {
    let id = value.get("id")?.as_str()?;
    let count = value.get("count").map_or(Some(1), Value::as_i64)?;
    let mut stack = alloc::collections::BTreeMap::from([
        (String::from("id"), Tag::String(id.into())),
        (String::from("count"), Tag::Int(i32::try_from(count).ok()?)),
    ]);
    if let Some(components) = value.get("components") {
        stack.insert("components".into(), data_from_json(components)?);
    }
    Some(Tag::Compound(stack))
}
