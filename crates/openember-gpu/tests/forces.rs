//! Numbers from the force pass: the sign and scale of each force kind.
//!
//! Every test asks for a headless device. When none is present the test prints
//! `SKIP` and returns, the same rule as `tests/gpu.rs`.

mod common;

use common::{has_gpu, index, run, wind};
use openember_gpu::ForceSpec;

#[test]
fn wind_adds_strength_times_dt_on_one_channel() {
    if !has_gpu() {
        return;
    }
    let volume = run(&[wind([1.0, 0.0, 0.0], 4.0, 4)]).expect("wind step");
    let i = index(16, 16, 16);
    let expected = 4.0 / 60.0;
    assert!(
        (volume.velocity[i][0] - expected).abs() < 2.0e-3,
        "vx {} is not {expected}",
        volume.velocity[i][0]
    );
    // The pressure solve leaves a few 1e-8 behind on the other channels.
    assert!(
        volume.velocity[i][1].abs() < 1.0e-5,
        "vy {}",
        volume.velocity[i][1]
    );
    assert!(
        volume.velocity[i][2].abs() < 1.0e-5,
        "vz {}",
        volume.velocity[i][2]
    );
}

#[test]
fn vortex_turns_the_other_way_on_each_side() {
    if !has_gpu() {
        return;
    }
    let force = ForceSpec {
        kind: 2,
        mask: 4 | 8 | 16,
        strength: 6.0,
        radius: 0.8,
        axis: [0.0, 1.0, 0.0, 0.0],
        ..ForceSpec::default()
    };
    let volume = run(&[force]).expect("vortex step");
    let right = volume.velocity[index(24, 16, 16)];
    let left = volume.velocity[index(8, 16, 16)];
    // cross(+y, +x) points to -z, so the right side turns towards -z.
    assert!(right[2] < -1.0e-4, "right side vz {}", right[2]);
    assert!(left[2] > 1.0e-4, "left side vz {}", left[2]);
    assert!(right[0].abs() < 5.0e-3, "right side vx {}", right[0]);
    assert!(left[0].abs() < 5.0e-3, "left side vx {}", left[0]);
    assert!(right[2].abs() > 10.0 * right[0].abs());
}

#[test]
fn point_force_pulls_or_pushes() {
    if !has_gpu() {
        return;
    }
    let base = ForceSpec {
        kind: 3,
        mask: 4 | 8 | 16,
        strength: 5.0,
        radius: 1.0,
        ..ForceSpec::default()
    };
    let pull = run(&[ForceSpec { attract: 1, ..base }]).expect("attract step");
    let push = run(&[base]).expect("push step");
    let i = index(24, 16, 16);
    let point = [0.425, 0.025, 0.025];
    let to_centre = [-point[0], -point[1], -point[2]];
    let dot = |v: [f32; 3]| v[0] * to_centre[0] + v[1] * to_centre[1] + v[2] * to_centre[2];
    assert!(
        dot(pull.velocity[i]) > 1.0e-4,
        "pull {}",
        dot(pull.velocity[i])
    );
    assert!(
        dot(push.velocity[i]) < -1.0e-4,
        "push {}",
        dot(push.velocity[i])
    );
}

#[test]
fn directional_adds_strength_times_dt() {
    if !has_gpu() {
        return;
    }
    let force = ForceSpec {
        kind: 4,
        mask: 8,
        strength: 3.0,
        axis: [0.0, 1.0, 0.0, 0.0],
        ..ForceSpec::default()
    };
    let volume = run(&[force]).expect("directional step");
    let i = index(16, 16, 16);
    assert!(
        (volume.velocity[i][1] - 3.0 / 60.0).abs() < 2.0e-3,
        "vy {}",
        volume.velocity[i][1]
    );
}

#[test]
fn noise_is_finite_and_varies_between_cells() {
    if !has_gpu() {
        return;
    }
    let force = ForceSpec {
        kind: 0,
        mask: 4 | 8 | 16,
        strength: 5.0,
        scale: 0.3,
        speed: 1.0,
        octaves: 3,
        seed: 7,
        ..ForceSpec::default()
    };
    let volume = run(&[force]).expect("noise step");
    let a = volume.velocity[index(16, 16, 16)];
    let b = volume.velocity[index(17, 16, 16)];
    assert!(a.iter().all(|v| v.is_finite()));
    let speed = |v: [f32; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    assert!(speed(a) > 1.0e-4, "noise gave {a:?}");
    assert!((a[0] - b[0]).abs() > 1.0e-6, "noise is flat: {a:?} {b:?}");
}
