//! The text of a chain: its steps and the command at its end.

use alloc::format;

use orewyn::prelude::*;

/// What one step of a chain does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Op {
    As,
    At,
    Positioned,
    PositionedAs,
    Rotated,
    RotatedAs,
    Facing,
    FacingEntity,
    Align,
    Anchored,
    In,
    Entity,
    Block,
    Blocks,
    Dimension,
    Loaded,
    Biome,
    Function,
}

impl Op {
    pub(super) const fn is_condition(self) -> bool {
        matches!(
            self,
            Self::Entity
                | Self::Block
                | Self::Blocks
                | Self::Dimension
                | Self::Loaded
                | Self::Biome
                | Self::Function
        )
    }
}

/// One step as it was typed. `args` holds its words in the order of the syntax.
#[derive(Debug, Clone)]
pub(super) struct Step {
    pub op: Op,
    /// Written with `unless`.
    pub not: bool,
    pub args: Vec<String>,
}

impl Step {
    pub(super) fn arg(&self, at: usize) -> &str {
        self.args.get(at).map_or("", String::as_str)
    }
}

/// Takes the first word of `rest`, in which brackets, braces and quotes hold spaces.
fn word(rest: &str) -> Option<(&str, &str)> {
    let mut depth = 0_u32;
    let mut quote = None;
    let mut escaped = false;
    let end = rest.char_indices().find_map(|(at, c)| {
        if escaped {
            escaped = false;
        } else if let Some(q) = quote {
            escaped = c == '\\';
            if c == q {
                quote = None;
            }
        } else if c == '"' || c == '\'' {
            quote = Some(c);
        } else if c == '[' || c == '{' {
            depth = depth.saturating_add(1);
        } else if c == ']' || c == '}' {
            depth = depth.saturating_sub(1);
        } else if c == ' ' && depth == 0 {
            return Some(at);
        }
        None
    });
    let (head, tail) = rest.split_at(end.unwrap_or(rest.len()));
    (!head.is_empty()).then(|| (head, tail.trim_start()))
}

/// Takes `count` words and joins them with a space.
fn words(rest: &mut &str, count: usize) -> Option<String> {
    let mut out = String::new();
    for _ in 0..count {
        let (head, tail) = word(rest)?;
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(head);
        *rest = tail;
    }
    Some(out)
}

/// One argument of each size, in words.
fn arguments(rest: &mut &str, sizes: &[usize]) -> Option<Vec<String>> {
    sizes.iter().map(|size| words(rest, *size)).collect()
}

/// Takes the keyword `keyword` if `rest` starts with it.
fn keyword(rest: &mut &str, keyword: &str) -> bool {
    match word(rest) {
        Some((head, tail)) if head == keyword => {
            *rest = tail;
            true
        }
        _ => false,
    }
}

fn one_of(value: &str, choices: &[&str]) -> Option<()> {
    choices.contains(&value).then_some(())
}

fn condition(rest: &mut &str, not: bool) -> Option<Step> {
    let (kind, tail) = word(rest)?;
    *rest = tail;
    let (op, sizes): (Op, &[usize]) = match kind {
        "entity" => (Op::Entity, &[1]),
        "block" => (Op::Block, &[3, 1]),
        "blocks" => (Op::Blocks, &[3, 3, 3, 1]),
        "dimension" => (Op::Dimension, &[1]),
        "loaded" => (Op::Loaded, &[3]),
        "biome" => (Op::Biome, &[3, 1]),
        "function" => (Op::Function, &[1]),
        _ => return None,
    };
    let args = arguments(rest, sizes)?;
    if op == Op::Blocks {
        one_of(args.get(3)?, &["all", "masked"])?;
    }
    Some(Step { op, not, args })
}

fn modifier(rest: &mut &str, name: &str) -> Option<Step> {
    let (op, sizes): (Op, &[usize]) = match name {
        "as" => (Op::As, &[1]),
        "at" => (Op::At, &[1]),
        "positioned" if keyword(rest, "as") => (Op::PositionedAs, &[1]),
        "positioned" => (Op::Positioned, &[3]),
        "rotated" if keyword(rest, "as") => (Op::RotatedAs, &[1]),
        "rotated" => (Op::Rotated, &[2]),
        "facing" if keyword(rest, "entity") => (Op::FacingEntity, &[1, 1]),
        "facing" => (Op::Facing, &[3]),
        "align" => (Op::Align, &[1]),
        "anchored" => (Op::Anchored, &[1]),
        "in" => (Op::In, &[1]),
        _ => return None,
    };
    let args = arguments(rest, sizes)?;
    match op {
        Op::Anchored => one_of(args.first()?, &["eyes", "feet"])?,
        Op::FacingEntity => one_of(args.get(1)?, &["eyes", "feet"])?,
        _ => {}
    }
    Some(Step {
        op,
        not: false,
        args,
    })
}

fn step(rest: &mut &str) -> Option<Step> {
    let (name, tail) = word(rest)?;
    *rest = tail;
    match name {
        "if" => condition(rest, false),
        "unless" => condition(rest, true),
        _ => modifier(rest, name),
    }
}

/// Reads what follows `execute`: the steps and the command after `run`, which is `None` for
/// a chain that ends in a condition. `run execute` only goes on with more steps.
pub(super) fn parse(line: &str) -> Result<(Vec<Step>, Option<String>), Error> {
    let mut steps: Vec<Step> = Vec::new();
    let mut rest = line.trim_start();
    loop {
        let here = rest;
        if keyword(&mut rest, "run") && !rest.is_empty() {
            let command = rest.strip_prefix('/').unwrap_or(rest);
            match command.strip_prefix("execute ") {
                Some(more) => rest = more.trim_start(),
                None => return Ok((steps, Some(command.into()))),
            }
            continue;
        }
        let ends = |s: &Step| s.op.is_condition() && s.op != Op::Function;
        if here.is_empty() && steps.last().is_some_and(ends) {
            return Ok((steps, None));
        }
        rest = here;
        let read = step(&mut rest).ok_or_else(|| {
            let head = line.get(..line.len().saturating_sub(here.len()));
            Error::from(format!(
                "Incorrect argument for command: execute {}<--[HERE]",
                head.unwrap_or(line)
            ))
        })?;
        steps.push(read);
    }
}
