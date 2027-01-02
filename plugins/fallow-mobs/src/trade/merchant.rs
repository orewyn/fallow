//! What a villager keeps of its trade, as its saved data holds it.

use orewyn::nbt_data::Tag;
use orewyn::prelude::*;

/// The experience that a villager needs to leave each level, from level 1.
const NEXT_LEVEL_XP: [i32; 4] = [10, 70, 150, 250];
/// The offers that a trade screen holds.
const MOST_OFFERS: usize = 64;

type Compound = alloc::collections::BTreeMap<String, Tag>;

/// One offer, as vanilla saves it. It keeps the keys that the rules do not read.
#[derive(Debug, Clone, PartialEq)]
pub struct Offer(Compound);

fn number(of: &Compound, key: &str, or: i32) -> i32 {
    match of.get(key) {
        Some(Tag::Byte(v)) => i32::from(*v),
        Some(Tag::Short(v)) => i32::from(*v),
        Some(Tag::Int(v)) => *v,
        _ => or,
    }
}

fn text<'a>(of: &'a Compound, key: &str, or: &'a str) -> &'a str {
    match of.get(key) {
        Some(Tag::String(v)) => v,
        _ => or,
    }
}

fn compound<'a>(of: &'a Compound, key: &str) -> Option<&'a Compound> {
    match of.get(key) {
        Some(Tag::Compound(v)) => Some(v),
        _ => None,
    }
}

/// The stack at `key`: `{id, count, components}`.
fn item(of: &Compound, key: &str) -> Option<MenuItem> {
    let stack = compound(of, key)?;
    let id = text(stack, "id", "");
    if id.is_empty() {
        return None;
    }
    let count = u8::try_from(number(stack, "count", 1)).ok()?;
    let mut item = MenuItem::new(id).count(count);
    for (component, value) in compound(stack, "components").into_iter().flatten() {
        item = item.component(component, value.clone());
    }
    Some(item)
}

impl Offer {
    /// The offer that `recipe`, an entry of `Offers.Recipes`, holds. `None` with no
    /// `buy` or no `sell`.
    #[must_use]
    pub fn read(recipe: &Tag) -> Option<Self> {
        let Tag::Compound(recipe) = recipe else {
            return None;
        };
        item(recipe, "buy")?;
        item(recipe, "sell")?;
        Some(Self(recipe.clone()))
    }

    /// The recipe to save.
    #[must_use]
    pub fn saved(&self) -> Tag {
        Tag::Compound(self.0.clone())
    }

    /// How often it was taken since the last restock.
    #[must_use]
    pub fn uses(&self) -> i32 {
        number(&self.0, "uses", 0)
    }

    /// What one trade of it gives. `None` for a count that no stack has.
    #[must_use]
    pub fn sold(&self) -> Option<Item> {
        item(&self.0, "sell")
    }

    /// The offer on a trade screen.
    #[must_use]
    pub fn on_screen(&self) -> Option<Trade> {
        let count = |key, or| u32::try_from(number(&self.0, key, or)).unwrap_or(0);
        let multiplier = match self.0.get("priceMultiplier") {
            Some(Tag::Float(f)) => *f,
            _ => 0.0,
        };
        let mut trade = Trade::new(item(&self.0, "buy")?, item(&self.0, "sell")?)
            .uses(count("uses", 0), count("maxUses", 4))
            .xp(count("xp", 1))
            .price(
                number(&self.0, "demand", 0),
                multiplier,
                number(&self.0, "specialPrice", 0),
            );
        if let Some(second) = item(&self.0, "buyB") {
            trade = trade.second(second);
        }
        Some(trade)
    }
}

/// What trades of one click give.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Taken {
    /// The experience that drops as orbs.
    pub experience: u32,
    /// The first level that the villager reached, or one above the last when it reached
    /// none. Draw the offers of each level from it to the level of the villager.
    pub first_new_level: u32,
}

/// The trade of a villager.
#[derive(Debug, Clone, PartialEq)]
pub struct Merchant {
    /// Such as `minecraft:farmer`.
    pub profession: String,
    /// The village it comes from, such as `minecraft:plains`.
    pub villager_type: String,
    /// 1 to 5.
    pub level: u32,
    /// Its experience.
    pub xp: i32,
    /// Whether it is a child, which does not trade.
    pub baby: bool,
    /// Its offers; `None` until it was asked for them once.
    pub offers: Option<Vec<Offer>>,
}

