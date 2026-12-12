//! Shape sampling: inside, outside, hollow, ring and falloff.

use openember_graph::sample::weight;
use openember_graph::{Falloff, FalloffMode, Hole, HoleKind, ShapeParams};

#[test]
fn a_box_samples_inside_its_volume_and_not_outside() {
    let shape = ShapeParams::boxed([0.4, 0.2, 0.6], [0.1, -0.2, 0.05]);
    assert_eq!(weight(&shape, [0.1, -0.2, 0.05]), 1.0, "centre");
    assert_eq!(weight(&shape, [0.29, -0.2, 0.05]), 1.0, "near the +x face");
    assert_eq!(weight(&shape, [0.31, -0.2, 0.05]), 0.0, "past the +x face");
    assert_eq!(weight(&shape, [0.1, -0.05, 0.05]), 0.0, "past the +y face");
    assert_eq!(weight(&shape, [0.1, -0.2, 0.36]), 0.0, "past the +z face");
}

#[test]
fn a_sphere_samples_inside_its_volume_and_not_outside() {
    let shape = ShapeParams::sphere(0.5, [0.0, 0.0, 0.0]);
    assert_eq!(weight(&shape, [0.0, 0.0, 0.0]), 1.0, "centre");
    assert_eq!(weight(&shape, [0.4, 0.0, 0.0]), 1.0, "just inside");
    assert_eq!(weight(&shape, [0.6, 0.0, 0.0]), 0.0, "just outside");
    assert_eq!(weight(&shape, [0.0, 0.51, 0.0]), 0.0, "outside along y");
}

#[test]
fn a_hollow_sphere_has_an_empty_core() {
    let shape = ShapeParams::sphere(0.5, [0.0, 0.0, 0.0]).with_shell(0.1);
    assert_eq!(weight(&shape, [0.46, 0.0, 0.0]), 1.0, "inside the shell");
    assert_eq!(weight(&shape, [0.2, 0.0, 0.0]), 0.0, "the core is empty");
    assert_eq!(weight(&shape, [0.55, 0.0, 0.0]), 0.0, "outside the ball");
}

#[test]
fn a_torus_puts_nothing_in_its_middle_hole() {
    let shape = ShapeParams::torus(0.5, 0.15, [0.0, 0.0, 0.0]);
    assert_eq!(weight(&shape, [0.0, 0.0, 0.0]), 0.0, "middle hole");
    assert_eq!(weight(&shape, [0.5, 0.0, 0.0]), 1.0, "inside the ring");
    assert_eq!(weight(&shape, [0.5, 0.16, 0.0]), 0.0, "above the tube");
    assert_eq!(weight(&shape, [0.8, 0.0, 0.0]), 0.0, "outside the ring");
}

#[test]
fn a_falloff_of_zero_equals_no_falloff() {
    let plain = ShapeParams::sphere(0.5, [0.0, 0.0, 0.0]);
    let zero = plain.clone().with_falloff(Falloff {
        mode: FalloffMode::Radial,
        distance: 0.0,
    });
    assert!(!zero.falloff.is_active());
    for point in [
        [0.0, 0.0, 0.0],
        [0.49, 0.0, 0.0],
        [0.4, 0.1, 0.1],
        [0.6, 0.0, 0.0],
    ] {
        assert_eq!(weight(&plain, point), weight(&zero, point), "{point:?}");
    }
}

#[test]
fn a_radial_falloff_softens_the_rim() {
    let shape = ShapeParams::sphere(0.5, [0.0, 0.0, 0.0]).with_falloff(Falloff::radial(0.2));
    assert_eq!(weight(&shape, [0.0, 0.0, 0.0]), 1.0, "the middle is full");
    let rim = weight(&shape, [0.45, 0.0, 0.0]);
    assert!(rim > 0.0 && rim < 1.0, "the rim is soft, got {rim}");
    assert_eq!(weight(&shape, [0.55, 0.0, 0.0]), 0.0);
}

#[test]
fn a_hole_is_cut_out_of_the_shape() {
    let shape =
        ShapeParams::sphere(0.5, [0.0, 0.0, 0.0]).with_hole(Hole::sphere(0.3, [0.25, 0.0, 0.0]));
    assert_eq!(weight(&shape, [0.25, 0.0, 0.0]), 0.0, "inside the hole");
    assert_eq!(weight(&shape, [0.0, 0.0, 0.0]), 1.0, "outside the hole");
}

#[test]
fn a_rotation_moves_the_shape() {
    let mut shape = ShapeParams::boxed([0.4, 0.1, 0.1], [0.0, 0.0, 0.0]);
    assert_eq!(weight(&shape, [0.0, 0.15, 0.0]), 0.0);
    shape.rotation = [0.0, 0.0, 90.0];
    assert_eq!(weight(&shape, [0.0, 0.15, 0.0]), 1.0, "turned a quarter");
    assert_eq!(
        weight(&shape, [0.15, 0.0, 0.0]),
        0.0,
        "the old axis is thin"
    );
}

#[test]
fn a_cylinder_hole_can_be_any_primitive() {
    let shape = ShapeParams::sphere(0.6, [0.0, 0.0, 0.0]).with_hole(Hole {
        kind: HoleKind::Cylinder,
        size: [0.2, 1.0, 0.2],
        position: [0.0; 3],
    });
    assert_eq!(
        weight(&shape, [0.0, 0.3, 0.0]),
        0.0,
        "inside the cylinder hole"
    );
    assert_eq!(weight(&shape, [0.0, 0.0, 0.5]), 1.0, "inside the ball");
    assert_eq!(weight(&shape, [0.0, 0.0, 0.7]), 0.0, "outside the ball");
}
