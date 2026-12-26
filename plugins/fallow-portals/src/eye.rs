//! Eyes of ender in end portal frames, copied from orewyn's `vanilla/blocks/families/portal.rs`.

use orewyn::blocks::Level;
use orewyn::prelude::*;

use crate::rules::{Portals, set};

const EYE: &str = "minecraft:ender_eye";
const FRAME: &str = "minecraft:end_portal_frame[";
/// Vanilla's level events: an eye goes into a frame, and an end portal opens.
const EYE_GOES_IN: i32 = 1503;
const OPENS: i32 = 1038;

/// The twelve frames around the middle of an end portal, each with the way it faces: inward.
fn ring() -> impl Iterator<Item = ([i32; 2], &'static str)> {
    (-1..=1).flat_map(|i| {
        [
            ([i, -2], "south"),
            ([i, 2], "north"),
            ([-2, i], "east"),
            ([2, i], "west"),
        ]
    })
}

fn facing(name: &str) -> Option<&str> {
    let rest = name.split("facing=").nth(1)?;
    rest.split([',', ']']).next()
}

impl Portals {
    /// A click with an eye of ender on an empty frame: the eye goes in, and the twelfth one
    /// opens the portal. Returns whether it did.
    pub fn use_frame(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        player: PlayerHandle,
        item: &str,
    ) -> bool {
        if item != EYE {
            return false;
        }
        let Some(name) = self.name(ctx, level, at) else {
            return false;
        };
        if !name.starts_with(FRAME) || !name.contains("eye=false") {
            return false;
        }
        let Some(faces) = facing(&name) else {
            return false;
        };
        let filled = format!("minecraft:end_portal_frame[eye=true,facing={faces}]");
        set(ctx, level, at, &filled);
        effect(ctx, level, at, EYE_GOES_IN);
        // ponytail: taken from anywhere in the inventory, not from the hand that clicked.
        // Upgrade path: the hand in the hook.
        if ctx.game_mode(player).ok() != Some(GameMode::Creative)
            && let Err(e) = ctx.take_items(player, EYE, 1)
        {
            ctx.warn(format!("could not take the eye: {e}"));
        }
        if let Some(middle) = self.completed(ctx, level, at, faces) {
            effect(ctx, level, middle, OPENS);
            for dx in -1..=1 {
                for dz in -1..=1 {
                    let at = BlockPos::new(middle.x + dx, middle.y, middle.z + dz);
                    set(ctx, level, at, "minecraft:end_portal");
                }
            }
        }
        true
    }

    /// The middle of the portal that a filled frame at `filled` completes.
    fn completed(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        filled: BlockPos,
        faces: &str,
    ) -> Option<BlockPos> {
        ring()
            .filter(|(_, side)| *side == faces)
            .map(|([dx, dz], _)| BlockPos::new(filled.x - dx, filled.y, filled.z - dz))
            .find(|middle| {
                ring().all(|([dx, dz], side)| {
                    let at = BlockPos::new(middle.x + dx, middle.y, middle.z + dz);
                    self.name(ctx, level, at).is_some_and(|n| {
                        n.starts_with(FRAME) && n.contains("eye=true") && facing(&n) == Some(side)
                    })
                })
            })
    }
}

fn effect(ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, event: i32) {
    if let Err(e) = level.effect(at, event, 0) {
        ctx.warn(format!("could not play an effect: {e}"));
    }
}
