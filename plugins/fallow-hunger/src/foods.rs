//! What the food and drink of vanilla feeds, copied from orewyn's `kernel/combat/foods.rs`.
//! orewyn gives the effects itself.

use crate::FoodData;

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
}

impl Food {
    const fn new(name: &'static str, nutrition: u32, saturation_modifier: f32) -> Self {
        Self {
            name,
            nutrition,
            saturation_modifier,
            always: false,
            ticks: 32,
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

    /// Whether a player may start eating it.
    #[must_use]
    pub fn edible(&self, food: &FoodData, creative: bool) -> bool {
        creative || self.always || food.food < 20
    }
}

const FOODS: &[Food] = &[
    Food::new("apple", 4, 0.3),
    Food::new("baked_potato", 5, 0.6),
    Food::new("beef", 3, 0.3),
    Food::new("beetroot", 1, 0.6),
    Food::new("beetroot_soup", 6, 0.6),
    Food::new("bread", 5, 0.6),
    Food::new("cake", 2, 0.1),
    Food::new("carrot", 3, 0.6),
    Food::new("chicken", 2, 0.3),
    Food::new("chorus_fruit", 4, 0.3).always(),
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
    Food::new("enchanted_golden_apple", 4, 1.2).always(),
    Food::new("glow_berries", 2, 0.1),
    Food::new("golden_apple", 4, 1.2).always(),
    Food::new("golden_carrot", 6, 1.2),
    Food::new("honey_bottle", 6, 0.1).always().ticks(40),
    Food::new("melon_slice", 2, 0.3),
    Food::new("milk_bucket", 0, 0.0).always(),
    Food::new("mushroom_stew", 6, 0.6),
    Food::new("mutton", 2, 0.3),
    Food::new("poisonous_potato", 2, 0.3),
    Food::new("porkchop", 3, 0.3),
    Food::new("potato", 1, 0.3),
    // A drink: its effects are the `potion_contents` of the stack, not of the item.
    Food::new("potion", 0, 0.0).always(),
    Food::new("pufferfish", 1, 0.1),
    Food::new("pumpkin_pie", 8, 0.3),
    Food::new("rabbit", 3, 0.3),
    Food::new("rabbit_stew", 10, 0.6),
    Food::new("rotten_flesh", 4, 0.1),
    Food::new("salmon", 2, 0.1),
    Food::new("spider_eye", 2, 0.8),
    // ponytail: the stew's effects are an item component; read it when items carry components.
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
