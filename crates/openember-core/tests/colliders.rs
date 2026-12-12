//! Solids block smoke, and the feel of a hit changes the result.

use openember_core::{ColliderSolid, CpuSolver, Grid, SimParams, Solver, Volume};

/// A 24 cell grid over one metre: cells are about 4 cm across.
fn grid() -> Grid {
    Grid {
        size: [24, 24, 24],
        cell_size: 1.0 / 24.0,
    }
}

/// Density and temperature around the middle, at the bottom, and a full column.
fn seeded() -> Volume {
    let grid = grid();
    let cells = grid.cell_count();
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    let (nx, ny) = (grid.size[0] as usize, grid.size[1] as usize);
    for z in 8..16 {
        for y in 2..20 {
            for x in 8..16 {
                let index = x + nx * (y + ny * z);
                volume.density[index] = 1.0;
                volume.temperature[index] = 1.0;
                volume.velocity[index] = [0.0, 0.5, 0.0];
            }
        }
    }
    volume
}

/// A floor plane at a little above the bottom of the box.
fn floor_plane(grid: Grid) -> Vec<f32> {
    let mut solid = vec![0.0; grid.cell_count()];
    let nx = grid.size[0] as usize;
    let ny = grid.size[1] as usize;
    let half = ny as f32 * 0.5;
    for z in 0..grid.size[2] as usize {
        for y in 0..ny {
            // Solid where the cell centre is below y = -0.42.
            let world_y = (y as f32 + 0.5 - half) * grid.cell_size;
            if world_y <= -0.42 {
                for x in 0..nx {
                    solid[x + nx * (y + ny * z)] = 1.0;
                }
            }
        }
    }
    solid
}

/// Mean density in the cells the plane owns.
fn below_plane_mean(volume: &Volume, grid: Grid) -> f32 {
    let nx = grid.size[0] as usize;
    let ny = grid.size[1] as usize;
    let half = ny as f32 * 0.5;
    let mut total = 0.0;
    let mut count = 0;
    for z in 0..grid.size[2] as usize {
        for y in 0..ny {
            let world_y = (y as f32 + 0.5 - half) * grid.cell_size;
            if world_y <= -0.42 {
                for x in 0..nx {
                    total += volume.density[x + nx * (y + ny * z)];
                    count += 1;
                }
            }
        }
    }
    if count == 0 {
        0.0
    } else {
        total / count as f32
    }
}

#[test]
fn density_behind_a_plane_stays_zero() {
    let grid = grid();
    let mut volume = seeded();
    let mut solver = CpuSolver::new(grid).expect("grid fits");
    solver.set_colliders(vec![ColliderSolid::new(floor_plane(grid))]);
    let params = SimParams {
        substeps: 2,
        pressure_iterations: 8,
        ..SimParams::default()
    };
    for _ in 0..10 {
        solver.step(&mut volume, &params).expect("step");
    }
    let behind = below_plane_mean(&volume, grid);
    assert_eq!(behind, 0.0, "the plane must own its cells: {behind}");
}

#[test]
fn a_collider_changes_the_density_at_a_test_cell() {
    let grid = grid();
    let params = SimParams {
        substeps: 2,
        pressure_iterations: 8,
        ..SimParams::default()
    };
    // Sample a cell just above the plane, in the path of the smoke.
    let nx = grid.size[0] as usize;
    let ny = grid.size[1] as usize;
    let _half = ny as f32 * 0.5;
    let y = ((ny as f32 * 0.5) + (-0.36 / grid.cell_size)).round() as usize;
    let probe = 12 + nx * (y + ny * 12);

    let mut free = seeded();
    let mut open_solver = CpuSolver::new(grid).expect("grid fits");
    for _ in 0..8 {
        open_solver.step(&mut free, &params).expect("step");
    }

    let mut blocked = seeded();
    let mut solid_solver = CpuSolver::new(grid).expect("grid fits");
    solid_solver.set_colliders(vec![ColliderSolid::new(floor_plane(grid))]);
    for _ in 0..8 {
        solid_solver.step(&mut blocked, &params).expect("step");
    }

    let without = free.density[probe];
    let with = blocked.density[probe];
    println!("density at cell {probe}: without {without:.4}, with {with:.4}");
    assert!(
        (without - with).abs() > 1.0e-4,
        "the collider must change this cell: without {without}, with {with}"
    );
}

#[test]
fn kill_on_contact_clears_the_touching_cells() {
    let grid = grid();
    let mut volume = seeded();
    let mut solver = CpuSolver::new(grid).expect("grid fits");
    solver.set_colliders(vec![
        ColliderSolid::new(floor_plane(grid)).with_feel(0.0, 0.0, true),
    ]);
    let params = SimParams {
        substeps: 1,
        pressure_iterations: 4,
        ..SimParams::default()
    };
    solver.step(&mut volume, &params).expect("step");
    assert_eq!(below_plane_mean(&volume, grid), 0.0);
    let total: f32 = volume.density.iter().sum();
    assert!(
        total.is_finite() && total > 0.0,
        "the free cells keep smoke"
    );
}
