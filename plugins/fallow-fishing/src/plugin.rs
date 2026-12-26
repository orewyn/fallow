//! The plugin `fallow:fishing`, which this package and `plugins/fallow` compile.
//! It holds no rule: those are in the library. It takes the place of `vanilla:fishing`,
//! which the instance turns off.

use fallow_fishing::{Line, Sign, Spot, Surroundings, block_of, experience, is_open_water};
use orewyn::prelude::*;

/// The sight of a fish: splashes, wakes and the bite.
#[path = "plugin/show.rs"]
mod show;

/// The table of what a line brings up.
const TABLE: &str = "minecraft:gameplay/fishing";
/// The timer that runs every tick while a line is out.
const TIMER: &str = "lines";

/// The line of one player, from its cast until its bobber is gone.
struct Cast {
    player: PlayerHandle,
    /// Made at the first tick, which knows the Lure of the rod.
    line: Option<Line>,
    random: Random,
}

/// The plugin of the part. One copy looks after every world.
#[orewyn::plugin(id = "fallow:fishing")]
#[derive(Default)]
pub(crate) struct Fishing {
    casts: Vec<Cast>,
    /// The casts heard so far, so that each draws its own numbers.
    heard: u64,
}

#[orewyn::handlers(id = "fallow:fishing")]
impl Fishing {
    #[orewyn::react("orewyn:player/fish")]
    fn fished(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerFish>) {
        let player = r.event.player;
        match r.event.state {
            FishState::Cast => {
                // Fails only without the permission, which the manifest asks for.
                let _ = ctx.every(TIMER, 1);
                self.casts.retain(|c| c.player != player);
                self.heard += 1;
                self.casts.push(Cast {
                    player,
                    line: None,
                    random: ctx.random(self.heard),
                });
            }
            FishState::ReelIn | FishState::Miss => self.casts.retain(|c| c.player != player),
            FishState::Bite => {}
        }
    }

    #[orewyn::on_world("orewyn:world/player-left")]
    fn left(&mut self, _: &mut Ctx, event: &WorldEvent) {
        self.casts.retain(|c| c.player != event.player);
    }

    #[orewyn::timer]
    fn fish(&mut self, ctx: &mut Ctx, _name: &str) {
        // A line whose bobber is gone, or whose player cannot be asked, ends.
        self.casts
            .retain_mut(|cast| cast.tick(ctx).unwrap_or(false));
        if self.casts.is_empty() {
            let _ = ctx.cancel(TIMER);
        }
    }
}

/// What the block at `at` is to open water. A block that cannot be read, or a
/// waterlogged one, counts as closed.
fn spot(ctx: &mut Ctx, world: WorldHandle, at: [i32; 3]) -> Spot {
    let name = match ctx.block(world, at) {
        Ok(Some(state)) => ctx.block_state_name(state).ok(),
        _ => None,
    };
    name.and_then(|name| Spot::of(&name)).unwrap_or(Spot::Other)
}

impl Cast {
    /// One tick of the line; `false` when there is no bobber any more.
    fn tick(&mut self, ctx: &mut Ctx) -> Result<bool, Error> {
        let Some(bobber) = ctx.fishing_line(self.player)? else {
            return Ok(false);
        };
        let world = ctx.world_of(self.player)?;
        let [x, y, z] = block_of(bobber.position);
        let above = [x, y + 1, z];
        let around = Surroundings {
            in_water: bobber.water_depth > 0.0,
            rain: ctx.rains_at(world, &[above])?.first() == Some(&true),
            sky: ctx.light(world, &[above])?[0].is_none_or(|light| light.sky == 15),
        };
        let line = self
            .line
            .get_or_insert_with(|| Line::new(i32::try_from(bobber.lure).unwrap_or(i32::MAX)));
        let sign = line.tick(
            around,
            || is_open_water([x, y, z], |at| spot(ctx, world, at)),
            &mut self.random,
        );
        match sign {
            Sign::Nothing => {}
            Sign::Splash { angle, distance } => {
                show::splash(ctx, self, world, bobber.position, angle, distance)?;
            }
            Sign::Wake { angle, distance } => {
                show::wake(ctx, self, world, bobber.position, angle, distance)?;
            }
            Sign::Bite => {
                let open = line.is_open_water();
                let catch = ctx.roll_fishing(
                    world,
                    TABLE,
                    None,
                    i32::try_from(bobber.luck).unwrap_or(i32::MAX),
                    open,
                    bobber.position,
                )?;
                // A bite wears the rod by one, as vanilla does.
                ctx.bite(self.player, &catch, experience(&mut self.random), 1)?;
                show::bite(ctx, self, bobber.position)?;
            }
            Sign::GotAway => ctx.end_bite(self.player)?,
        }
        Ok(true)
    }
}
