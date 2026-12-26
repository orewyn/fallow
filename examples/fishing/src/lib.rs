//! A plugin that takes the rules of fishing and not the plugin `fallow:fishing`.
//! `/spot <x> <y> <z>` asks how a bobber in that block would do: whether the
//! water is open and after how many ticks a fish bites.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::format;

use fallow_fishing::{Line, Sign, Spot, Surroundings, is_open_water};
use orewyn::prelude::*;

/// The most ticks that the answer looks ahead.
const PATIENCE: u32 = 6000;

/// The plugin of the example.
#[orewyn::plugin]
#[derive(Default)]
struct Spots {
    /// The spots asked about, so that each answer waits for its own fish.
    asked: u64,
}

/// What the block at `at` is to open water. A block that cannot be read, or a
/// waterlogged one, counts as closed.
fn spot(ctx: &mut Ctx, world: WorldHandle, at: [i32; 3]) -> Spot {
    let Ok(Some(state)) = ctx.block(world, at) else {
        return Spot::Other;
    };
    let name = ctx.block_state_name(state);
    name.ok()
        .and_then(|name| Spot::of(&name))
        .unwrap_or(Spot::Other)
}

#[orewyn::handlers]
impl Spots {
    #[orewyn::command("spot <x:int> <y:int> <z:int>")]
    fn spot(&mut self, ctx: &mut Ctx, cmd: &Command, x: i32, y: i32, z: i32) -> Result<(), Error> {
        let Some(player) = cmd.sender else {
            return Ok(());
        };
        let world = ctx.world("orewyn:world")?;
        let above = [x, y + 1, z];
        let around = Surroundings {
            in_water: spot(ctx, world, [x, y, z]) == Spot::Water,
            rain: ctx.weather(world)? != Weather::Clear,
            sky: ctx.light(world, &[above])?[0].is_none_or(|light| light.sky == 15),
        };
        let open = is_open_water([x, y, z], |at| spot(ctx, world, at));
        let mut line = Line::new(0);
        self.asked += 1;
        let mut random = Random::seeded(1, self.asked, 0);
        let bite = (1..PATIENCE).find(|_| line.tick(around, || open, &mut random) == Sign::Bite);
        let water = if open { "open water" } else { "no open water" };
        let fish = bite.map_or_else(
            || "no bite".into(),
            |ticks| format!("a bite after {ticks} ticks"),
        );
        ctx.tell(player, &format!("{water}, {fish}"))
    }
}
