//! Open side walls: the wind carries the gas through the box.

use openember_core::{CpuSolver, Grid, SimParams, Solver, Volume};

/// A ball of smoke in the middle of the box, at the given temperature.
fn ball(size: [u32; 3], heat: f32) -> Volume {
    let mut volume = Volume {
        density: Vec::new(),
        temperature: Vec::new(),
        velocity: Vec::new(),
    };
    for z in 0..size[2] {
        for y in 0..size[1] {
            for x in 0..size[0] {
                let at = [x, y, z].map(|c| c as f32 + 0.5);
                let far = (0..3)
                    .map(|axis| (at[axis] / size[axis] as f32 - 0.5).powi(2))
                    .sum::<f32>()
                    .sqrt();
                let inside = if far < 0.2 { 1.0 } else { 0.0 };
                volume.density.push(inside);
                volume.temperature.push(inside * heat);
                volume.velocity.push([0.0; 3]);
            }
        }
    }
    volume
}

fn still(open_sides: bool) -> SimParams {
    SimParams {
        buoyancy: 0.0,
        gravity: [0.0; 3],
        vorticity: 0.0,
        confinement: 0.0,
        turbulence: 0.0,
        cooling: 0.0,
        density_dissipation: 0.0,
        velocity_damping: 0.0,
        ambient_temperature: 0.0,
        open_sides,
        ..SimParams::default()
    }
}

fn run(size: [u32; 3], volume: &mut Volume, params: &SimParams, steps: u32) {
    let grid = Grid {
        size,
        cell_size: 2.0 / size[0] as f32,
    };
    let mut solver = CpuSolver::new(grid).expect("solver");
    for _ in 0..steps {
        solver.step(volume, params).expect("step");
    }
}

fn mass(volume: &Volume) -> f32 {
    volume.density.iter().sum()
}

/// Centre of the smoke along x, as a share of the box.
fn centre_x(volume: &Volume, nx: u32) -> f32 {
    let moment: f32 = volume
        .density
        .iter()
        .enumerate()
        .map(|(i, density)| density * ((i as u32 % nx) as f32 + 0.5))
        .sum();
    moment / mass(volume) / nx as f32
}

#[test]
fn the_wind_carries_smoke_through_open_sides_only() {
    let size = [32; 3];
    let drift = |open| {
        let params = SimParams {
            wind: [1.0, 0.0, 0.0],
            ..still(open)
        };
        let mut volume = ball(size, 0.0);
        run(size, &mut volume, &params, 60);
        centre_x(&volume, size[0]) - 0.5
    };
    let (open, closed) = (drift(true), drift(false));
    println!("drift: open {open}, closed {closed}");
    // One second towards 1 m/s in a box of 2 m, pulled at one per second:
    // the distance is e^-1 = 0.37 m, or 0.18 of the box.
    assert!((0.13..0.23).contains(&open), "open sides move it {open}");
    assert!(open > closed.abs() * 5.0, "closed {closed}, open {open}");
}

#[test]
fn smoke_leaves_through_any_open_side() {
    let size = [24, 20, 27];
    for wind in [
        [2.0, 0.0, 0.0],
        [-2.0, 0.0, 0.0],
        [0.0, 0.0, 2.0],
        [0.0, 0.0, -2.0],
    ] {
        let params = SimParams {
            wind,
            ..still(true)
        };
        let mut volume = ball(size, 0.0);
        let before = mass(&volume);
        run(size, &mut volume, &params, 240);
        let left = mass(&volume) / before;
        assert!(left < 0.02, "{wind:?} leaves {left} of the smoke");
        // The gas that came in moves at the wind and not faster.
        let speed = volume
            .velocity
            .iter()
            .map(|v| (v[0] * wind[0] + v[2] * wind[2]) / 2.0)
            .sum::<f32>()
            / volume.velocity.len() as f32;
        assert!((1.6..2.1).contains(&speed), "{wind:?} gives {speed}");
    }
}

#[test]
fn air_at_rest_stays_at_rest_under_gravity() {
    let size = [16; 3];
    let params = SimParams {
        gravity: [0.0, -9.8, 0.0],
        ambient_temperature: 0.5,
        ..still(true)
    };
    let mut volume = ball(size, 0.0);
    volume.temperature.fill(0.5);
    let before = volume.density.clone();
    run(size, &mut volume, &params, 60);
    assert!(volume.velocity.iter().flatten().all(|v| v.abs() < 1.0e-4));
    let moved = volume
        .density
        .iter()
        .zip(&before)
        .fold(0.0f32, |top, (a, b)| top.max((a - b).abs()));
    assert!(moved < 1.0e-3, "still smoke moved by {moved}");
}

#[test]
fn air_that_comes_in_is_at_the_ambient_temperature() {
    let size = [20; 3];
    let params = SimParams {
        wind: [1.5, 0.0, 0.0],
        ambient_temperature: 0.4,
        ..still(true)
    };
    let mut volume = ball(size, 2.0);
    volume.temperature.fill(3.0);
    run(size, &mut volume, &params, 300);
    for heat in &volume.temperature {
        assert!((heat - 0.4).abs() < 0.05, "the box still holds {heat}");
    }
}

#[test]
fn a_hot_plume_stays_bounded_on_any_shape() {
    for size in [[1, 1, 1], [2, 3, 1], [17, 24, 9], [33, 33, 33], [5, 40, 12]] {
        for iterations in [1, 4, 16] {
            let params = SimParams {
                open_sides: true,
                pressure_iterations: iterations,
                wind: [0.7, 0.0, -0.4],
                ..SimParams::default()
            };
            let mut volume = ball(size, 3.0);
            run(size, &mut volume, &params, 150);
            let top = volume
                .velocity
                .iter()
                .flatten()
                .fold(0.0f32, |top, v| top.max(v.abs()));
            assert!(top < 20.0, "{size:?}, {iterations}: speed {top}");
            assert!(volume.density.iter().all(|d| (0.0..=1.01).contains(d)));
        }
    }
}
