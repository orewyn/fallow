//! The steps of a travel, run each tick.

use orewyn::prelude::*;

use super::world::{Blocks, Dimension};
use super::{PATIENCE, RADIUS, Step, Travel, hear, stand};
use super::{build, site};
use crate::rules::Portals;

/// How one step of a travel ended.
enum Next {
    Wait,
    Done,
}

impl Portals {
    /// The answer to a search for the portals near a destination. Returns whether it was one
    /// of a travel.
    pub fn points_found(&mut self, ctx: &mut Ctx, reply: &Answer<Vec<BlockPos>>) -> bool {
        let asked = |t: &Travel| matches!(t.step, Step::Ask(ticket) if ticket == reply.ticket);
        let Some(index) = self.travels.iter().position(asked) else {
            return false;
        };
        let travel = &mut self.travels[index];
        match &reply.result {
            Ok(points) => {
                if let Err(e) = found(ctx, travel, points) {
                    ctx.warn(format!("could not build a portal: {e}"));
                }
            }
            Err(why) => {
                ctx.warn(format!("could not search for a portal: {}", why.message()));
                travel.step = Step::Load;
            }
        }
        true
    }

    /// Runs the travels for one tick. Returns whether one is still open.
    pub fn seek_travels(&mut self, ctx: &mut Ctx) -> bool {
        // One search at a time, so that travellers who go together share one new portal.
        let mut searching = self.travels.iter().any(|t| matches!(t.step, Step::Ask(_)));
        let travels = core::mem::take(&mut self.travels);
        for mut travel in travels {
            travel.ticks += 1;
            match run(ctx, &mut travel, &mut searching) {
                Ok(Next::Wait) if travel.ticks < PATIENCE => {
                    self.travels.push(travel);
                    continue;
                }
                Ok(Next::Wait) => ctx.warn("a portal destination did not load"),
                Ok(Next::Done) => {}
                Err(e) => ctx.warn(format!("could not travel through a portal: {e}")),
            }
            release(ctx, &travel);
        }
        !self.travels.is_empty()
    }
}

/// Takes the answer to a search: the nearest portal inside the border, else a new one.
fn found(ctx: &mut Ctx, travel: &mut Travel, points: &[BlockPos]) -> Result<(), Error> {
    let world = ctx.world(&travel.to)?;
    let border = ctx.world_border(world)?;
    let half = border.size / 2.0;
    let ideal = travel.ideal;
    let inside = |v: i32, center: f64| (-half..half).contains(&(f64::from(v) - center));
    let closest = points
        .iter()
        .map(|&p| <[i32; 3]>::from(p))
        .filter(|[x, _, z]| inside(*x, border.center.x) && inside(*z, border.center.z))
        .min_by_key(|p| {
            let distance: u64 = p
                .iter()
                .zip(ideal)
                .map(|(a, b)| u64::from(a.abs_diff(b)).pow(2))
                .sum();
            (distance, p[1], p[0], p[2])
        });
    if let Some(block) = closest {
        travel.step = Step::Arrive(block);
        return Ok(());
    }
    let axis_x = travel.entry.is_some_and(|e| e.axis_x);
    let span = Dimension::of(ctx, world)?.span();
    let mut blocks = Blocks::new(ctx, world);
    let Some(new) = site::build(&mut blocks, ideal, axis_x, span) else {
        return Err(Error::new("the dimension is too low for a portal"));
    };
    build::portal(ctx, world, &new, axis_x)?;
    // The blocks are there at the next tick.
    travel.step = Step::Arrive(new.portal[0]);
    Ok(())
}

