//! The conditions that read the context directly.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use crate::terrain::material::{
    ConditionEvaluator, LazyXz, LazyY, MaterialCondition, MaterialContext,
};

/// `biome`: the biome at the block is one of these ids.
pub struct Biome(pub Vec<String>);

impl MaterialCondition for Biome {
    fn compile(&self, ctx: &mut MaterialContext) -> Box<dyn ConditionEvaluator> {
        // Most chunks have few biomes: a list that names none of them, or all of them,
        // needs no lookup for each block.
        if let Some(here) = ctx.env().and_then(|env| env.chunk_biomes()) {
            let listed = |biome: &&Arc<str>| self.0.iter().any(|b| **b == ***biome);
            let found = here.iter().filter(listed).count();
            if found == 0 || found == here.len() {
                return Box::new(Constant(found != 0));
            }
        }
        Box::new(BiomeEval {
            biomes: self.0.clone(),
            cache: LazyY::new(),
        })
    }
}

struct Constant(bool);

impl ConditionEvaluator for Constant {
    fn test(&mut self, _ctx: &MaterialContext) -> bool {
        self.0
    }

    fn constant(&self) -> Option<bool> {
        Some(self.0)
    }
}

struct BiomeEval {
    biomes: Vec<String>,
    cache: LazyY<bool>,
}

impl ConditionEvaluator for BiomeEval {
    fn test(&mut self, ctx: &MaterialContext) -> bool {
        let biomes = &self.biomes;
        self.cache.get(ctx, || {
            let here = ctx.biome();
            biomes.iter().any(|b| **b == *here)
        })
    }
}

/// `not`: the other way round.
pub struct Not(pub Box<dyn MaterialCondition>);

impl MaterialCondition for Not {
    fn compile(&self, ctx: &mut MaterialContext) -> Box<dyn ConditionEvaluator> {
        Box::new(NotEval(self.0.compile(ctx)))
    }
}

struct NotEval(Box<dyn ConditionEvaluator>);

impl ConditionEvaluator for NotEval {
    fn test(&mut self, ctx: &MaterialContext) -> bool {
        !self.0.test(ctx)
    }

    fn constant(&self) -> Option<bool> {
        self.0.constant().map(|value| !value)
    }

    fn deep(&self, ys: (i32, i32)) -> Option<bool> {
        self.0.deep(ys).map(|value| !value)
    }

    fn deep_edges(&self, edges: &mut Vec<i32>) {
        self.0.deep_edges(edges);
    }
}

/// `steep`: the column's top changes by 4 or more to a neighbour.
pub struct Steep;

impl MaterialCondition for Steep {
    fn compile(&self, _ctx: &mut MaterialContext) -> Box<dyn ConditionEvaluator> {
        Box::new(PerColumn {
            cache: LazyXz::new(),
            compute: |ctx| ctx.surface_gradient_x() <= -4 || ctx.surface_gradient_z() >= 4,
        })
    }
}

/// `hole`: the surface depth is 0 or less.
pub struct Hole;

impl MaterialCondition for Hole {
    fn compile(&self, _ctx: &mut MaterialContext) -> Box<dyn ConditionEvaluator> {
        Box::new(PerColumn {
            cache: LazyXz::new(),
            compute: |ctx| ctx.surface_depth() <= 0,
        })
    }
}

struct PerColumn {
    cache: LazyXz<bool>,
    compute: fn(&MaterialContext) -> bool,
}

impl ConditionEvaluator for PerColumn {
    fn test(&mut self, ctx: &MaterialContext) -> bool {
        let compute = self.compute;
        self.cache.get(ctx, || compute(ctx))
    }
}

/// `above_preliminary_surface`: the block is at or above the lowest block the surface reaches.
pub struct AbovePreliminarySurface;

impl MaterialCondition for AbovePreliminarySurface {
    fn compile(&self, _ctx: &mut MaterialContext) -> Box<dyn ConditionEvaluator> {
        Box::new(AboveEval)
    }
}

struct AboveEval;

impl ConditionEvaluator for AboveEval {
    fn test(&mut self, ctx: &MaterialContext) -> bool {
        ctx.block_y() >= ctx.min_surface_level()
    }

    fn deep(&self, _ys: (i32, i32)) -> Option<bool> {
        Some(false)
    }
}

/// `temperature`: cold enough for snow at the block. Not cached, as in vanilla.
pub struct Temperature;

impl MaterialCondition for Temperature {
    fn compile(&self, _ctx: &mut MaterialContext) -> Box<dyn ConditionEvaluator> {
        Box::new(TemperatureEval)
    }
}

struct TemperatureEval;

impl ConditionEvaluator for TemperatureEval {
    fn test(&mut self, ctx: &MaterialContext) -> bool {
        let Some(env) = ctx.env() else { return false };
        let biome: Arc<str> = ctx.biome();
        // ponytail: a biome whose file cannot be read counts as warm. The loader reads every
        // biome of the world before generation, so this cannot happen on a valid world.
        env.temperature(&biome).is_ok_and(|t| {
            t.cold_enough_to_snow(ctx.block_x(), ctx.block_y(), ctx.block_z(), ctx.sea_level())
        })
    }
}
