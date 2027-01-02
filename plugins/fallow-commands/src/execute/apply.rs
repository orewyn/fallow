//! What a step that changes the source makes of one answer.

use orewyn::cmd::{Arg, Entity};
use orewyn::events::{CommandHeard, CommandSource};
use orewyn::prelude::*;

use super::chain::{Op, Step};
use super::place::{align, facing, scale};
use crate::blocks::namespaced;

/// The source in another dimension: its own world if that has it, or else the world of that
/// name, or else the default world, with `x` and `z` at its scale.
// ponytail: a world of another name with that dimension type is not found, as no call lists
// the worlds. Upgrade path: a call that lists them.
fn enter(ctx: &mut Ctx, by: &CommandSource, dimension: &str) -> Result<CommandSource, Error> {
    let wanted = namespaced(dimension);
    let from = ctx.world(&by.world).and_then(|w| ctx.dimension(w))?;
    let mut names = Vec::from([by.world.clone(), wanted.clone()]);
    names.push(ctx.default_world()?);
    let found = names.into_iter().find(|name| {
        let dimension = ctx.world(name).and_then(|w| ctx.dimension(w));
        dimension.is_ok_and(|d| d == wanted)
    });
    let world = found.ok_or_else(|| Error::from(alloc::format!("Unknown dimension '{wanted}'")))?;
    let factor = scale(&from) / scale(&wanted);
    let Vec3 { x, y, z } = by.position;
    let mut next = by.clone();
    next.position = [x * factor, y, z * factor].into();
    next.world = world;
    Ok(next)
}

/// `by` as one of several, whose failures are not heard.
fn forked(by: &CommandSource) -> CommandSource {
    let mut next = by.clone();
    if next.heard == CommandHeard::All {
        next.heard = CommandHeard::NoFailures;
    }
    next
}

/// One source for each entity that a step found.
pub(super) fn fan_out(by: &CommandSource, step: &Step, found: &[Entity]) -> Vec<CommandSource> {
    let one = |target: &Entity| {
        let mut next = forked(by);
        match step.op {
            Op::As => next.executor = Some(target.clone()),
            Op::At => {
                next.world.clone_from(&target.world);
                next.position = target.position;
                next.rotation = target.rotation;
            }
            Op::PositionedAs => (next.position, next.eyes) = (target.position, false),
            Op::RotatedAs => next.rotation = target.rotation,
            _ => {}
        }
        next
    };
    found.iter().map(one).collect()
}

/// The sources that follow from `by` for a step that is no condition and needs no more
/// words than `values`.
pub(super) fn modify(
    ctx: &mut Ctx,
    by: &CommandSource,
    step: &Step,
    values: &[Arg],
) -> Result<Vec<CommandSource>, Error> {
    let mut next = by.clone();
    match (step.op, values.first()) {
        (Op::Positioned, Some(Arg::Position(to))) => (next.position, next.eyes) = (*to, false),
        (Op::Rotated, Some(Arg::Rotation(to))) => next.rotation = *to,
        (Op::Facing, Some(Arg::Position(to))) => {
            let Some(Arg::Position(anchor)) = values.get(1) else {
                return Ok(Vec::new());
            };
            next.rotation = facing(*anchor, *to);
        }
        (Op::Anchored, _) => next.eyes = step.arg(0) == "eyes",
        (Op::Align, _) => next.position = align(next.position, step.arg(0))?,
        (Op::In, _) => next = enter(ctx, by, step.arg(0))?,
        (_, Some(Arg::Entities(found))) => return Ok(fan_out(by, step, found)),
        _ => return Ok(Vec::new()),
    }
    Ok(Vec::from([next]))
}