fn run(ctx: &mut Ctx, travel: &mut Travel, searching: &mut bool) -> Result<Next, Error> {
    // A traveller who left is on no way any more.
    if ctx.world_of(travel.player).is_err() {
        return Ok(Next::Done);
    }
    let world = ctx.world(&travel.to)?;
    match travel.step {
        Step::Ask(_) => Ok(Next::Wait),
        Step::Spawned => {
            if let Some(stand) = stand(ctx, travel.player) {
                hear(ctx, travel.player, stand.at.into())?;
            }
            Ok(Next::Done)
        }
        Step::Load => {
            if load(ctx, travel, world, travel.ideal)? && !*searching {
                let reach = Dimension::of(ctx, world)?.reach();
                let kind = "minecraft:nether_portal";
                let ticket = ctx.find_points(world, travel.ideal, reach, kind)?;
                travel.step = Step::Ask(ticket);
                *searching = true;
            }
            Ok(Next::Wait)
        }
        Step::Arrive(block) => {
            if !load(ctx, travel, world, block)? {
                return Ok(Next::Wait);
            }
            arrive(ctx, travel, world, block)
        }
        Step::Platform => {
            if !load(ctx, travel, world, travel.ideal)? {
                return Ok(Next::Wait);
            }
            build::platform(ctx, world, travel.ideal)?;
            let [x, y, z] = travel.ideal.map(f64::from);
            // Vanilla turns an arrival in the End to the west.
            send(
                ctx,
                travel.player,
                world,
                [x + 0.5, y - 1.0, z + 0.5],
                Some(90.0),
                0.0,
            )?;
            Ok(Next::Done)
        }
    }
}

/// Keeps the chunks around `center` loaded. Returns whether all of them are.
fn load(
    ctx: &mut Ctx,
    travel: &mut Travel,
    world: WorldHandle,
    [x, _, z]: [i32; 3],
) -> Result<bool, Error> {
    let (cx, cz) = (x >> 4, z >> 4);
    let mut all = true;
    for dz in -RADIUS..=RADIUS {
        for dx in -RADIUS..=RADIUS {
            let chunk = [cx + dx, cz + dz];
            // ponytail: a plugin holds at most 256 chunks, about ten travels at once. A
            // further one waits for room.
            if ctx.keep_chunk(world, chunk).is_err() {
                return Ok(false);
            }
            if !travel.kept.contains(&chunk) {
                travel.kept.push(chunk);
            }
            let column = BlockPos::new(chunk[0] * 16, 0, chunk[1] * 16);
            all &= ctx
                .height(world, HeightKind::WorldSurface, column)?
                .is_some();
        }
    }
    Ok(all)
}

/// Moves the traveller into the portal of `block`, or searches again when it is gone.
fn arrive(
    ctx: &mut Ctx,
    travel: &mut Travel,
    world: WorldHandle,
    block: [i32; 3],
) -> Result<Next, Error> {
    let Some(entry) = travel.entry else {
        return Ok(Next::Done);
    };
    let mut blocks = Blocks::new(ctx, world);
    let Some((at, turn)) = entry.exit(&mut |p| blocks.portal(p), block) else {
        travel.step = Step::Load;
        return Ok(Next::Wait);
    };
    send(ctx, travel.player, world, at, None, turn)?;
    Ok(Next::Done)
}

/// Moves a player, who keeps looking the same way, turned by `turn`, or to `yaw`.
fn send(
    ctx: &mut Ctx,
    player: PlayerHandle,
    world: WorldHandle,
    [x, y, z]: [f64; 3],
    yaw: Option<f32>,
    turn: f32,
) -> Result<(), Error> {
    let Some(stand) = stand(ctx, player) else {
        return Ok(());
    };
    let look = [yaw.unwrap_or(stand.yaw + turn), stand.pitch];
    ctx.teleport_any(&stand.uuid, world, Vec3::new(x, y, z), look)?;
    hear(ctx, player, Vec3::new(x, y, z))
}

fn release(ctx: &mut Ctx, travel: &Travel) {
    let Ok(world) = ctx.world(&travel.to) else {
        return;
    };
    for &chunk in &travel.kept {
        if let Err(e) = ctx.release_chunk(world, chunk) {
            ctx.warn(format!("could not release a chunk: {e}"));
        }
    }
}
