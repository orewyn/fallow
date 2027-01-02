//! The volume path: a buffer for every point of a [`Volume`]. Each node is computed once for
//! each volume it is asked for, and a node that does not depend on Y on one layer only.

use crate::math::java;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::ptr;

use super::blend;
use super::graph::Graph;
use super::misc::FindTop;
use super::node::{Blend, Id, Node, NoiseRef};
use super::ops;
use super::point::PointEval;
use super::row_span::RowSpan;
use super::sampled::Sampled;
use crate::noise::Noise;
use crate::volume::Volume;

/// The values of one node over one volume, shared by every parent.
pub(super) type Values = Arc<[f32]>;

/// The evaluator of one graph. It caches buffers, so it serves that graph only.
pub(super) struct VolumeEval<'g> {
    graph: &'g Graph,
    done: Sampled,
}

impl<'g> VolumeEval<'g> {
    pub(super) fn new(graph: &'g Graph) -> Self {
        Self::with_done(graph, Sampled::default())
    }

    /// With what an evaluator of the same graph has computed.
    pub(super) fn with_done(graph: &'g Graph, done: Sampled) -> Self {
        Self { graph, done }
    }

    pub(super) fn into_done(self) -> Sampled {
        self.done
    }

    pub(super) fn is_of(&self, graph: &Graph) -> bool {
        ptr::eq(self.graph, graph)
    }

    /// The values of node `id`, laid out by `volume`.
    pub(super) fn get(&mut self, id: Id, volume: &Volume) -> Values {
        if let Some(values) = self.done.nodes.get(&(id, *volume)) {
            return Arc::clone(values);
        }
        // What does not depend on Y has one key, whichever Ys are asked for.
        let layer = Volume {
            size_y: 1,
            min_y: 0,
            step_y: 1,
            ..*volume
        };
        let values = if self.graph.y_free(id) && *volume != layer {
            let flat = self.get(id, &layer);
            if volume.size_y == 1 {
                flat
            } else {
                ops::repeat_layer(&flat, volume.size_y)
            }
        } else {
            self.compute(id, volume)
        };
        self.done.nodes.insert((id, *volume), Arc::clone(&values));
        values
    }

    fn map(&mut self, id: Id, volume: &Volume, f: impl Fn(f32) -> f32) -> Values {
        self.get(id, volume).iter().map(|v| f(*v)).collect()
    }

    fn compute(&mut self, id: Id, volume: &Volume) -> Values {
        let graph = self.graph;
        match graph.node(id) {
            Node::Constant(v) => vec![*v; volume.size()].into(),
            Node::Noise {
                noise,
                xz_scale,
                y_scale,
                shifts,
            } => self.noise(noise, (*xz_scale, *y_scale), *shifts, volume),
            Node::ShiftB(noise) => ops::shift_b(noise, volume),
            Node::ConstMul(i, c) => self.map(*i, volume, |v| v * c),
            Node::ConstAdd(i, c) => self.map(*i, volume, |v| v + c),
            Node::ConstSub(c, i) => self.map(*i, volume, |v| c - v),
            Node::ConstDiv(c, i) => self.map(*i, volume, |v| c / v),
            Node::ConstMin(i, c) => self.map(*i, volume, |v| if *c < v { *c } else { v }),
            Node::ConstMax(i, c) => self.map(*i, volume, |v| if *c > v { *c } else { v }),
            Node::Unary(op, i) => self.map(*i, volume, |v| ops::unary(*op, v)),
            Node::Clamp(i, lo, hi) => {
                self.map(*i, volume, |v| super::java_float::clamp(v, *lo, *hi))
            }
            Node::Binary(op, l, r) => {
                let (l, r) = (self.get(*l, volume), self.get(*r, volume));
                ops::binary(*op, &l, &r)
            }
            Node::Lerp(alpha, first, second) => {
                let a = self.get(*alpha, volume);
                let (f, s) = (self.get(*first, volume), self.get(*second, volume));
                ops::lerp_each(&a, &f, &s)
            }
            Node::RangeChoice {
                input,
                min,
                max,
                inside,
                outside,
            } => {
                let chooser = self.get(*input, volume);
                self.choose(
                    &chooser,
                    |v| usize::from(!(v >= *min && v < *max)),
                    &[*inside, *outside],
                    volume,
                )
            }
            Node::IntervalSelect(s) => {
                let input = self.get(s.input, volume);
                self.choose(&input, |v| s.select(v), &s.samplers, volume)
            }
            Node::Gradient(g) => ops::each_point(volume, |x, y, z| g.sample(x, y, z)),
            Node::EndIslands(e) => ops::each_point(volume, |x, _, z| e.sample_value(x, z)),
            Node::Blend(Blend::Alpha) => ops::each_point(volume, |x, _, z| blend::alpha(x, z)),
            Node::Blend(Blend::Offset) => ops::each_point(volume, |x, _, z| blend::offset(x, z)),
            Node::Blend(Blend::Density(input)) => {
                let input = self.get(*input, volume);
                let mut values = input.iter();
                ops::each_point(volume, |x, y, z| {
                    blend::density(x, y, z, values.next().copied().unwrap_or(0.0))
                })
            }
            Node::DistanceToPoint([px, py, pz], metric) => ops::each_point(volume, |x, y, z| {
                metric.compute(java::i2f(px - x), java::i2f(py - y), java::i2f(pz - z))
            }),
            Node::Spline(s) => {
                let coordinates: Vec<Values> = s
                    .coordinates()
                    .iter()
                    .map(|c| self.get(*c, volume))
                    .collect();
                (0..volume.size())
                    .map(|i| s.sample(&mut |c| coordinates[c][i]))
                    .collect()
            }
            Node::FindTop(f) => self.find_top(id, f, volume),
            Node::SliceY(input, at) => self.slice_y(*input, *at, volume),
            Node::Upscale(u) => u.sample_volume(volume, &mut |cells| self.get(u.input, cells)),
        }
    }

