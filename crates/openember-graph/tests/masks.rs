//! Volume masks: factors, chains and the per-channel multiplication.

use openember_core::Grid;
use openember_graph::params::MaskChannel;
use openember_graph::{CompiledMask, EmitterFields, ShapeParams, apply_masks, mask_factor};

const SIZE: u32 = 32;
const DOMAIN: f32 = 2.16;

fn grid() -> Grid {
    Grid {
        size: [SIZE; 3],
        cell_size: DOMAIN / SIZE as f32,
    }
}

fn mask(channel: MaskChannel, strength: f32, radius: f32, invert: bool) -> CompiledMask {
    CompiledMask {
        channel,
        shape: ShapeParams::sphere(radius, [0.0, 0.0, 0.0]),
        strength,
        invert,
        upstream: None,
    }
}

#[test]
fn a_mask_applies_inside_and_leaves_the_rest_alone() {
    let masks = [mask(MaskChannel::Density, 0.25, 0.4, false)];
    let inside = mask_factor(&masks, 0, [0.0, 0.0, 0.0]);
    let outside = mask_factor(&masks, 0, [0.9, 0.0, 0.0]);
    assert!((inside - 0.25).abs() < 1e-6, "inside {inside}");
    assert!((outside - 1.0).abs() < 1e-6, "outside {outside}");
}

#[test]
fn an_inverted_mask_works_the_other_way_round() {
    let masks = [mask(MaskChannel::Density, 0.25, 0.4, true)];
    let inside = mask_factor(&masks, 0, [0.0, 0.0, 0.0]);
    let outside = mask_factor(&masks, 0, [0.9, 0.0, 0.0]);
    assert!((inside - 1.0).abs() < 1e-6, "inside {inside}");
    assert!((outside - 0.25).abs() < 1e-6, "outside {outside}");
}

#[test]
fn a_chain_multiplies_both_masks() {
    let parent = mask(MaskChannel::Density, 0.5, 0.6, false);
    let mut child = mask(MaskChannel::Density, 0.5, 0.3, false);
    child.upstream = Some(0);
    let masks = [parent, child];
    let twice = mask_factor(&masks, 1, [0.0, 0.0, 0.0]);
    assert!((twice - 0.25).abs() < 1e-6, "chain {twice}");
    // Outside the child but inside the parent, only the parent applies.
    let only_parent = mask_factor(&masks, 1, [0.45, 0.0, 0.0]);
    assert!(
        (only_parent - 0.5).abs() < 1e-6,
        "parent only {only_parent}"
    );
}

/// Fields covering the whole grid, density and temperature all 1.0.
fn fields() -> EmitterFields {
    let cells = (SIZE * SIZE * SIZE) as usize;
    EmitterFields {
        min: [0, 0, 0],
        size: [SIZE; 3],
        density: vec![1.0; cells],
        temperature: vec![1.0; cells],
        velocity: vec![[0.0; 3]; cells],
        weight: vec![0.0; cells],
    }
}

fn sample(fields: &EmitterFields, point: [f32; 3]) -> (f32, f32) {
    let cell = DOMAIN / SIZE as f32;
    let half = SIZE as f32 * 0.5;
    let mut at = [0u32; 3];
    for axis in 0..3 {
        at[axis] = (point[axis] / cell + half).floor() as u32;
    }
    let index = at[0] as usize + SIZE as usize * (at[1] as usize + SIZE as usize * at[2] as usize);
    (fields.density[index], fields.temperature[index])
}

#[test]
fn a_density_mask_scales_only_density() {
    let masks = [mask(MaskChannel::Density, 0.5, 0.4, false)];
    let mut values = fields();
    apply_masks(&mut values, grid(), &masks);
    let (density, temperature) = sample(&values, [0.0, 0.0, 0.0]);
    assert!((density - 0.5).abs() < 1e-6, "density {density}");
    assert!(
        (temperature - 1.0).abs() < 1e-6,
        "temperature {temperature}"
    );
    let (outside, _) = sample(&values, [0.9, 0.0, 0.0]);
    assert!((outside - 1.0).abs() < 1e-6, "outside {outside}");
    assert!(values.velocity.iter().all(|v| *v == [0.0; 3]));
}

#[test]
fn a_temperature_mask_leaves_density_alone() {
    let masks = [mask(MaskChannel::Temperature, 0.0, 0.4, false)];
    let mut values = fields();
    apply_masks(&mut values, grid(), &masks);
    let (density, temperature) = sample(&values, [0.0, 0.0, 0.0]);
    assert!((density - 1.0).abs() < 1e-6, "density {density}");
    assert!(temperature.abs() < 1e-6, "temperature {temperature}");
}

#[test]
fn a_force_mask_changes_no_field() {
    let masks = [mask(MaskChannel::Force, 0.5, 0.4, false)];
    let mut values = fields();
    apply_masks(&mut values, grid(), &masks);
    assert!(values.density.iter().all(|value| *value == 1.0));
    assert!(values.temperature.iter().all(|value| *value == 1.0));
    assert!((openember_graph::force_scale(&masks) - 0.5).abs() < 1e-6);
}

#[test]
fn floor_mask_clears_a_band_above_the_floor() {
    use openember_graph::mask_fields;
    use openember_graph::presets::graph_preset;

    let document = graph_preset("floor_mask").expect("floor_mask preset");
    let compiled = document.compile().expect("compiles");
    let grids = mask_fields(grid(), &compiled.masks);
    assert_eq!(grids.len(), 1, "one chain, one field");
    let field = &grids[0];
    assert_eq!(field.channels, 1, "density only");
    let at = |y: f32| {
        let cell = (y / grid().cell_size + SIZE as f32 * 0.5).floor() as usize;
        let x = SIZE as usize / 2;
        field.factor[x + SIZE as usize * (cell + SIZE as usize * x)]
    };
    // The mask clears a band above the floor, so the smoke cannot climb: it
    // sits as a sheet under the band.
    assert!((at(-0.95) - 1.0).abs() < 1e-6, "floor cell {}", at(-0.95));
    assert!(at(-0.45) < 1e-6, "band cell {}", at(-0.45));
    // Above the band the density is untouched again.
    assert!((at(0.20) - 1.0).abs() < 1e-6, "top cell {}", at(0.20));
}
