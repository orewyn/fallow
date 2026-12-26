//! The plugin `fallow:crafting`, which this package and `plugins/fallow` compile.
//! It holds no rule: those are in the library. So far it runs brewing stands.

use fallow_crafting::Brewing;
use orewyn::blocks::{Brewed, Level};
use orewyn::prelude::*;
use orewyn::vanilla_data;

/// Where vanilla's brewing recipes are.
const RECIPES: &str = "data/minecraft/recipe/brewing";
/// The ticks of a brew.
const BREW_TICKS: u16 = 400;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:crafting")]
#[derive(Default)]
pub(crate) struct Crafting {
    brewing: Brewing,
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

#[orewyn::handlers(id = "fallow:crafting")]
impl Crafting {
    #[orewyn::start]
    fn start(&mut self, _: &mut Ctx) -> Result<(), Error> {
        self.brewing = recipes()?;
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
}