    fn find_top(&mut self, id: Id, f: &FindTop, volume: &Volume) -> Values {
        let graph = self.graph;
        let mut eval = PointEval::new(graph);
        if volume.size_y != 1 {
            // ponytail: vanilla throws for size_y != 1; the point path is the same value.
            return ops::each_point(volume, |x, y, z| eval.value(id, x, y, z));
        }
        let upper = self.get(f.upper_bound, volume);
        let mut i = 0;
        ops::each_point(volume, |x, _, z| {
            i += 1;
            java::i2f(f.find_surface_from(upper[i - 1], |y| eval.value(f.density, x, y, z)))
        })
    }

    fn slice_y(&mut self, input: Id, at: i32, volume: &Volume) -> Values {
        if volume.size_y == 1 && volume.min_y == at {
            return self.get(input, volume);
        }
        let flat = Volume {
            size_y: 1,
            min_y: at,
            ..*volume
        };
        ops::repeat_layer(&self.get(input, &flat), volume.size_y)
    }

    /// Takes each point from the branch that `pick` names for its chooser value. A branch is
    /// computed only if some point picks it, and only over the rows that do.
    fn choose(
        &mut self,
        chooser: &[f32],
        pick: impl Fn(f32) -> usize,
        branches: &[Id],
        volume: &Volume,
    ) -> Values {
        let picks: Vec<usize> = chooser.iter().map(|v| pick(*v)).collect();
        let mut taken: Vec<Option<(RowSpan, Values)>> = vec![None; branches.len()];
        picks
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let (span, values) =
                    taken[*p].get_or_insert_with(|| self.branch(branches[*p], &picks, *p, volume));
                values[span.index(i)]
            })
            .collect()
    }

    /// The values of node `id` over the rows of `volume` where `picks` has `picked`.
    fn branch(
        &mut self,
        id: Id,
        picks: &[usize],
        picked: usize,
        volume: &Volume,
    ) -> (RowSpan, Values) {
        // A branch that another parent computed over the whole volume is read from there.
        let narrow = self.graph.rows_narrow() && !self.done.nodes.contains_key(&(id, *volume));
        let span = if narrow {
            RowSpan::of(picks, picked, volume.size_y)
        } else {
            RowSpan::all(volume.size_y)
        };
        let values = self.get(id, &span.volume(volume));
        (span, values)
    }

    fn noise(
        &mut self,
        noise: &NoiseRef,
        (xz_scale, y_scale): (f64, f64),
        shifts: [Option<Id>; 3],
        volume: &Volume,
    ) -> Values {
        if shifts.iter().all(Option::is_none) {
            return self.done.noise(noise, (xz_scale, y_scale), volume);
        }
        #[cfg(test)]
        super::noise_log::record(noise, (xz_scale, y_scale), shifts, volume);
        let [sx, sy, sz] = shifts.map(|s| s.map(|s| self.get(s, volume)));
        let at = |s: &Option<Values>, i: usize| s.as_ref().map_or(0.0, |b| f64::from(b[i]));
        let mut i = 0;
        ops::each_point(volume, |x, y, z| {
            let px = f64::from(x) * xz_scale + at(&sx, i);
            let py = f64::from(y) * y_scale + at(&sy, i);
            let pz = f64::from(z) * xz_scale + at(&sz, i);
            i += 1;
            noise.0.get3(px, py, pz)
        })
    }
}
