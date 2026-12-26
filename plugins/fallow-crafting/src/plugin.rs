//! The plugin `fallow:crafting`, which this package and `plugins/fallow` compile.
//! It holds no rule: those are in the library. So far it runs brewing stands and
//! furnaces.

use fallow_crafting::{Brewing, Furnace, Smelting};
use orewyn::blocks::{Brewed, Level, Smelted};
use orewyn::prelude::*;
use orewyn::vanilla_data;

/// Where vanilla's brewing recipes are.
const RECIPES: &str = "data/minecraft/recipe/brewing";
/// Where every other recipe is.
const ALL_RECIPES: &str = "data/minecraft/recipe";
/// Where the item tags are.
const ITEM_TAGS: &str = "data/minecraft/tags/item";
/// The ticks of a brew.
const BREW_TICKS: u16 = 400;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:crafting")]
#[derive(Default)]
pub(crate) struct Crafting {
    brewing: Brewing,
    smelting: Smelting,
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

#[orewyn::handlers(id = "fallow:crafting")]
impl Crafting {
    #[orewyn::start]
    fn start(&mut self, _: &mut Ctx) -> Result<(), Error> {
        self.brewing = recipes()?;
        self.smelting = cooking()?;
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
}
