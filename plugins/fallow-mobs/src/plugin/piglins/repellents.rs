//! The nearest block that a piglin or hoglin runs from.

use alloc::collections::BTreeMap;

use fallow_mobs::SHUNNED_BLOCK;
use orewyn::chunks::mobs::MobNear;
use orewyn::prelude::*;

/// The ticks between two looks of one mob.
pub(super) const EVERY: u64 = 10;
/// The blocks to each side and up or down within which it looks.
const RANGE: [i32; 2] = [6, 2];

/// Which block states are in which tag, as asked once.
#[derive(Debug, Default)]
pub(super) struct Repellents(BTreeMap<(String, String), bool>);

impl Repellents {
    fn holds(&mut self, ctx: &Ctx, tag: &str, state: BlockState) -> Result<bool, Error> {
        let name = ctx.block_state_name(state)?;
        let key = (tag.to_string(), name);
        if let Some(&known) = self.0.get(&key) {
            return Ok(known);
        }
        let tagged = ctx.block_tagged(&key.1, tag)?;
        self.0.insert(key, tagged);
        Ok(tagged)
    }

    /// The block of `tag` nearest to `from`.
    pub(super) fn nearest(
        &mut self,
        ctx: &Ctx,
        world: WorldHandle,
        tag: &str,
        from: BlockPos,
    ) -> Result<Option<BlockPos>, Error> {
        let [side, height] = RANGE;
        let mut places: Vec<BlockPos> = (-height..=height)
            .flat_map(|y| {
                (-side..=side).flat_map(move |x| {
                    (-side..=side).map(move |z| BlockPos {
                        x: from.x + x,
                        y: from.y + y,
                        z: from.z + z,
                    })
                })
            })
            .collect();
        places.sort_by_key(|at| {
            let [x, y, z] = [at.x - from.x, at.y - from.y, at.z - from.z];
            x * x + y * y + z * z
        });
        let states = ctx.blocks(world, &places)?;
        for (at, state) in places.into_iter().zip(states) {
            let Some(state) = state else {
                continue;
            };
            if self.holds(ctx, tag, state)? {
                return Ok(Some(at));
            }
        }
        Ok(None)
    }
}

/// The entry of what is near a mob that stands for the block `at`.
pub(super) fn shunned(at: BlockPos) -> MobNear {
    MobNear {
        id: 0,
        kind: SHUNNED_BLOCK.into(),
        feet: Vec3::new(
            f64::from(at.x) + 0.5,
            f64::from(at.y),
            f64::from(at.z) + 0.5,
        ),
        in_love: false,
    }
}
