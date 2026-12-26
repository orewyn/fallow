//! The plugin `fallow:crafting`, which this package and `plugins/fallow` compile.
//! It holds no rule: those are in the library. So far it runs brewing stands, furnaces
//! and enchanting tables.

use fallow_crafting::{Brewing, Enchanting, Furnace, Registry, Smelting};
use orewyn::blocks::{Brewed, EnchantOffer, Level, Smelted};
use orewyn::prelude::*;
use orewyn::vanilla_data;

/// Where vanilla's brewing recipes are.
const RECIPES: &str = "data/minecraft/recipe/brewing";
/// Where every other recipe is.
const ALL_RECIPES: &str = "data/minecraft/recipe";
/// Where the item tags are.
const ITEM_TAGS: &str = "data/minecraft/tags/item";
/// Where the enchantments are.
const ENCHANTMENTS: &str = "data/minecraft/enchantment";
/// Where every tag is, by registry.
const TAGS: &str = "data/minecraft/tags";
/// Where the default components of every item are.
const ITEM_REPORTS: &str = "reports/items";
/// The ticks of a brew.
const BREW_TICKS: u16 = 400;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:crafting")]
#[derive(Default)]
pub(crate) struct Crafting {
    brewing: Brewing,
    smelting: Smelting,
    enchanting: Enchanting,
}

/// Reads every brewing recipe of the data.
fn recipes() -> Result<Brewing, Error> {
    let mut brewing = Brewing::default();
    for name in vanilla_data::list(RECIPES)? {
        let file = vanilla_data::read(&alloc::format!("{RECIPES}/{name}"))?;
        brewing
            .add(&file)
            .map_err(|e| Error::from(alloc::format!("{name}: {e}")))?;
    }
    Ok(brewing)
}

/// Reads every cooking recipe of the data, and the item tags that they name.
fn cooking() -> Result<Smelting, Error> {
    let mut smelting = Smelting::default();
    let bad = |name: &str, e| Error::from(alloc::format!("{name}: {e}"));
    for name in vanilla_data::list(ALL_RECIPES)? {
        if name.ends_with('/') {
            continue;
        }
        let file = vanilla_data::read(&alloc::format!("{ALL_RECIPES}/{name}"))?;
        smelting.add(&file).map_err(|e| bad(&name, e))?;
    }
    while let Some(tag) = smelting.missing_tag().map(String::from) {
        let name = tag.trim_start_matches("#minecraft:");
        let file = vanilla_data::read(&alloc::format!("{ITEM_TAGS}/{name}.json"))?;
        smelting.add_tag(&tag, &file).map_err(|e| bad(&tag, e))?;
    }
    Ok(smelting)
}

/// Reads every enchantment of the data, and the tags that they and the table name.
fn enchantments() -> Result<Enchanting, Error> {
    let mut table = Enchanting::default();
    let bad = |name: &str, e| Error::from(alloc::format!("{name}: {e}"));
    for name in vanilla_data::list(ENCHANTMENTS)? {
        if let Some(short) = name.strip_suffix(".json") {
            let file = vanilla_data::read(&alloc::format!("{ENCHANTMENTS}/{name}"))?;
            let id = alloc::format!("minecraft:{short}");
            table
                .add_enchantment(&id, &file)
                .map_err(|e| bad(&name, e))?;
        }
    }
    while let Some((registry, tag)) = table.missing_tag() {
        let tag = String::from(tag);
        let folder = match registry {
            Registry::Block => "block",
            Registry::Enchantment => "enchantment",
            Registry::Item => "item",
        };
        let name = tag.trim_start_matches("#minecraft:");
        let file = vanilla_data::read(&alloc::format!("{TAGS}/{folder}/{name}.json"))?;
        table
            .add_tag(registry, &tag, &file)
            .map_err(|e| bad(&tag, e))?;
    }
    Ok(table)
}

impl Crafting {
    /// Reads the report of `item` the first time it is on a table. An item that vanilla
    /// does not have has no report and gets no offers.
    fn learn(&mut self, ctx: &mut Ctx, item: &str) {
        if self.enchanting.has_item(item) {
            return;
        }
        let Some(name) = item.strip_prefix("minecraft:") else {
            return;
        };
        let path = alloc::format!("{ITEM_REPORTS}/{name}.json");
        let added = vanilla_data::read(&path).and_then(|file| {
            let added = self.enchanting.add_item(item, &file);
            added.map_err(|e| Error::from(alloc::format!("{path}: {e}")))
        });
        if let Err(why) = added {
            ctx.warn(why.message());
        }
    }
}

#[orewyn::handlers(id = "fallow:crafting")]
impl Crafting {
    #[orewyn::start]
    fn start(&mut self, _: &mut Ctx) -> Result<(), Error> {
        self.brewing = recipes()?;
        self.smelting = cooking()?;
        self.enchanting = enchantments()?;
        Ok(())
    }

    #[orewyn::brew]
    fn brew(
        &mut self,
        _: &mut Ctx,
        _: &mut Level<'_>,
        _: BlockPos,
        ingredient: &Item,
        bottles: &[Option<Item>; 3],
    ) -> Option<Brewed> {
        Some(Brewed {
            bottles: self.brewing.brew(ingredient, bottles)?,
            time: BREW_TICKS,
        })
    }

    #[orewyn::smelt]
    fn smelt(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        input: &Item,
    ) -> Option<Smelted> {
        let state = level.get(at)?;
        let furnace = Furnace::of(&ctx.block_state_name(state).ok()?)?;
        let cooked = self.smelting.cook(furnace, input.id())?;
        Some(Smelted {
            becomes: Item::new(&cooked.item).count(cooked.count),
            time: cooked.time,
            experience: cooked.experience,
        })
    }

    #[orewyn::enchant_offers]
    fn enchant_offers(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        _: PlayerHandle,
        item: &Item,
        seed: u32,
    ) -> [Option<EnchantOffer>; 3] {
        self.learn(ctx, item.id());
        let shelves = self.enchanting.bookshelves(|[x, y, z]| {
            let state = level.get(BlockPos::new(at.x + x, at.y + y, at.z + z))?;
            ctx.block_state_name(state).ok()
        });
        self.enchanting.offers(item, seed.cast_signed(), shelves)
    }
}
