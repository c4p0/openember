//! The per-cell mask pass. A test prints `SKIP` and returns with no device.

mod common;

use common::{SIZE, empty, has_gpu, index, seeded};
use openember_core::{SimError, Volume};
use openember_gpu::MaskField;

fn cells() -> usize {
    (SIZE * SIZE * SIZE) as usize
}

/// A volume with a 4x4x4 block of density 0.5, temperature 0.4 and velocity
/// `[1, 2, 3]` from cell 14 to 17.
fn block() -> Volume {
    let mut volume = empty();
    for z in 14..18 {
        for y in 14..18 {
            for x in 14..18 {
                let i = index(x, y, z);
                volume.density[i] = 0.5;
                volume.temperature[i] = 0.4;
                volume.velocity[i] = [1.0, 2.0, 3.0];
            }
        }
    }
    volume
}

/// A factor field that is `value` everywhere.
fn flat(value: f32) -> Vec<f32> {
    vec![value; cells()]
}

/// A factor field that is `inside` in the block and `outside` elsewhere.
fn block_field(inside: f32, outside: f32) -> Vec<f32> {
    let mut field = vec![outside; cells()];
    for z in 14..18 {
        for y in 14..18 {
            for x in 14..18 {
                field[index(x, y, z)] = inside;
            }
        }
    }
    field
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn a_mask_scales_only_its_channel() {
    if !has_gpu() {
        return;
    }
    let mut solver = seeded(&block()).expect("seeded solver");
    let before = solver.read_volume().expect("read before");
    solver
        .apply_masks(&[MaskField {
            factor: &flat(0.5),
            channels: 1,
        }])
        .expect("mask");
    let after = solver.read_volume().expect("read after");

    let i = index(15, 15, 15);
    assert!(before.density[i] > 0.1, "the block has density");
    assert!(
        close(after.density[i], before.density[i] * 0.5),
        "density {} was {}",
        after.density[i],
        before.density[i]
    );
    assert!(close(after.temperature[i], before.temperature[i]), "heat");
    for axis in 0..3 {
        assert!(
            close(after.velocity[i][axis], before.velocity[i][axis]),
            "velocity {axis} changed"
        );
    }
}

#[test]
fn chained_masks_multiply() {
    if !has_gpu() {
        return;
    }
    let mut solver = seeded(&block()).expect("seeded solver");
    let before = solver.read_volume().expect("read before");
    let half = flat(0.5);
    solver
        .apply_masks(&[
            MaskField {
                factor: &half,
                channels: 1,
            },
            MaskField {
                factor: &half,
                channels: 1,
            },
        ])
        .expect("mask");
    let after = solver.read_volume().expect("read after");

    let i = index(15, 15, 15);
    assert!(
        close(after.density[i], before.density[i] * 0.25),
        "density {} was {}",
        after.density[i],
        before.density[i]
    );
}

#[test]
fn an_inverted_mask_is_the_other_way() {
    if !has_gpu() {
        return;
    }
    let mut solver = seeded(&block()).expect("seeded solver");
    let before = solver.read_volume().expect("read before");
    solver
        .apply_masks(&[MaskField {
            factor: &block_field(0.0, 1.0),
            channels: 1,
        }])
        .expect("mask");
    let after = solver.read_volume().expect("read after");

    let inside = index(15, 15, 15);
    assert_eq!(after.density[inside], 0.0, "the block is cleared");
    assert_eq!(after.density[index(16, 16, 17)], 0.0, "cleared at the edge");
    assert!(before.density[inside] > 0.1, "it held density before");
}

#[test]
fn a_velocity_channel_mask_scales_that_component() {
    if !has_gpu() {
        return;
    }
    let mut solver = seeded(&block()).expect("seeded solver");
    let before = solver.read_volume().expect("read before");
    solver
        .apply_masks(&[MaskField {
            factor: &flat(0.0),
            channels: 4,
        }])
        .expect("mask");
    let after = solver.read_volume().expect("read after");

    let i = index(15, 15, 15);
    assert_eq!(after.velocity[i][0], 0.0, "velocity x is cleared");
    assert!(close(after.velocity[i][1], before.velocity[i][1]), "y");
    assert!(close(after.velocity[i][2], before.velocity[i][2]), "z");
    assert!(close(after.density[i], before.density[i]), "density");
}

#[test]
fn an_empty_mask_list_changes_nothing() {
    if !has_gpu() {
        return;
    }
    let mut solver = seeded(&block()).expect("seeded solver");
    let before = solver.read_volume().expect("read before");
    solver.apply_masks(&[]).expect("empty masks");
    let after = solver.read_volume().expect("read after");

    for i in 0..cells() {
        assert_eq!(after.density[i].to_bits(), before.density[i].to_bits());
        assert_eq!(
            after.temperature[i].to_bits(),
            before.temperature[i].to_bits()
        );
        for axis in 0..3 {
            assert_eq!(
                after.velocity[i][axis].to_bits(),
                before.velocity[i][axis].to_bits()
            );
        }
    }
}

#[test]
fn a_wrong_factor_length_is_an_error() {
    if !has_gpu() {
        return;
    }
    let mut solver = seeded(&block()).expect("seeded solver");
    let short = flat(1.0)[..8].to_vec();
    let error = solver
        .apply_masks(&[MaskField {
            factor: &short,
            channels: 1,
        }])
        .expect_err("a short factor is an error");
    assert!(
        matches!(error, SimError::DimensionMismatch { .. }),
        "{error}"
    );
}

/// The device keeps the factors between calls, so a call must notice when the
/// caller changed them, and a slot must not keep those of another mask.
#[test]
fn a_mask_that_changed_is_sent_again() {
    if !has_gpu() {
        return;
    }
    let mut solver = seeded(&block()).expect("seeded solver");
    let i = index(15, 15, 15);
    let mut density = solver.read_volume().expect("read before").density[i];
    let (half, mut changing) = (flat(0.5), flat(0.5));
    let mut apply = |factors: &[&[f32]], scale: f32| {
        let masks: Vec<MaskField<'_>> = factors
            .iter()
            .map(|factor| MaskField {
                factor,
                channels: 1,
            })
            .collect();
        solver.apply_masks(&masks).expect("mask");
        density *= scale;
        let after = solver.read_volume().expect("read after").density[i];
        assert!(close(after, density), "density {after}, not {density}");
    };
    apply(&[&half], 0.5);
    apply(&[&half], 0.5);
    changing[i] = 0.75;
    apply(&[&changing], 0.75);
    // The first slot takes another mask and a second slot is made.
    apply(&[&half, &changing], 0.375);
    apply(&[&changing, &half], 0.375);
}
