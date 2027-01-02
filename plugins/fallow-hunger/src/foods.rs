//! The food and drink of vanilla: what it feeds, and what else it does.

use orewyn::prelude::*;

use crate::FoodData;

/// What a food does besides feeding.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FoodEffect {
    /// Gives effects (effect, amplifier, ticks), all or none, with this chance.
    Give(f32, &'static [(&'static str, u8, i32)]),
    /// Removes one effect.
    Remove(&'static str),
    /// Removes every effect.
    Clear,
    /// Moves to a random place in a cube this wide, and cools down for a second.
    Teleport(f32),
}

impl FoodEffect {
    /// Does it to `player`. `roll` is a uniform number in `0..1`.
    ///
    /// # Errors
    ///
    /// The handle is stale, or `host:players/change` is missing.
    pub fn apply(self, ctx: &mut Ctx, player: PlayerHandle, roll: f32) -> Result<(), Error> {
        match self {
            Self::Give(chance, effects) if roll < chance => {
                for &(effect, amplifier, ticks) in effects {
                    ctx.add_effect(player, effect, amplifier, ticks, true)?;
                }
                Ok(())
            }
            Self::Give(..) => Ok(()),
            Self::Remove(effect) => ctx.remove_effect(player, effect),
            Self::Clear => ctx.clear_effects(player),
            Self::Teleport(diameter) => {
                crate::chorus::scatter(ctx, player, diameter, u64::from(roll.to_bits()))?;
                Ok(())
            }
        }
    }
}

/// One food or drink.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Food {
    /// The item ID without `minecraft:`; `cake` is one slice of the block.
    pub name: &'static str,
    /// Food points.
    pub nutrition: u32,
    /// Saturation gained is `nutrition * this * 2`.
    pub saturation_modifier: f32,
    /// Edible with a full food bar.
    pub always: bool,
    /// Ticks of use before it is consumed.
    pub ticks: u32,
    /// Side effects. `[plugin.items]` of the manifest claims each food that has one, or
    /// Orewyn gives it too.
    pub effect: Option<FoodEffect>,
}

impl Food {
    const fn new(name: &'static str, nutrition: u32, saturation_modifier: f32) -> Self {
        Self {
            name,
            nutrition,
            saturation_modifier,
            always: false,
            ticks: 32,
            effect: None,
        }
    }

    const fn always(mut self) -> Self {
        self.always = true;
        self
    }

    const fn ticks(mut self, ticks: u32) -> Self {
        self.ticks = ticks;
        self
    }

    const fn with(mut self, effect: FoodEffect) -> Self {
        self.effect = Some(effect);
        self
    }

    /// Whether a player may start eating it.
    #[must_use]
    pub fn edible(&self, food: &FoodData, creative: bool) -> bool {
        creative || self.always || food.food < 20
    }
}

use FoodEffect::{Clear, Give, Remove, Teleport};

const FOODS: &[Food] = &[
    Food::new("apple", 4, 0.3),
    Food::new("baked_potato", 5, 0.6),
    Food::new("beef", 3, 0.3),
    Food::new("beetroot", 1, 0.6),
    Food::new("beetroot_soup", 6, 0.6),
    Food::new("bread", 5, 0.6),
    Food::new("cake", 2, 0.1),
    Food::new("carrot", 3, 0.6),
    Food::new("chicken", 2, 0.3).with(Give(0.3, &[("hunger", 0, 600)])),
    Food::new("chorus_fruit", 4, 0.3)
        .always()
        .with(Teleport(16.0)),
    Food::new("cod", 2, 0.1),
    Food::new("cooked_beef", 8, 0.8),
    Food::new("cooked_chicken", 6, 0.6),
    Food::new("cooked_cod", 5, 0.6),
    Food::new("cooked_mutton", 6, 0.8),
    Food::new("cooked_porkchop", 8, 0.8),
    Food::new("cooked_rabbit", 5, 0.6),
    Food::new("cooked_salmon", 6, 0.8),
    Food::new("cookie", 2, 0.1),
    Food::new("dried_kelp", 1, 0.3).ticks(16),
    Food::new("enchanted_golden_apple", 4, 1.2)
        .always()
        .with(Give(
            1.0,
            &[
                ("regeneration", 1, 400),
                ("resistance", 0, 6000),
                ("fire_resistance", 0, 6000),
                ("absorption", 3, 2400),
            ],
        )),
    Food::new("glow_berries", 2, 0.1),
    Food::new("golden_apple", 4, 1.2).always().with(Give(
        1.0,
        &[("regeneration", 1, 100), ("absorption", 0, 2400)],
    )),
    Food::new("golden_carrot", 6, 1.2),
    Food::new("honey_bottle", 6, 0.1)
        .always()
        .ticks(40)
        .with(Remove("poison")),
    Food::new("melon_slice", 2, 0.3),
    Food::new("milk_bucket", 0, 0.0).always().with(Clear),
    Food::new("mushroom_stew", 6, 0.6),
    Food::new("mutton", 2, 0.3),
    Food::new("poisonous_potato", 2, 0.3).with(Give(0.6, &[("poison", 0, 100)])),
    Food::new("porkchop", 3, 0.3),
    Food::new("potato", 1, 0.3),
    // A drink: its effects are the `potion_contents` of the stack, not of the item.
    Food::new("potion", 0, 0.0).always(),
    Food::new("pufferfish", 1, 0.1).with(Give(
        1.0,
        &[("poison", 1, 1200), ("hunger", 2, 300), ("nausea", 0, 300)],
    )),
    Food::new("pumpkin_pie", 8, 0.3),
    Food::new("rabbit", 3, 0.3),
    Food::new("rabbit_stew", 10, 0.6),
    Food::new("rotten_flesh", 4, 0.1).with(Give(0.8, &[("hunger", 0, 600)])),
    Food::new("salmon", 2, 0.1),
    Food::new("spider_eye", 2, 0.8).with(Give(1.0, &[("poison", 0, 100)])),
    // Its effects are those of the stack, not of the item: see `stew.rs`.
    Food::new("suspicious_stew", 6, 0.6).always(),
    Food::new("sweet_berries", 2, 0.1),
    Food::new("tropical_fish", 1, 0.1),
];

/// The food with this item ID, with or without `minecraft:`.
#[must_use]
pub fn food(id: &str) -> Option<&'static Food> {
    let name = id.strip_prefix("minecraft:").unwrap_or(id);
    let index = FOODS.binary_search_by(|f| f.name.cmp(name)).ok()?;
    FOODS.get(index)
}

#[cfg(test)]
mod tests {
    use super::FOODS;

    #[test]
    fn the_manifest_claims_each_food_with_an_effect_as_it_is_eaten() {
        let manifest = include_str!("../orewyn.toml");
        let claims = manifest.split("[plugin.items]").nth(1).unwrap_or_default();
        let mut with_effect = 0;
        // A suspicious stew holds its effects in the stack.
        let gives = |f: &&super::Food| f.effect.is_some() || f.name == "suspicious_stew";
        for food in FOODS.iter().filter(gives) {
            let claim = alloc::format!(
                "\n\"minecraft:{}\" = {{ ticks = {}, needs-hunger = {} }}",
                food.name,
                food.ticks,
                !food.always
            );
            assert!(claims.contains(&claim), "missing {claim}");
            with_effect += 1;
        }
        // And the ominous bottle, which is no food.
        let bottle = "\n\"minecraft:ominous_bottle\" = { ticks = 32, needs-hunger = false }";
        assert!(claims.contains(bottle), "missing {bottle}");
        assert_eq!(claims.matches("\n\"minecraft:").count(), with_effect + 1);
    }
}
