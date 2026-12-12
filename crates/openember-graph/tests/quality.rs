//! Resolution, substeps and the quality levels.

use openember_core::{CpuSolver, Grid, SimParams, Solver, Volume};
use openember_graph::document::Document;
use openember_graph::{Quality, SimulationParams, presets};

/// A 24 cell grid over one metre.
fn grid() -> Grid {
    Grid {
        size: [24, 24, 24],
        cell_size: 1.0 / 24.0,
    }
}

/// A smoky column in the middle of the box, with an upward push.
fn seeded() -> Volume {
    let grid = grid();
    let mut volume = Volume {
        density: vec![0.0; grid.cell_count()],
        temperature: vec![0.0; grid.cell_count()],
        velocity: vec![[0.0; 3]; grid.cell_count()],
    };
    let (nx, ny) = (grid.size[0] as usize, grid.size[1] as usize);
    for z in 8..16 {
        for y in 2..20 {
            for x in 8..16 {
                let index = x + nx * (y + ny * z);
                volume.density[index] = 1.0;
                volume.temperature[index] = 1.0;
                volume.velocity[index] = [0.0, 0.4, 0.0];
            }
        }
    }
    volume
}

#[test]
fn the_quality_row_sets_both_fields() {
    let mut params = SimulationParams::default();
    for quality in Quality::ALL {
        params.set_quality(quality);
        assert_eq!(
            (params.grid_resolution, params.substeps),
            (quality.resolution(), quality.substeps()),
            "{} sets both numbers",
            quality.label()
        );
        assert_eq!(params.quality(), Some(quality), "the pair reads back");
    }
    assert_eq!(params.substeps, 4, "Ultra is the last level");
    // A custom pair matches no level.
    params.set_substeps(3);
    assert_eq!(params.quality(), None);
}

#[test]
fn the_graph_writes_the_resolution_and_the_substeps() {
    let mut document = presets::plume_document();
    assert!(document.graph.set_resolution(48));
    assert!(document.graph.set_substeps(1));
    assert_eq!(document.graph.simulation_settings(), Some((48, 1)));
    // Substeps stay inside 1 to 4.
    document.graph.set_substeps(9);
    assert_eq!(document.graph.simulation_settings(), Some((48, 4)));
}

#[test]
fn an_old_scene_without_quality_fields_loads_the_old_defaults() {
    let text = presets::plume_document().to_json().expect("json");
    let mut json: serde_json::Value = serde_json::from_str(&text).expect("value");
    strip(&mut json);
    let document = Document::parse_json(&json.to_string()).expect("an old scene");
    let default = SimulationParams::default();
    assert_eq!(
        document.graph.simulation_settings(),
        Some((default.grid_resolution, default.substeps)),
        "a scene without the two fields keeps the old numbers"
    );
}

/// Removes the two quality fields wherever they appear.
fn strip(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            map.remove("grid_resolution");
            map.remove("substeps");
            for (_, item) in map.iter_mut() {
                strip(item);
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                strip(item);
            }
        }
        _ => {}
    }
}

#[test]
fn a_substep_change_alters_the_result_at_a_fixed_frame() {
    let params = |substeps: u32| SimParams {
        substeps,
        pressure_iterations: 8,
        adaptive_substeps: false,
        ..SimParams::default()
    };
    let run = |substeps: u32| {
        let mut volume = seeded();
        let mut solver = CpuSolver::new(grid()).expect("the grid fits");
        for _ in 0..8 {
            solver.step(&mut volume, &params(substeps)).expect("a step");
        }
        let sum: f32 = volume.density.iter().sum();
        let speed: f32 = volume
            .velocity
            .iter()
            .map(|v| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt())
            .sum();
        assert!(sum.is_finite() && speed.is_finite(), "no NaN at {substeps}");
        (sum, speed)
    };
    let one = run(1);
    let four = run(4);
    assert_ne!(
        one, four,
        "one substep and four must not give the same frame: {one:?} {four:?}"
    );
}
