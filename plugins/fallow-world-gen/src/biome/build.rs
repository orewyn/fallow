//! Building the search tree as `Climate.RTree.build` does, without the nodes it drops.

use crate::math::Float as _;
use crate::math::java;
use alloc::vec::Vec;

use super::parameters::Parameter;
use super::tree::Node;

const CHILDREN_PER_NODE: usize = 19;
const DIMENSIONS: usize = 7;

/// The centres of a node, or their absolute values, and the node.
type Keyed = ([i64; 7], usize);

#[allow(
    clippy::manual_midpoint,
    reason = "vanilla's `(min + max) / 2L` truncates toward zero; the quantized values cannot overflow"
)]
fn centers(space: &[Parameter; 7]) -> [i64; 7] {
    space.map(|p| (p.min + p.max) / 2)
}

/// Stable, by the dimensions from `dimension` on, wrapping around.
fn sort_dimension<T>(items: &mut [([i64; 7], T)], dimension: usize) {
    items.sort_by(|(a, _), (b, _)| {
        a[dimension..]
            .cmp(&b[dimension..])
            .then_with(|| a[..dimension].cmp(&b[..dimension]))
    });
}

/// The smallest space that holds those of `run`.
fn bounds(nodes: &[Node], run: impl Iterator<Item = usize>) -> [Parameter; 7] {
    let mut out: [Option<Parameter>; 7] = [None; 7];
    for c in run {
        for (slot, p) in out.iter_mut().zip(nodes[c].space()) {
            *slot = Some(p.span(*slot));
        }
    }
    out.map(|p| p.unwrap_or(Parameter { min: 0, max: 0 }))
}

fn run_bounds(nodes: &[Node], run: &[Keyed]) -> [Parameter; 7] {
    bounds(nodes, run.iter().map(|&(_, c)| c))
}

fn cost(space: &[Parameter; 7]) -> i64 {
    space.iter().map(|p| (p.max - p.min).abs()).sum()
}

fn new_sub(nodes: &mut Vec<Node>, children: Vec<usize>) -> usize {
    let space = bounds(nodes, children.iter().copied());
    nodes.push(Node::Sub { space, children });
    nodes.len() - 1
}

/// The size of the runs that `bucketize` cuts `len` sorted nodes into:
/// `Math.pow(19, Math.floor(Math.log(n - 0.01) / Math.log(19)))`.
fn run_size(len: usize) -> usize {
    let exponent = (crate::math::log(f64::from(java::count(len)) - 0.01)
        / crate::math::log(f64::from(java::count(CHILDREN_PER_NODE))))
    .floor();
    java::index(java::d2i(
        f64::from(java::count(CHILDREN_PER_NODE)).powf(exponent),
    ))
}

/// Adds the tree above `children` to `nodes` and returns its root, which is the last node,
/// or the only child.
pub(super) fn build(nodes: &mut Vec<Node>, mut children: Vec<usize>) -> usize {
    if children.len() == 1 {
        return children[0];
    }
    if children.len() <= CHILDREN_PER_NODE {
        children.sort_by_key(|&c| {
            centers(nodes[c].space())
                .iter()
                .map(|c| c.abs())
                .sum::<i64>()
        });
        return new_sub(nodes, children);
    }
    let size = run_size(children.len());
    let mut items: Vec<Keyed> = children
        .iter()
        .map(|&c| (centers(nodes[c].space()), c))
        .collect();
    // The cheapest dimension, the first of them on a tie, and its order.
    let (mut best, mut best_cost, mut dimension) = (Vec::new(), i64::MAX, 0);
    for d in 0..DIMENSIONS {
        sort_dimension(&mut items, d);
        let total: i64 = items
            .chunks(size)
            .map(|run| cost(&run_bounds(nodes, run)))
            .sum();
        if d == 0 || total < best_cost {
            (best_cost, dimension) = (total, d);
            best.clone_from(&items);
        }
    }
    let mut buckets: Vec<([i64; 7], &[Keyed])> = best
        .chunks(size)
        .map(|run| (centers(&run_bounds(nodes, run)).map(i64::abs), run))
        .collect();
    sort_dimension(&mut buckets, dimension);
    let subtrees: Vec<usize> = buckets
        .into_iter()
        .map(|(_, run)| build(nodes, run.iter().map(|&(_, c)| c).collect()))
        .collect();
    new_sub(nodes, subtrees)
}
