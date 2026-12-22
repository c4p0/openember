//! Every projection preset has to remove divergence from the flow.
//!
//! The limit is loose: it catches a solve whose result is dropped, which left
//! all of the divergence with one sweep a level.

use openember_core::{CpuSolver, Grid, ProjectionPreset, SimParams, Solver, Volume};
use openember_gpu::{GpuSolver, headless};

const SIDE: usize = 32;

fn grid() -> Grid {
    Grid {
        size: [SIDE as u32; 3],
        cell_size: 0.05,
    }
}

/// Still air with a ball that blows outward, so nearly all the flow diverges.
fn burst() -> Volume {
    let mut volume = Volume {
        density: vec![0.0; SIDE.pow(3)],
        temperature: vec![0.0; SIDE.pow(3)],
        velocity: vec![[0.0; 3]; SIDE.pow(3)],
    };
    for (index, velocity) in volume.velocity.iter_mut().enumerate() {
        let at = [index % SIDE, index / SIDE % SIDE, index / SIDE / SIDE]
            .map(|axis| (axis as f32 - 15.5) / 8.0);
        let far = at.iter().map(|axis| axis * axis).sum::<f32>();
        *velocity = at.map(|axis| axis * (-far).exp());
    }
    volume
}

fn params(preset: ProjectionPreset) -> SimParams {
    let mut params = SimParams {
        dt: 1.0e-4,
        substeps: 1,
        adaptive_substeps: false,
        buoyancy: 0.0,
        vorticity: 0.0,
        turbulence: 0.0,
        gravity: [0.0; 3],
        velocity_damping: 0.0,
        ..SimParams::default()
    };
    preset.apply(&mut params);
    params
}

/// Root mean square divergence away from the walls, in cells.
fn divergence(volume: &Volume) -> f32 {
    let at = |x: usize, y: usize, z: usize| volume.velocity[x + SIDE * (y + SIDE * z)];
    let mut sum = 0.0;
    let mut count = 0.0;
    for z in 2..SIDE - 2 {
        for y in 2..SIDE - 2 {
            for x in 2..SIDE - 2 {
                let value = at(x + 1, y, z)[0] - at(x - 1, y, z)[0] + at(x, y + 1, z)[1]
                    - at(x, y - 1, z)[1]
                    + at(x, y, z + 1)[2]
                    - at(x, y, z - 1)[2];
                sum += value * value * 0.25;
                count += 1.0;
            }
        }
    }
    (sum / count as f32).sqrt()
}

#[test]
fn every_preset_removes_divergence_on_the_cpu() {
    let start = divergence(&burst());
    for iterations in ProjectionPreset::ALL.map(ProjectionPreset::iterations) {
        let mut volume = burst();
        let params = SimParams {
            pressure_iterations: iterations,
            ..params(ProjectionPreset::Normal)
        };
        let mut solver = CpuSolver::new(grid()).expect("solver");
        solver.step(&mut volume, &params).expect("step");
        let left = divergence(&volume) / start;
        println!("cpu, {iterations} iterations: {left:.3} of the divergence is left");
        assert!(left < 0.92, "{iterations} iterations leave {left}");
    }
}

#[test]
fn every_preset_removes_divergence_on_the_gpu() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    let Ok(gpu) = headless() else { return };
    let start = divergence(&burst());
    for fused in [false, true] {
        for preset in ProjectionPreset::ALL {
            let params = params(preset);
            let mut solver =
                GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid()).expect("solver");
            solver.set_fused(fused);
            let mut volume = burst();
            solver.step(&mut volume, &params).expect("step");
            let left = divergence(&volume) / start;
            println!("gpu, fused {fused}, {preset:?}: {left:.3} of the divergence is left");
            assert!(left < 0.92, "{preset:?} leaves {left}, fused {fused}");
        }
    }
}
