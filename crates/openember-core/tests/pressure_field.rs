//! The pressure field the solver keeps is a real solve, not a divergence proxy.

use openember_core::{CpuSolver, Grid, SimParams, Solver, Volume};

fn grid() -> Grid {
    Grid {
        size: [16, 16, 16],
        cell_size: 0.0667,
    }
}

fn index(x: usize, y: usize, z: usize) -> usize {
    (z * 16 + y) * 16 + x
}

/// `-div v` by central differences over the cell centres, x-major like volume.
fn divergence(velocity: &[[f32; 3]]) -> Vec<f32> {
    let mut out = vec![0.0f32; velocity.len()];
    for z in 0..16usize {
        for y in 0..16usize {
            for x in 0..16usize {
                let xm = velocity[index(x.saturating_sub(1), y, z)][0];
                let xp = velocity[index((x + 1).min(15), y, z)][0];
                let ym = velocity[index(x, y.saturating_sub(1), z)][1];
                let yp = velocity[index(x, (y + 1).min(15), z)][1];
                let zm = velocity[index(x, y, z.saturating_sub(1))][2];
                let zp = velocity[index(x, y, (z + 1).min(15))][2];
                out[index(x, y, z)] = -((xp - xm) + (yp - ym) + (zp - zm)) * 0.5;
            }
        }
    }
    out
}

fn peak(values: &[f32]) -> f32 {
    values.iter().fold(0.0f32, |best, v| best.max(v.abs()))
}

/// A jet that spins: the flow pulls gas in at the foot and pushes it out at the
/// top, so the projection has real work and leaves a pressure field behind.
fn vortex_volume() -> Volume {
    let mut volume = Volume {
        density: vec![0.0; 16 * 16 * 16],
        temperature: vec![0.0; 16 * 16 * 16],
        velocity: vec![[0.0; 3]; 16 * 16 * 16],
    };
    for z in 0..16usize {
        for y in 0..16usize {
            for x in 0..16usize {
                let i = index(x, y, z);
                let dx = x as f32 - 7.5;
                let dz = z as f32 - 7.5;
                let radius = (dx * dx + dz * dz).sqrt().max(0.4);
                let in_jet = radius < 3.5 && y >= 2;
                if in_jet {
                    volume.density[i] = 1.0;
                    volume.temperature[i] = 1.0 + y as f32 * 0.2;
                }
                // Upward flow with a swirl and an outward flare near the top.
                let swirl = 2.0 / radius;
                let flare = if y > 10 { 0.6 } else { 0.0 };
                volume.velocity[i] = [
                    -dz * swirl + dx * flare,
                    if in_jet { 3.0 } else { 0.0 },
                    dx * swirl + dz * flare,
                ];
            }
        }
    }
    volume
}

#[test]
fn the_pressure_pass_differs_from_divergence_in_a_vortex_scene() {
    let g = grid();
    let mut solver = CpuSolver::new(g).expect("grid fits");
    let mut volume = vortex_volume();
    let before = divergence(&volume.velocity);
    let params = SimParams {
        vorticity: 3.0,
        buoyancy: 1.5,
        pressure_iterations: 20,
        ..SimParams::default()
    };
    for _ in 0..6 {
        solver.step(&mut volume, &params).expect("step");
    }

    let pressure = solver.pressure().to_vec();
    assert_eq!(pressure.len(), g.cell_count(), "one pressure per cell");
    assert!(
        peak(&pressure) > 1.0e-4,
        "the solve left no pressure: {}",
        peak(&pressure)
    );

    // The projection removed the divergence the flow started with, so the
    // pressure cannot be that divergence under another name.
    let after = divergence(&volume.velocity);
    assert!(
        peak(&after) < peak(&before) * 0.5,
        "the projection left the divergence: {} -> {}",
        peak(&before),
        peak(&after)
    );

    let differing = pressure
        .iter()
        .zip(before.iter())
        .filter(|(p, d)| ((*p + **d).abs()) > 0.2 * (p.abs().max(d.abs()) + 1.0e-6))
        .count();
    assert!(
        differing * 4 > pressure.len(),
        "pressure and divergence agree too often: {differing} of {}",
        pressure.len()
    );
}
