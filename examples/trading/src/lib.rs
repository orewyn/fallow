//! A plugin with a shop of its own, which takes the trade rules of fallow and not the plugin
//! `fallow:mobs/villager`. `/shop <x> <y> <z>` puts a shopkeeper there, who sells what a
//! novice farmer of the game sells.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use fallow_mobs::{Merchant, draw};
use orewyn::prelude::*;
use orewyn::vanilla_data;

/// The number of the shopkeeper and of its screen.
const SHOP: u32 = 1;

/// The plugin of the example.
#[orewyn::plugin]
#[derive(Default)]
struct Shop {
    merchant: Option<Merchant>,
}

/// A novice farmer of the plains with the offers that it draws.
fn farmer(ctx: &mut Ctx) -> Result<Merchant, Error> {
    let mut merchant = Merchant {
        profession: "minecraft:farmer".into(),
        villager_type: "minecraft:plains".into(),
        level: 1,
        xp: 0,
        baby: false,
        offers: None,
    };
    let mut random = ctx.random(SHOP.into());
    merchant.offers = Some(draw(&merchant, 1, vanilla_data::read, &mut random)?);
    Ok(merchant)
}

#[orewyn::handlers]
impl Shop {
    #[orewyn::command("shop <x:int> <y:int> <z:int>")]
    fn shop(&mut self, ctx: &mut Ctx, _: &Command, x: i32, y: i32, z: i32) -> Result<(), Error> {
        let world = ctx.world("orewyn:world")?;
        let at = [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5];
        self.merchant = Some(farmer(ctx)?);
        ctx.spawn_mob(world, SHOP, "villager", at, [0.0, 0.0], 20.0, None)
    }

    #[orewyn::react("orewyn:player/interact-entity")]
    fn used(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerInteractEntity>) -> Result<(), Error> {
        let HitTarget::Entity(e) = &r.event.target else {
            return Ok(());
        };
        let ours = e.plugin == "example:trading" && e.number == SHOP;
        match self.merchant.as_ref().and_then(Merchant::menu) {
            Some(menu) if ours => ctx.open_trades(r.event.player, SHOP, SHOP, &menu),
            _ => Ok(()),
        }
    }

    #[orewyn::react("orewyn:player/menu-trade")]
    fn traded(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerMenuTrade>) -> Result<(), Error> {
        let bought = &r.event;
        let mut random = ctx.random(bought.seq);
        let Some(merchant) = self.merchant.as_mut() else {
            return Ok(());
        };
        if bought.plugin != "example:trading"
            || merchant
                .take(bought.offer.into(), bought.times, &mut random)
                .is_none()
        {
            return Ok(());
        }
        match merchant.menu() {
            Some(menu) => ctx.open_trades(bought.player, SHOP, SHOP, &menu),
            None => Ok(()),
        }
    }
}