impl Merchant {
    /// The trade in the data of a villager. `None` with no `VillagerData`, or with an offer
    /// that does not read, which then stays as it is.
    #[must_use]
    pub fn read(entity: &Tag) -> Option<Self> {
        let Tag::Compound(entity) = entity else {
            return None;
        };
        let data = compound(entity, "VillagerData")?;
        let offers = match compound(entity, "Offers") {
            Some(offers) => Some(match offers.get("Recipes") {
                Some(Tag::List(recipes)) => {
                    recipes.iter().map(Offer::read).collect::<Option<_>>()?
                }
                _ => Vec::new(),
            }),
            None => None,
        };
        Some(Self {
            profession: text(data, "profession", "minecraft:none").into(),
            villager_type: text(data, "type", "minecraft:plains").into(),
            level: u32::try_from(number(data, "level", 1).clamp(1, 5)).unwrap_or(1),
            xp: number(entity, "Xp", 0),
            baby: number(entity, "Age", 0) < 0,
            offers,
        })
    }

    /// What to merge into the data of the villager: its level, experience and offers.
    #[must_use]
    pub fn saved(&self) -> Tag {
        let level = i32::try_from(self.level).unwrap_or(1);
        let mut entity = Compound::from([
            (
                "VillagerData".into(),
                Tag::Compound(Compound::from([("level".into(), Tag::Int(level))])),
            ),
            ("Xp".into(), Tag::Int(self.xp)),
        ]);
        if let Some(offers) = &self.offers {
            let recipes = Tag::List(offers.iter().map(Offer::saved).collect());
            let offers = Compound::from([("Recipes".into(), recipes)]);
            entity.insert("Offers".into(), Tag::Compound(offers));
        }
        Tag::Compound(entity)
    }

    /// Whether it has a job that trades.
    #[must_use]
    pub fn trades(&self) -> bool {
        !matches!(
            self.profession.as_str(),
            "minecraft:none" | "minecraft:nitwit"
        )
    }

    /// Its job without the namespace, such as `farmer`.
    #[must_use]
    pub fn job(&self) -> &str {
        self.profession.trim_start_matches("minecraft:")
    }

    /// The trade screen, or `None` when it has no offer to show.
    #[must_use]
    pub fn menu(&self) -> Option<TradeMenu> {
        let mut title: String = self.job().into();
        if let Some(first) = title.get_mut(..1) {
            first.make_ascii_uppercase();
        }
        let level = u8::try_from(self.level).unwrap_or(1);
        let xp = u32::try_from(self.xp).unwrap_or(0);
        let mut offers = self
            .offers
            .iter()
            .flatten()
            .filter_map(Offer::on_screen)
            .take(MOST_OFFERS)
            .peekable();
        offers.peek()?;
        let menu = TradeMenu::new(Text::plain(title)).level(level, xp);
        Some(offers.fold(menu, TradeMenu::trade))
    }

    /// Takes the offer at `index` `times` times: its uses, the experience of the villager
    /// and its level. `None` with no such offer.
    pub fn take(&mut self, index: usize, times: u16, random: &mut Random) -> Option<Taken> {
        let first_new_level = self.level + 1;
        let offer = self.offers.as_mut()?.get_mut(index)?;
        let uses = offer.uses().saturating_add(times.into());
        offer.0.insert("uses".into(), Tag::Int(uses));
        let xp = number(&offer.0, "xp", 1);
        let rewards = number(&offer.0, "rewardExp", 1) != 0;
        let mut experience = 0;
        for _ in 0..times {
            self.xp = self.xp.saturating_add(xp);
            let mut points = 3 + u32::try_from(random.below(4)).unwrap_or(0);
            if self.levels_up() {
                self.level += 1;
                points += 5;
            }
            if rewards {
                experience += points;
            }
        }
        Some(Taken {
            experience,
            first_new_level,
        })
    }

    fn levels_up(&self) -> bool {
        let next = self
            .level
            .checked_sub(1)
            .and_then(|i| NEXT_LEVEL_XP.get(usize::try_from(i).ok()?));
        next.is_some_and(|need| self.xp >= *need)
    }
}
