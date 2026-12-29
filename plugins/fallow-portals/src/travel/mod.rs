//! The way of one player through a portal: the destination is loaded first, then the portal
//! back is found or built and the player moved.

mod build;
mod entry;
mod site;
mod steps;
mod world;

use orewyn::prelude::*;

use crate::rules::Portals;
use entry::Entry;
use world::{Blocks, Dimension};

/// The ticks that a destination may take to load before the travel is given up.
const PATIENCE: u32 = 1200;
/// The chunks around the awaited one that are loaded: a new portal is built up to 16 blocks
/// from its ideal place.
const RADIUS: i32 = 2;
/// The platform of the End, where its portals lead.
const END_SPAWN: [i32; 3] = [100, 50, 0];

/// What a travel does next.
#[derive(Debug, Clone, Copy)]
enum Step {
    /// Waits for the chunks around the ideal place, then asks for the portals near it.
    Load,
    /// Waits for the answer to the search.
    Ask(Ticket),
    /// Waits for the chunks around the portal that it arrives in.
    Arrive([i32; 3]),
    /// Waits for the chunks of the End's platform.
    Platform,
    /// Is at the spawn point of the world, and hears of it there.
    Spawned,
}

/// One player on the way.
// ponytail: forgotten on a reload, so a traveller then stays in its portal and travels after
// it stepped out and back in. Upgrade path: the save and restore hooks.
pub(crate) struct Travel {
    player: PlayerHandle,
    to: String,
    /// How it stood in the portal that it left; `None` on the way to the End.
    entry: Option<Entry>,
    ideal: [i32; 3],
    step: Step,
    kept: Vec<[i32; 2]>,
    ticks: u32,
}

/// Where a player stands and looks.
struct Stand {
    at: [f64; 3],
    yaw: f32,
    pitch: f32,
    uuid: String,
}

/// Reads the query `players`, with `host:player/position` and `host:player/profile`.
fn stand(ctx: &Ctx, player: PlayerHandle) -> Option<Stand> {
    let query = ctx.query("players")?;
    let index = query.players().position(|p| p == player)?;
    let row = query
        .column::<[u8; 40]>("host:player/position")
        .iter()
        .nth(index)?;
    let profile = query
        .column::<[u8; 32]>("host:player/profile")
        .iter()
        .nth(index)?;
    let double = |from: usize| f64::from_le_bytes(core::array::from_fn(|b| row[from + b]));
    let single = |from: usize| f32::from_le_bytes(core::array::from_fn(|b| row[from + b]));
    Some(Stand {
        at: [double(8), double(16), double(24)],
        yaw: single(32),
        pitch: single(36),
        uuid: hyphenated(*profile.first_chunk::<16>()?),
    })
}

/// The text of a UUID, which the calls on any entity take.
fn hyphenated(bytes: [u8; 16]) -> String {
    let n = u128::from_be_bytes(bytes);
    format!(
        "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
        n >> 96,
        (n >> 80) & 0xffff,
        (n >> 64) & 0xffff,
        (n >> 48) & 0xffff,
        n & 0xffff_ffff_ffff
    )
}

impl Portals {
    /// A player is ready to travel through the portal at `block` to the world `to`, as
    /// `orewyn:player/portal` tells. Returns whether the travel goes on over ticks, which
    /// [`Portals::seek_travels`] runs.
    ///
    /// The plugin declares the query `players` with `host:player/position` and
    /// `host:player/profile`, and `"vanilla:portals"` is off.
    ///
    /// # Errors
    ///
    /// When a world is gone or a permission is missing.
    pub fn travel(
        &mut self,
        ctx: &mut Ctx,
        player: PlayerHandle,
        portal: PortalKind,
        block: BlockPos,
        to: &str,
    ) -> Result<bool, Error> {
        if self.travels.iter().any(|t| t.player == player) {
            return Ok(true);
        }
        let target = ctx.world(to)?;
        let dimension = Dimension::of(ctx, target)?;
        let (entry, ideal, step) = match portal {
            PortalKind::End if dimension == Dimension::End => (None, END_SPAWN, Step::Platform),
            // Any other world is entered at its spawn point, which needs no search.
            PortalKind::End => {
                ctx.move_player(player, target)?;
                (None, [0; 3], Step::Spawned)
            }
            _ => {
                let Some(stand) = stand(ctx, player) else {
                    return Ok(false);
                };
                let source = ctx.world_of(player)?;
                let from = Dimension::of(ctx, source)?;
                let mut blocks = Blocks::new(ctx, source);
                let block = <[i32; 3]>::from(block);
                let Some(entry) = Entry::new(&mut |at| blocks.portal(at), block, stand.at) else {
                    return Ok(false);
                };
                let ideal = world::ideal(ctx, stand.at, from, (target, dimension))?;
                (Some(entry), ideal, Step::Load)
            }
        };
        self.travels.push(Travel {
            player,
            to: to.into(),
            entry,
            ideal,
            step,
            kept: Vec::new(),
            ticks: 0,
        });
        Ok(true)
    }
}

/// The traveller alone hears the portal that took them, as in vanilla.
fn hear(ctx: &mut Ctx, player: PlayerHandle, at: Vec3) -> Result<(), Error> {
    let sound = Sound::new("minecraft:block.portal.travel").volume(0.25);
    ctx.play_sound(player, &sound, at)
}
