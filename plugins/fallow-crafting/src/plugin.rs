//! The plugin `fallow:crafting`, which this package and `plugins/fallow` compile.
//! It holds no rule: those are in the library. It runs brewing stands, furnaces, campfires,
//! enchanting tables, smithing tables, anvils, grindstones, looms, cartography tables, beacons and
//! conduits, and it turns on vanilla's grid and stonecutter recipes.

use fallow_crafting::{Brewing, Enchanting, Furnace};
use orewyn::blocks::{
    Beacon, Brewed, Charted, EnchantOffer, Forged, Forging, Gift, Ground, Level, Nearby, Smelted,
};
use orewyn::prelude::*;

#[path = "plugin/hunt.rs"]
mod hunt;
#[path = "plugin/load.rs"]
mod load;

/// The ticks of a brew.
const BREW_TICKS: u16 = 400;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:crafting")]
#[derive(Default)]
pub(crate) struct Crafting {
    brewing: Brewing,
    recipes: load::Recipes,
    enchanting: Enchanting,
}

#[orewyn::handlers(id = "fallow:crafting")]
impl Crafting {
    #[orewyn::start]
    fn start(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        self.brewing = load::brewing()?;
        self.enchanting = load::enchantments(ctx)?;
        Ok(())
    }

    /// Vanilla's grid and stonecutter recipes, which the instance reads from its data. They
    /// stay vanilla's, so other plugins remove and replace them.
    #[orewyn::react("orewyn:recipe/load")]
    #[allow(clippy::unused_self, reason = "the SDK calls a handler on the plugin")]
    fn recipes(&mut self, ctx: &mut Ctx, _: &Reaction<'_, RecipeLoad>) {
        for kind in ["crafting", "stonecutting"] {
            if let Err(why) = ctx.turn_on_vanilla_recipes(kind) {
                ctx.warn(why.message());
            }
        }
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
        // The recipes of the instance first, so that those of other plugins work and win
        // over vanilla's, which the instance does not hold: the data has vanilla's.
        let added = ctx.cooking_recipe(furnace.cooker(), input.id());
        let added = added.unwrap_or_else(|why| {
            ctx.warn(why.message());
            None
        });
        added.or_else(|| {
            let (smelting, _) = self.recipes.get(ctx);
            smelting.smelted(furnace, input.id())
        })
    }

    #[orewyn::smith]
    fn smith(
        &mut self,
        ctx: &mut Ctx,
        _: &mut Level<'_>,
        _: BlockPos,
        items: &[Option<Item>; 3],
    ) -> Option<Item> {
        let (_, smithing) = self.recipes.get(ctx);
        if let [_, _, Some(addition)] = items {
            load::learn_material(ctx, smithing, addition.id());
        }
        smithing.smith(items)
    }

    #[orewyn::forge]
    fn forge(
        &mut self,
        ctx: &mut Ctx,
        _: &mut Level<'_>,
        _: BlockPos,
        on: &Forging,
    ) -> Option<Forged> {
        load::learn(ctx, &mut self.enchanting, on.input.id());
        self.enchanting
            .forge(&on.input, on.addition.as_ref(), &on.name, on.creative)
    }

    #[orewyn::grind]
    fn grind(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        items: &[Option<Item>; 2],
    ) -> Option<Ground> {
        for item in items.iter().flatten() {
            load::learn(ctx, &mut self.enchanting, item.id());
        }
        self.enchanting.grind(items, &mut level.random(at))
    }

    #[orewyn::weave]
    #[allow(clippy::unused_self, reason = "the SDK calls a handler on the plugin")]
    fn weave(
        &mut self,
        _: &mut Ctx,
        _: &mut Level<'_>,
        _: BlockPos,
        items: &[Option<Item>; 3],
        pattern: &str,
    ) -> Option<Item> {
        fallow_crafting::weave(items, pattern)
    }

    #[orewyn::chart]
    #[allow(clippy::unused_self, reason = "the SDK calls a handler on the plugin")]
    fn chart(
        &mut self,
        _: &mut Ctx,
        _: &mut Level<'_>,
        _: BlockPos,
        items: &[Option<Item>; 2],
    ) -> Option<Charted> {
        fallow_crafting::chart(items[1].as_ref()?)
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
        load::learn(ctx, &mut self.enchanting, item.id());
        let shelves = self.enchanting.bookshelves(|[x, y, z]| {
            let state = level.get(BlockPos::new(at.x + x, at.y + y, at.z + z))?;
            ctx.block_state_name(state).ok()
        });
        self.enchanting.offers(item, seed.cast_signed(), shelves)
    }

    #[orewyn::beacon]
    #[allow(clippy::unused_self, reason = "the SDK calls a handler on the plugin")]
    fn beacon(
        &mut self,
        _: &mut Ctx,
        _: &mut Level<'_>,
        at: BlockPos,
        beacon: &Beacon,
        near: &[Nearby],
    ) -> Vec<Gift> {
        fallow_crafting::beacon_gifts(at, beacon, near)
    }

    #[orewyn::conduit]
    #[allow(clippy::unused_self, reason = "the SDK calls a handler on the plugin")]
    fn conduit(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        frame: u8,
        near: &[Nearby],
    ) -> Vec<Gift> {
        if let Err(why) = hunt::hunt(ctx, level, at, frame) {
            ctx.warn(why.message());
        }
        fallow_crafting::conduit_gifts(at, frame, near)
    }
}
