//! The offers that a villager draws, and that what it saves reads back.

use orewyn::nbt_data::Tag;
use orewyn::prelude::*;

use super::{Merchant, draw};

fn compound<const N: usize>(entries: [(&str, Tag); N]) -> Tag {
    Tag::Compound(entries.map(|(k, v)| (k.into(), v)).into_iter().collect())
}

/// A farmer as vanilla and orewyn save one, with `offers` or none yet.
fn farmer(offers: Option<&[Tag]>) -> Tag {
    let data = compound([("profession", Tag::String("minecraft:farmer".into()))]);
    match offers {
        Some(recipes) => compound([
            ("VillagerData", data),
            (
                "Offers",
                compound([("Recipes", Tag::List(recipes.to_vec()))]),
            ),
        ]),
        None => compound([("VillagerData", data)]),
    }
}

/// A trade file, and the set of a farmer's first level that holds it.
fn files(path: &str) -> Result<Vec<u8>, Error> {
    let file = match path {
        "data/minecraft/trade_set/farmer/level_1.json" => {
            r#"{"amount":2,"trades":["minecraft:bread","minecraft:wheat"]}"#
        }
        "data/minecraft/villager_trade/bread.json" => {
            r#"{"wants":{"id":"minecraft:emerald"},"gives":{"id":"minecraft:bread","count":6}}"#
        }
        "data/minecraft/villager_trade/wheat.json" => {
            r#"{"wants":{"id":"minecraft:wheat","count":20},"gives":{"id":"minecraft:emerald"}}"#
        }
        _ => return Err(Error::new(String::from(path))),
    };
    Ok(file.as_bytes().to_vec())
}

fn drawn(merchant: &Merchant, level: u32) -> usize {
    let mut random = Random::seeded(0, 0, 0);
    let offers = draw(merchant, level, files, &mut random);
    offers.map_or(usize::MAX, |o| o.len())
}

#[test]
fn a_level_draws_as_many_offers_as_its_set_says() {
    let merchant = Merchant::read(&farmer(None));
    assert_eq!(merchant.as_ref().map(|m| drawn(m, 1)), Some(2));
    // A level with no set, as of a job of a pack, draws nothing.
    assert_eq!(merchant.as_ref().map(|m| drawn(m, 2)), Some(0));
}

/// The farmer with what it draws at its first use.
fn learnt() -> Option<Merchant> {
    let mut merchant = Merchant::read(&farmer(None))?;
    let mut random = Random::seeded(0, 0, 0);
    merchant.offers = draw(&merchant, 1, files, &mut random).ok();
    Some(merchant)
}

/// What `merchant` saves, merged into a farmer's data as the plugin merges it.
fn merged(merchant: &Merchant) -> Option<Tag> {
    let Tag::Compound(mut saved) = merchant.saved() else {
        return None;
    };
    // The profession is not saved again: the merge keeps the one that is there.
    if let Some(Tag::Compound(data)) = saved.get_mut("VillagerData") {
        let profession = Tag::String("minecraft:farmer".into());
        data.insert("profession".into(), profession);
    }
    Some(Tag::Compound(saved))
}

#[test]
fn what_a_villager_saves_reads_back_with_its_offers() {
    let merchant = learnt();
    let saved = merchant.as_ref().and_then(merged);
    assert_eq!(saved.and_then(|s| Merchant::read(&s)), merchant);
    assert!(merchant.is_some_and(|m| m.offers.is_some_and(|o| o.len() == 2)));
}

#[test]
fn a_saved_offer_keeps_the_keys_that_the_rules_do_not_read() {
    let stack = |id: &str| compound([("id", Tag::String(id.into()))]);
    let recipe = compound([
        ("buy", stack("minecraft:wheat")),
        ("sell", stack("minecraft:emerald")),
        ("uses", Tag::Int(3)),
        ("of_a_pack", Tag::Byte(1)),
    ]);
    let merchant = Merchant::read(&farmer(Some(core::slice::from_ref(&recipe))));
    let offers = merchant.and_then(|m| m.offers);
    let kept: Option<Vec<Tag>> = offers.map(|o| o.iter().map(super::Offer::saved).collect());
    assert_eq!(kept, Some([recipe].into()));
}
