//! The hook of the weather ticks, which replaces Orewyn's own ice, snow and cauldron filling.

use orewyn::blocks::{Falls, Level};
use orewyn::chunks::behaviour::BlockView;
use orewyn::chunks::game_rules::MAX_SNOW_ACCUMULATION_HEIGHT;
use orewyn::chunks::ticks::TickRandom;
use orewyn::prelude::*;

use crate::Growth;
use crate::rules::{Column, Dice, weathered};
use fallow_blocks::{View, apply};
use fallow_world_gen::biome::BiomeTemperature;
use fallow_world_gen::running::World;

impl Growth {
    /// A weather tick of the column whose first free block is `at`, for the plugin that holds
    /// the claim `weather-ticks`. `falls` says what the sky drops there now.
    pub fn weather_tick(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        falls: Falls,
    ) {
        self.read(ctx);
        let Some((data, _, climates)) = &self.data else {
            return;
        };
        let falling = falls != Falls::Nothing;
        let below = BlockPos::new(at.x, at.y - 1, at.z);
        // Dry weather only freezes water, so most columns need no biome.
        let water = level
            .get(below)
            .is_some_and(|s| data.registry.name(s.0) == "minecraft:water");
        if !falling && !water {
            return;
        }
        let world = level.world();
        let biome = ctx
            .biomes(world, &[at])
            .ok()
            .and_then(|b| b.first().copied());
        let climate = biome.flatten().and_then(|b| climates.get(b.0 as usize));
        let Some(climate) = climate else {
            return;
        };
        let max_snow = if falling {
            let rule = MAX_SNOW_ACCUMULATION_HEIGHT.rule().id();
            let value = ctx.game_rule(world, rule).ok();
            value.and_then(|v| v.parse().ok()).unwrap_or(1)
        } else {
            0
        };
        let mut random = TickRandom::new(&[level.random(at).next_u64()]);
        let view = View::new(ctx, level);
        let view: &dyn BlockView = &view;
        let column = Column {
            w: World { data, view },
            top: [at.x, at.y, at.z],
            precipitation: climate.precipitation,
            temperature: BiomeTemperature::new(climate.temperature, climate.frozen),
            falling,
            max_snow,
        };
        let reaction = weathered(column, &mut Dice(&mut random));
        apply(ctx, level, reaction);
    }
}
