//! The program of the blocks under the preliminary surface of their column: the same steps,
//! without the tests whose answer is known there. It is cut into runs of Y, so that a
//! condition that depends on Y alone is settled once for a run and not for each block.

use super::Op;
use crate::terrain::material::MaterialContext;
use alloc::vec::Vec;

/// One step of a run.
#[derive(Clone, Copy)]
pub(super) struct Step {
    /// The step of the whole program that this is.
    pub(super) at: usize,
    /// The steps of the run that a failed test leaves out.
    pub(super) body: usize,
}

struct Run {
    /// The lowest Y of the run; it ends under the next one.
    from: i32,
    steps: Vec<Step>,
}

/// The runs of a program, from the lowest.
pub(super) struct Deep {
    runs: Vec<Run>,
    /// The run of the last block: a column is walked down, so the next one is mostly in it.
    last: usize,
}

impl Deep {
    pub(super) fn new(ops: &[Op]) -> Self {
        let mut starts = vec![i32::MIN];
        for op in ops {
            match op {
                Op::Test { condition, .. } => condition.deep_edges(&mut starts),
                Op::Rule(rule) => rule.edges(&mut starts),
                Op::Block(_) => {}
            }
        }
        starts.sort_unstable();
        starts.dedup();
        let ends = starts.iter().skip(1).map(|next| next - 1).chain([i32::MAX]);
        let runs = starts
            .iter()
            .zip(ends)
            .map(|(&from, to)| {
                let mut steps = Vec::new();
                prune(ops, 0..ops.len(), (from, to), &mut steps);
                Run { from, steps }
            })
            .collect();
        Self { runs, last: 0 }
    }

    /// The steps for the block of `ctx`.
    #[inline]
    pub(super) fn steps(&mut self, ctx: &MaterialContext) -> &[Step] {
        let y = ctx.block_y();
        let holds = self.runs[self.last].from <= y
            && self
                .runs
                .get(self.last + 1)
                .is_none_or(|next| y < next.from);
        if !holds {
            // The first run starts at the lowest Y there is.
            self.last = self.runs.partition_point(|run| run.from <= y) - 1;
        }
        &self.runs[self.last].steps
    }
}

/// Adds to `out` the steps of `ops[range]` that are left for the Ys `ys`.
fn prune(ops: &[Op], range: core::ops::Range<usize>, ys: (i32, i32), out: &mut Vec<Step>) {
    let mut at = range.start;
    while at < range.end {
        let Op::Test { condition, body } = &ops[at] else {
            if !matches!(&ops[at], Op::Rule(rule) if rule.never_gives(ys)) {
                out.push(Step { at, body: 0 });
            }
            at += 1;
            continue;
        };
        let end = at + 1 + body;
        match condition.deep(ys) {
            Some(false) => {}
            Some(true) => prune(ops, at + 1..end, ys, out),
            None => {
                let test = out.len();
                out.push(Step { at, body: 0 });
                prune(ops, at + 1..end, ys, out);
                match out.len() - test - 1 {
                    0 => out.truncate(test),
                    left => out[test].body = left,
                }
            }
        }
        at = end;
    }
}
