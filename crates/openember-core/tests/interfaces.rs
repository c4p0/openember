use std::path::Path;

use openember_core::{Exporter, Grid, IoError, SimError, SimParams, Solver, Volume};

struct UnitSolver;

impl Solver for UnitSolver {
    fn step(&mut self, _vol: &mut Volume, _p: &SimParams) -> Result<(), SimError> {
        Ok(())
    }
}

struct UnitExporter;

impl Exporter for UnitExporter {
    fn write(&self, _vol: &Volume, _grid: &Grid, _path: &Path) -> Result<(), IoError> {
        Ok(())
    }
}

#[test]
fn grid_and_volume_sizes_agree() {
    let grid = Grid {
        size: [16, 8, 4],
        cell_size: 0.25,
    };
    let cells = grid.cell_count();
    assert_eq!(cells, 16 * 8 * 4);

    let volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };

    assert_eq!(volume.density.len(), cells);
    assert_eq!(volume.temperature.len(), cells);
    assert_eq!(volume.velocity.len(), cells);
}

#[test]
fn default_params_are_finite() {
    let p = SimParams::default();
    let finite = [
        p.dt,
        p.buoyancy,
        p.vorticity,
        p.cooling,
        p.ambient_temperature,
        p.density_dissipation,
        p.gravity[0],
        p.gravity[1],
        p.gravity[2],
        p.wind[0],
        p.wind[1],
        p.wind[2],
        p.ignition_temperature,
        p.turbulence,
        p.velocity_damping,
    ];
    assert!(finite.iter().all(|value| value.is_finite()));
    assert!(p.dt > 0.0);
    assert!(p.substeps > 0);
    assert!(p.pressure_iterations > 0);
    assert!(p.ignition_temperature > p.ambient_temperature);
}

#[test]
fn solver_and_exporter_are_object_safe() {
    let mut volume = Volume::default();
    let mut solver: Box<dyn Solver> = Box::new(UnitSolver);
    let exporter: Box<dyn Exporter> = Box::new(UnitExporter);
    let grid = Grid {
        size: [1, 1, 1],
        cell_size: 1.0,
    };

    solver
        .step(&mut volume, &SimParams::default())
        .expect("unit solver succeeds");
    exporter
        .write(&volume, &grid, Path::new("volume.bin"))
        .expect("unit exporter succeeds");
}

#[test]
fn errors_have_real_messages() {
    let sim = SimError::DimensionMismatch {
        expected: 4,
        found: 2,
    };
    assert_eq!(
        sim.to_string(),
        "volume does not match grid: expected 4 cells, found 2"
    );
    let _: &dyn std::error::Error = &sim;

    let io = IoError::UnsupportedFormat {
        extension: "abc".to_string(),
    };
    assert_eq!(io.to_string(), "unsupported export format: abc");
    let _: &dyn std::error::Error = &io;
}
