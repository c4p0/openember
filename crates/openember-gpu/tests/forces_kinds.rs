//! The four force kinds, measured on the solver.

mod common;

use openember_core::Volume;
use openember_gpu::ForceSpec;

use common::{empty, has_gpu, index, params, seeded, wind};

/// Speed of one velocity vector.
fn cell_speed(v: [f32; 3]) -> f32 {
    v[0].hypot(v[1]).hypot(v[2])
}

/// The x centroid of the density, weighted by density.
fn density_centre_x(volume: &Volume) -> f32 {
    let mut weight = 0.0;
    let mut sum = 0.0;
    for z in 0..32 {
        for y in 0..32 {
            for x in 0..32 {
                let d = volume.density[index(x, y, z)];
                weight += d;
                sum += d * x as f32;
            }
        }
    }
    if weight > 0.0 { sum / weight } else { 0.0 }
}

fn blob() -> Volume {
    let mut volume = empty();
    for z in 12..20 {
        for y in 12..20 {
            for x in 12..20 {
                volume.density[index(x, y, z)] = 1.0;
            }
        }
    }
    volume
}

fn drag(mask: u32) -> ForceSpec {
    ForceSpec {
        kind: 3,
        mask,
        strength: 8.0,
        size: [2.0, 2.0, 2.0, 1.0],
        ..ForceSpec::default()
    }
}

fn vortex(strength: f32, mask: u32) -> ForceSpec {
    ForceSpec {
        kind: 2,
        mask,
        strength,
        axis: [0.0, 1.0, 0.0, 0.0],
        radius: 1.0,
        size: [2.0, 2.0, 2.0, 1.0],
        ..ForceSpec::default()
    }
}

fn step_with(volume: &Volume, forces: &[ForceSpec]) -> Volume {
    let mut solver = seeded(volume).expect("seed");
    solver
        .step_with_forces(&params(), forces)
        .expect("forced step");
    solver.read_volume().expect("read")
}

#[test]
fn wind_moves_density_downstream() {
    if !has_gpu() {
        return;
    }
    let still = step_with(&blob(), &[]);
    let pushed = step_with(&blob(), &[wind([1.0, 0.0, 0.0], 20.0, 4 | 8 | 16 | 1)]);
    let before = density_centre_x(&still);
    let after = density_centre_x(&pushed);
    println!("density centre x without wind {before:.3}, with wind {after:.3}");
    assert!(
        after > before + 0.05,
        "density did not move downstream: {before} to {after}"
    );
}

#[test]
fn vortex_adds_tangential_velocity() {
    if !has_gpu() {
        return;
    }
    let cell = 0.05;
    let volume = step_with(&empty(), &[vortex(12.0, 4 | 8 | 16)]);
    // A cell beside the axis at the box centre: the swirl must be tangential.
    let x = 20;
    let y = 16;
    let z = 16;
    let v = volume.velocity[index(x, y, z)];
    let radial = (x as f32 - 16.0) * cell;
    let tangential = v[2].abs();
    let radial_speed = v[0].abs();
    println!(
        "vortex cell speed {:.3}, tangential z {:.3}, radial x {:.3}",
        cell_speed(v),
        tangential,
        radial_speed
    );
    let _ = radial;
    assert!(tangential > 1.0e-3, "no tangential velocity: {v:?}");
    assert!(
        tangential > radial_speed * 2.0,
        "the swirl is mostly radial: {v:?}"
    );
}

#[test]
fn drag_lowers_speed() {
    if !has_gpu() {
        return;
    }
    let mask = 4 | 8 | 16;
    let free = step_with(&empty(), &[wind([1.0, 0.0, 0.0], 6.0, mask)]);
    let damped = step_with(&empty(), &[wind([1.0, 0.0, 0.0], 6.0, mask), drag(mask)]);
    let i = index(16, 16, 16);
    let fast = cell_speed(free.velocity[i]);
    let slow = cell_speed(damped.velocity[i]);
    println!("speed without drag {fast:.4}, with drag {slow:.4}");
    assert!(fast > 0.0);
    assert!(
        slow < fast * 0.9,
        "drag did not slow the flow: {fast} to {slow}"
    );
}

#[test]
fn a_strong_force_stays_finite_for_60_steps() {
    if !has_gpu() {
        return;
    }
    let mask = 4 | 8 | 16 | 1 | 2;
    let forces = [
        ForceSpec {
            strength: 1.0e6,
            ..wind([1.0, 1.0, 1.0], 1.0e6, mask)
        },
        ForceSpec {
            strength: 1.0e6,
            ..vortex(1.0e6, mask)
        },
        harness_noise(mask),
    ];
    let mut solver = seeded(&blob()).expect("seed");
    for step in 0..60 {
        solver
            .step_with_forces(&params(), &forces)
            .unwrap_or_else(|error| panic!("step {step} failed: {error}"));
    }
    let volume = solver.read_volume().expect("read");
    for (i, v) in volume.velocity.iter().enumerate() {
        assert!(
            v.iter().all(|c| c.is_finite()),
            "velocity {i} went bad: {v:?}"
        );
        assert!(volume.density[i].is_finite(), "density {i} went bad");
        assert!(
            volume.temperature[i].is_finite(),
            "temperature {i} went bad"
        );
    }
}

fn harness_noise(mask: u32) -> ForceSpec {
    ForceSpec {
        kind: 0,
        mask,
        strength: 1.0e6,
        scale: 0.4,
        size: [2.0, 2.0, 2.0, 1.0],
        ..ForceSpec::default()
    }
}
