//! `end_gateway`: the gateway block in its bedrock frame.

use alloc::vec::Vec;
use fallow_end::GatewayBlock;
use orewyn::chunks::Tag;
use serde_json::Value;

use super::Ctx;
use crate::data::DataError;

/// The config of an end gateway.
pub struct EndGateway {
    /// Where the gateway leads, when the config says so.
    exit: Option<Vec<i32>>,
    exact: bool,
}

impl EndGateway {
    pub(super) fn parse(v: &Value) -> Result<Self, DataError> {
        let exit = v.get("exit").map(|exit| {
            let axes = exit.as_array().into_iter().flatten();
            let axes = axes.filter_map(|a| i32::try_from(a.as_i64()?).ok());
            axes.collect::<Vec<_>>()
        });
        if exit.as_ref().is_some_and(|e| e.len() != 3) {
            return Err(DataError::invalid("end_gateway exit"));
        }
        let exact = v["exact"].as_bool().unwrap_or(false);
        Ok(Self { exit, exact })
    }
}

impl EndGateway {
    /// Places the feature.
    pub(super) fn place(&self, ctx: &mut Ctx, origin: [i32; 3]) -> bool {
        if !frame(ctx, origin) {
            return false;
        }
        let [x, y, z] = origin;
        if let (Some(exit), Some(entity)) = (&self.exit, ctx.region.block_entity_mut(x, y, z)) {
            entity.insert("exit_portal".into(), Tag::IntArray(exit.clone()));
            if self.exact {
                entity.insert("ExactTeleport".into(), Tag::Byte(1));
            }
        }
        true
    }
}

/// The gateway block in its bedrock frame.
fn frame(ctx: &mut Ctx, origin: [i32; 3]) -> bool {
    let registry = &ctx.region.shared.registry;
    let (Some(air), Some(bedrock), Some(gateway)) = (
        registry.default_state("minecraft:air"),
        registry.default_state("minecraft:bedrock"),
        registry.default_state("minecraft:end_gateway"),
    ) else {
        return false;
    };
    let [x, y, z] = origin;
    for ([dx, dy, dz], block) in fallow_end::gateway() {
        let state = match block {
            GatewayBlock::Gateway => gateway,
            GatewayBlock::Bedrock => bedrock,
            GatewayBlock::Air => air,
        };
        ctx.region.set(x + dx, y + dy, z + dz, state);
    }
    true
}
