//! A branch computed over the rows that pick it must give the values of the whole volume.

use alloc::sync::Arc;
use alloc::vec::Vec;

use serde_json::{Value, json};

use super::node::NoiseRef;
use super::row_span::RowSpan;
use super::sampled::Sampled;
use super::{compile, noise_log, vanilla_dir};
use crate::data::WorldgenData;
use crate::noise::{Noise as _, NoiseStack, NormalNoise, Normalization, create_fbm};
use crate::random::XoroshiroRandom;
use crate::state::{Anchors, RandomState};
use crate::volume::Volume;

fn bits(values: &[f32]) -> Vec<u32> {
    values.iter().map(|v| v.to_bits()).collect()
}

/// The rows `first..first + len` of `volume`.
fn rows(volume: &Volume, first: usize, len: usize) -> Volume {
    Volume {
        size_y: len,
        min_y: volume.block_y(first),
        ..*volume
    }
}

fn stacks() -> [NoiseStack; 2] {
    let normal = NormalNoise::new(1.0, -5, 4, Normalization::Enabled, &[]);
    let smeared = create_fbm(&mut XoroshiroRandom::new(2), -7, 5473.0, 12.75);
    [
        normal.create(&mut XoroshiroRandom::new(1)),
        smeared.expect("octaves"),
    ]
}

/// Plain and smeared noise, asked for a few rows at a time: below, above and far from
/// what was sampled before, and past the rows that a batch prepares at once.
#[test]
fn a_noise_sampled_in_parts_has_the_values_of_the_whole() {
    let volume = Volume {
        step_y: 8,
        ..Volume::new([5, 90, 5], [-32, -64, 48])
    };
    for stack in stacks() {
        let noise = NoiseRef(Arc::new(stack));
        let scales = (0.25, 0.5);
        let mut whole = vec![0.0; volume.size()];
        noise
            .0
            .add_to_volume(&mut whole, &volume, scales.0, scales.1, 1.0);
        let mut sampled = Sampled::default();
        for (first, len) in [(30, 5), (20, 12), (33, 9), (80, 2), (0, 3), (0, 90), (7, 1)] {
            let part = sampled.noise(&noise, scales, &rows(&volume, first, len));
            let want: Vec<f32> = whole
                .chunks_exact(volume.size_y)
                .flat_map(|column| &column[first..first + len])
                .copied()
                .collect();
            assert_eq!(bits(&part), bits(&want), "rows {first} and {len}");
        }
    }
}

fn noise(name: &str) -> Value {
    json!({"type": "noise", "noise": name, "xz_scale": 1.0, "y_scale": 1.0})
}

fn height() -> Value {
    json!({"type": "gradient", "axis": "y", "from_coordinate": 0, "from_value": 0.0,
        "to_coordinate": 256, "to_value": 256.0})
}

/// The values of `function` over `volume`.
fn sample(function: &Value, volume: &Volume) -> Vec<f32> {
    let state = RandomState::new(WorldgenData::new(&vanilla_dir()), 7, Anchors::OVERWORLD);
    let mut out = vec![0.0; volume.size()];
    compile(&state, function)
        .expect("compile")
        .sample_volume(&mut out, volume);
    out
}

#[test]
fn a_branch_samples_only_the_rows_that_pick_it() {
    let volume = Volume::new([4, 64, 4], [16, 0, -16]);
    let cave = noise("minecraft:cave_layer");
    let choice = json!({"type": "range_choice", "input": height(), "min_inclusive": 10.0,
        "max_exclusive": 17.0, "when_in_range": cave, "when_out_of_range": 2.0});
    let whole = sample(&cave, &volume);
    noise_log::take_volumes();
    let chosen = sample(&choice, &volume);
    assert_eq!(noise_log::take_volumes(), [rows(&volume, 10, 7)]);
    for (i, value) in chosen.iter().enumerate() {
        let want = if (10..17).contains(&(i % 64)) {
            whole[i]
        } else {
            2.0
        };
        assert_eq!(value.to_bits(), want.to_bits(), "point {i}");
    }
}

/// Two branches that use one noise sample each row of it once.
#[test]
fn branches_add_the_rows_that_a_shared_noise_lacks() {
    let volume = Volume::new([4, 64, 4], [16, 0, -16]);
    let cave = noise("minecraft:cave_layer");
    let doubled = json!({"type": "mul", "left": cave, "right": 2.0});
    let choice = json!({"type": "interval_select", "input": height(),
        "thresholds": [8.0, 24.0, 40.0], "functions": [cave, 0.0, doubled, 0.0]});
    let whole = sample(&cave, &volume);
    noise_log::take_volumes();
    let chosen = sample(&choice, &volume);
    let sampled = noise_log::take_volumes();
    assert_eq!(sampled, [rows(&volume, 0, 8), rows(&volume, 8, 32)]);
    for (i, value) in chosen.iter().enumerate() {
        let want = match i % 64 {
            0..8 => whole[i],
            24..40 => whole[i] * 2.0,
            _ => 0.0,
        };
        assert_eq!(value.to_bits(), want.to_bits(), "point {i}");
    }
}

#[test]
fn one_row_is_taken_with_a_neighbour() {
    let volume = Volume::new([1, 4, 2], [0, 0, 0]);
    for (picked_row, want) in [(0, rows(&volume, 0, 2)), (3, rows(&volume, 2, 2))] {
        let picks: Vec<usize> = (0..volume.size())
            .map(|i| usize::from(i % 4 == picked_row))
            .collect();
        assert_eq!(RowSpan::of(&picks, 1, 4).volume(&volume), want);
    }
}
