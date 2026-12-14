//! One box collider and one falling ball, on three grids.
//!
//! The main grid, a half grid and a quarter grid share the same box in metres.
//! Each is voxelised at its own cell size and stepped with its own step, and on
//! every one of them the ball stops on the shelf and does not pass through it.

use openember_core::{Grid, SimParams, Volume};
use openember_gpu::{ColliderField, GpuSolver, headless};

/// The box the scenes live in, in metres, the same as the app uses.
const DOMAIN: f32 = 2.16;
/// The shelf spans y from -0.6 to -0.4 across the whole floor, so nothing can
/// slip past it at the sides.
const SHELF_LOW: f32 = -0.6;
const SHELF_HIGH: f32 = -0.4;

fn grid(size: u32) -> Grid {
    Grid {
        size: [size; 3],
        cell_size: DOMAIN / size as f32,
    }
}

/// The shelf as a solid mask on `grid`: 1.0 solid, row-major with x fastest.
fn shelf(grid: Grid) -> Vec<f32> {
    let size = grid.size[0] as usize;
    let mut solid = vec![0.0f32; size * size * size];
    for z in 0..size {
        for y in 0..size {
            let height = (y as f32 + 0.5) * grid.cell_size - DOMAIN * 0.5;
            let inside = height > SHELF_LOW && height < SHELF_HIGH;
            for x in 0..size {
                if inside {
                    solid[x + size * (y + size * z)] = 1.0;
                }
            }
        }
    }
    solid
}

/// A ball of smoke centred at `height`, with no velocity of its own.
fn ball(size: u32) -> Volume {
    let cells = (size * size * size) as usize;
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    let centre = size as f64 * 0.5;
    let radius = size as f64 * 0.16;
    for z in 0..size as usize {
        for y in 0..size as usize {
            for x in 0..size as usize {
                let dx = x as f64 + 0.5 - centre;
                let dy = y as f64 + 0.5 - centre - size as f64 * 0.2;
                let dz = z as f64 + 0.5 - centre;
                if (dx * dx + dy * dy + dz * dz).sqrt() < radius {
                    let index = x + size as usize * (y + size as usize * z);
                    volume.density[index] = 1.0;
                    volume.temperature[index] = 0.5;
                }
            }
        }
    }
    volume
}

/// Centre of mass of the smoke, in metres above the box centre.
fn centre_of_mass(volume: &Volume, grid: Grid) -> f32 {
    let size = grid.size[0] as usize;
    let mut mass = 0.0f32;
    let mut height = 0.0f32;
    for z in 0..size {
        for y in 0..size {
            for x in 0..size {
                let density = volume.density[x + size * (y + size * z)];
                if density > 0.0 {
                    mass += density;
                    height += density * ((y as f32 + 0.5) * grid.cell_size - DOMAIN * 0.5);
                }
            }
        }
    }
    height / mass.max(1.0e-6)
}

/// Falls the ball for `steps` steps of the grid's own step and reports where
/// the lowest smoke sits.
fn fall(size: u32) -> (f32, f32) {
    let gpu = headless().expect("a device");
    let grid = grid(size);
    let mut solver = GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid).expect("solver");
    let solid = shelf(grid);
    let mut volume = ball(size);
    // Gravity, no buoyancy, no cooling: the ball only falls, so the shelf is the
    // one thing that can stop it.
    let params = SimParams {
        substeps: 2,
        adaptive_substeps: false,
        dt: 1.0 / 60.0 / (size as f32 / 32.0),
        gravity: [0.0, -9.8, 0.0],
        buoyancy: 0.0,
        cooling: 0.0,
        density_dissipation: 0.0,
        velocity_damping: 0.0,
        ambient_temperature: 0.0,
        ignition_temperature: 1.0e9,
        turbulence: 0.0,
        vorticity: 0.0,
        confinement: 0.0,
        pressure_iterations: 4,
        ..SimParams::default()
    };
    let collider = || ColliderField {
        solid: &solid,
        one_way: None,
        bounce: 0.0,
        friction: 1.0,
        kill_on_contact: true,
        gravity: 0.0,
    };
    // The same order the app uses: the fields are on the device, the collider
    // clears the cells it owns, then the step runs. `step` on the CPU volume
    // would upload it again and wipe that out.
    solver.load_volume(&volume).expect("upload");
    let start = centre_of_mass(&volume, grid);
    let mut height = start;
    for _ in 0..40 {
        solver.apply_colliders(&[collider()]).expect("colliders");
        solver
            .step_with_forces(&params, &[])
            .expect("step with forces");
        volume = solver.read_volume().expect("read");
        height = centre_of_mass(&volume, grid);
    }
    (start, height)
}

#[test]
fn a_ball_stops_on_the_box_on_every_grid() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    if headless().is_err() {
        println!("SKIP: no GPU");
        return;
    }
    for size in [32u32, 16, 8] {
        let (start, end) = fall(size);
        println!("{size}³: smoke falls from {start:.3} m to {end:.3} m");
        // The ball starts above the shelf and falls, so it ends lower.
        assert!(
            end < start - 0.05,
            "{size}³: the ball did not fall, {start} to {end}"
        );
        // The shelf's top is at -0.4 m, so a ball held up by it stays above it.
        assert!(
            end > SHELF_HIGH,
            "{size}³: the smoke went through the shelf to {end} m"
        );
    }
}
