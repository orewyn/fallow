//! A plugin that takes the loot of structure chests and not the plugin
//! `fallow:loot`. `/stock <x> <y> <z>` fills the chest there before anyone
//! opens it, such as the supply chest of an arena, and `/peek <x> <y> <z>`
//! says what it holds.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use core::fmt::Write as _;

use fallow_loot::fill_chest;
use orewyn::prelude::*;

/// The plugin of the example.
#[orewyn::plugin]
#[derive(Default)]
struct Stock;

#[orewyn::handlers]
impl Stock {
    #[orewyn::command("stock <x:int> <y:int> <z:int>")]
    #[allow(clippy::unused_self, reason = "the SDK calls a handler on the plugin")]
    fn stock(&mut self, ctx: &mut Ctx, cmd: &Command, x: i32, y: i32, z: i32) -> Result<(), Error> {
        let world = ctx.world("orewyn:world")?;
        let filled = fill_chest(ctx, world, [x, y, z])?;
        let Some(player) = cmd.sender else {
            return Ok(());
        };
        ctx.tell(player, if filled { "stocked" } else { "no loot there" })
    }

    #[orewyn::command("peek <x:int> <y:int> <z:int>")]
    #[allow(clippy::unused_self, reason = "the SDK calls a handler on the plugin")]
    fn peek(&mut self, ctx: &mut Ctx, cmd: &Command, x: i32, y: i32, z: i32) -> Result<(), Error> {
        let Some(player) = cmd.sender else {
            return Ok(());
        };
        let world = ctx.world("orewyn:world")?;
        let held = ctx.container(world, BlockPos { x, y, z })?;
        let mut said = String::from("holds");
        for (slot, item) in held.slots {
            let enchanted = ["minecraft:enchantments", "minecraft:stored_enchantments"]
                .iter()
                .any(|c| item.get(c).is_some());
            let mark = if enchanted { "*" } else { "" };
            // Writing to a `String` cannot fail.
            let _ = write!(said, " {slot}:{}{mark}:{}", item.id(), item.amount());
        }
        ctx.tell(player, &said)
    }
}
