use super::conditions::{AbovePreliminarySurface, Not, VerticalGradient, YAbove as Above};
use super::*;
use crate::random::{PositionalFactory, RandomSource, WorldFactory, XoroshiroRandom};

struct YAbove(i32);
struct YAboveEval(i32);

impl MaterialCondition for YAbove {
    fn compile(&self, _: &mut MaterialContext) -> Box<dyn ConditionEvaluator> {
        Box::new(YAboveEval(self.0))
    }
}

impl ConditionEvaluator for YAboveEval {
    fn test(&mut self, ctx: &MaterialContext) -> bool {
        ctx.block_y() >= self.0
    }
}

#[test]
fn sequence_takes_the_first_rule_that_answers() {
    let rule = SequenceRule(vec![
        Box::new(ConditionRule {
            condition: Box::new(YAbove(10)),
            then_run: Box::new(BlockRule(Block::new("minecraft:dirt"))),
        }),
        Box::new(BlockRule(Block::new("minecraft:stone"))),
    ]);
    let mut ctx = MaterialContext::new();
    let mut eval = rule.compile(&mut ctx);
    ctx.update_xz(0, 0, 0, 0);
    ctx.update_y(1, 1, i32::MIN, 12);
    assert_eq!(
        eval.try_apply(&ctx, 0, 12, 0),
        Some(Block::new("minecraft:dirt"))
    );
    ctx.update_y(2, 1, i32::MIN, 3);
    assert_eq!(
        eval.try_apply(&ctx, 0, 3, 0),
        Some(Block::new("minecraft:stone"))
    );
}

#[test]
fn lazy_values_recompute_only_when_their_counter_moves() {
    let mut ctx = MaterialContext::new();
    let mut xz = LazyXz::new();
    let mut y = LazyY::new();
    ctx.update_xz(0, 0, 0, 0);
    let mut calls = 0;
    for _ in 0..3 {
        xz.get(&ctx, || {
            calls += 1;
            1
        });
    }
    assert_eq!(calls, 1);
    ctx.update_y(1, 1, 0, 5);
    xz.get(&ctx, || {
        calls += 1;
        1
    });
    assert_eq!(calls, 1, "a new Y does not move the XZ counter");
    y.get(&ctx, || 1);
    ctx.update_y(1, 1, 0, 6);
    let v = y.get(&ctx, || 2);
    assert_eq!(v, 2);
    ctx.update_xz(1, 0, 0, 0);
    xz.get(&ctx, || {
        calls += 1;
        1
    });
    assert_eq!(calls, 2);
}

struct Fixed(bool);

impl MaterialCondition for Fixed {
    fn compile(&self, _: &mut MaterialContext) -> Box<dyn ConditionEvaluator> {
        Box::new(Fixed(self.0))
    }
}

impl ConditionEvaluator for Fixed {
    fn test(&mut self, _: &MaterialContext) -> bool {
        self.0
    }

    fn constant(&self) -> Option<bool> {
        Some(self.0)
    }
}

#[test]
fn a_condition_that_is_constant_in_the_chunk_is_compiled_away() {
    let when = |holds, block: &str| -> Box<dyn MaterialRule> {
        Box::new(ConditionRule {
            condition: Box::new(Fixed(holds)),
            then_run: Box::new(BlockRule(Block::new(block))),
        })
    };
    let mut ctx = MaterialContext::new();
    let mut nothing = SequenceRule(vec![when(false, "minecraft:dirt")]).compile(&mut ctx);
    assert!(nothing.take_ops().is_some_and(|ops| ops.is_empty()));
    let rule = SequenceRule(vec![
        when(false, "minecraft:dirt"),
        when(true, "minecraft:stone"),
    ]);
    let mut eval = rule.compile(&mut ctx);
    assert_eq!(
        eval.try_apply(&ctx, 0, 0, 0),
        Some(Block::new("minecraft:stone"))
    );
}

#[test]
fn a_block_under_the_surface_gets_what_the_whole_rule_gives() {
    let when = |condition: Box<dyn MaterialCondition>, block: &str| -> Box<dyn MaterialRule> {
        Box::new(ConditionRule {
            condition,
            then_run: Box::new(BlockRule(Block::new(block))),
        })
    };
    let factory = WorldFactory::Xoroshiro(XoroshiroRandom::new(1).fork_positional());
    let gradient = VerticalGradient {
        true_at_and_below: -40,
        false_at_and_above: -30,
        factory,
    };
    let anchor = |anchor_y| Above {
        anchor_y,
        surface_depth_multiplier: 0,
        add_stone_depth: false,
    };
    let rule = SequenceRule(vec![
        when(Box::new(AbovePreliminarySurface), "minecraft:dirt"),
        when(Box::new(gradient), "minecraft:bedrock"),
        when(Box::new(Not(Box::new(anchor(-20)))), "minecraft:deepslate"),
        when(Box::new(anchor(-10)), "minecraft:granite"),
        Box::new(BlockRule(Block::new("minecraft:stone"))),
    ]);
    let mut ctx = MaterialContext::new();
    let mut eval = rule.compile(&mut ctx);
    // Without a world the surface candidates start 8 blocks under Y 0.
    for x in 0..4 {
        ctx.update_xz(x, 0, 0, 0);
        for y in (-64..16).rev() {
            ctx.update_y(1, 1, i32::MIN, y);
            let bedrock = y <= -40
                || (y < -30
                    && factory.at(x, y, 0).next_float() * 10.0
                        < f32::from(i16::try_from(-30 - y).unwrap()));
            let block = match y {
                -8.. => "minecraft:dirt",
                _ if bedrock => "minecraft:bedrock",
                ..-20 => "minecraft:deepslate",
                -10.. => "minecraft:granite",
                _ => "minecraft:stone",
            };
            assert_eq!(
                eval.try_apply(&ctx, x, y, 0),
                Some(Block::new(block)),
                "{x} {y}"
            );
        }
    }
}
