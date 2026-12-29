//! The hooks of fire and lava.

use fallow_blocks::{View, apply};
use fallow_world_gen::running::{Data, World};
use orewyn::blocks::Level;
use orewyn::chunks::behaviour::BlockView as _;
use orewyn::chunks::game_rules::FIRE_SPREAD_RADIUS_AROUND_PLAYER;
use orewyn::chunks::ticks::{Reaction, TickRandom};
use orewyn::prelude::*;

/// What a flame takes from the world it burns in.
#[derive(Clone, Copy)]
pub(crate) struct Burning {
    /// 0 for peaceful to 3 for hard.
    pub difficulty: u32,
    /// The tag of the blocks that fire burns on for ever in this dimension.
    pub forever: &'static str,
    /// Whether fire may spread from the block that ticks.
    pub spreads: bool,
}

impl Burning {
    fn of(ctx: &Ctx, world: WorldHandle) -> Self {
        let forever = match ctx.dimension(world).as_deref() {
            Ok("minecraft:the_nether") => "infiniburn_nether",
            Ok("minecraft:the_end") => "infiniburn_end",
            _ => "infiniburn_overworld",
        };
        Self {
            // Normal where the world has not started yet.
            difficulty: ctx.difficulty(world).map_or(2, |d| d as u32),
            forever,
            // Each call asks [`Fire::spreads`].
            spreads: false,
        }
    }
}

/// Vanilla's rules of fire and lava. The data is read on the first call.
#[derive(Default)]
pub struct Fire {
    data: Option<Data>,
    /// Where the players were at the last call of [`Fire::watch`].
    players: Vec<(PlayerHandle, [f64; 3])>,
}

impl Fire {
    /// Notes where the players are, which `fire_spread_radius_around_player` asks. A plugin
    /// calls it every tick and declares the query of [`fallow_nearby`]; without it, a
    /// positive radius stops all fire.
    pub fn watch(&mut self, ctx: &Ctx) {
        self.players = fallow_nearby::positions(ctx);
    }

    /// A scheduled tick of fire.
    pub fn scheduled_tick(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        let burning = Burning::of(ctx, level.world());
        self.run(ctx, level, at, |w, pos, state, random, spreads| {
            let burning = Burning { spreads, ..burning };
            crate::spread::tick(w, pos, state, random, burning)
        });
    }

    /// A random tick of lava.
    pub fn random_tick(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.run(ctx, level, at, |w, pos, _, random, spreads| {
            crate::lava::tick(w, pos, random, spreads)
        });
    }

    fn run(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        rule: impl FnOnce(&World<'_>, [i32; 3], u32, &mut TickRandom, bool) -> Reaction,
    ) {
        // Both reads at once pass the deadline of a call, so the first call only loads, and a
        // flame comes back a tick later.
        if self.data.is_none() {
            match Data::load(|registry, tag| ctx.registry_tag(registry, tag).ok()) {
                Ok(mut data) => {
                    data.set_climates(&fallow_blocks::climates(ctx));
                    self.data = Some(data);
                }
                Err(e) => ctx.warn(format!("could not read the vanilla data: {e}")),
            }
            if let Err(e) = level.schedule(at, 1, 0) {
                ctx.warn(format!("could not schedule a tick: {e}"));
            }
            return;
        }
        let (Some(data), Some(state)) = (&mut self.data, level.get(at)) else {
            return;
        };
        if data.flammable.is_empty()
            && let Err(e) = data.read_fire()
        {
            ctx.warn(format!("could not read the vanilla data: {e}"));
            return;
        }
        let random = level.random(at).next_u64();
        let mut random = TickRandom::new(&[random]);
        let radius = View::new(ctx, level)
            .game_rules()
            .int(FIRE_SPREAD_RADIUS_AROUND_PLAYER);
        let spreads = near_player(ctx, &self.players, level.world(), at, radius);
        let view = View::new(ctx, level);
        let w = World { data, view: &view };
        let reaction = rule(&w, [at.x, at.y, at.z], state.0, &mut random, spreads);
        apply(ctx, level, reaction);
    }
}

/// Vanilla's `canSpreadFireAround`: a radius of -1 is everywhere; any other asks for a player
/// of the world who is no spectator and is nearer than it to the lower corner of the block.
fn near_player(
    ctx: &Ctx,
    players: &[(PlayerHandle, [f64; 3])],
    world: WorldHandle,
    at: BlockPos,
    radius: i32,
) -> bool {
    let near = |&(player, [x, y, z]): &(PlayerHandle, [f64; 3])| {
        let (dx, dy, dz) = (
            x - f64::from(at.x),
            y - f64::from(at.y),
            z - f64::from(at.z),
        );
        dx * dx + dy * dy + dz * dz < f64::from(radius) * f64::from(radius)
            && ctx.world_of(player) == Ok(world)
            && ctx
                .game_mode(player)
                .is_ok_and(|mode| mode != GameMode::Spectator)
    };
    radius == -1 || players.iter().any(near)
}
