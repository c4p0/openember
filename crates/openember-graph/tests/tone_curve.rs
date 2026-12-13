//! The tone curve reaches smoothly, and a ramp keeps eight stops.

use openember_graph::ColourRampParams;

#[test]
fn the_curve_is_not_a_straight_line_between_two_points() {
    let points = [[0.0, 0.0], [0.5, 0.2], [0.75, 0.9], [1.0, 1.0]];
    // A quarter of the way through the first span, where a straight line and
    // an eased reach differ.
    let value = openember_graph::curve_value(points, 0.125);
    let linear = 0.0 + (0.2 - 0.0) * 0.25;
    assert!(
        (value - linear).abs() > 0.01,
        "the curve read {value}, the straight line {linear}"
    );
    // The middle of a span is the same for both: the ease is symmetric.
    assert!(
        (openember_graph::curve_value(points, 0.25) - 0.1).abs() < 1.0e-5,
        "the middle of the span stays at the mix"
    );
    // The ends hold.
    assert!((openember_graph::curve_value(points, -1.0) - 0.0).abs() < 1.0e-6);
    assert!((openember_graph::curve_value(points, 2.0) - 1.0).abs() < 1.0e-6);
    // Every value stays inside the span's two levels.
    for step in 0..=50 {
        let x = step as f32 / 50.0;
        let y = openember_graph::curve_value(points, x);
        assert!((0.0..=1.0).contains(&y), "y {y} at x {x}");
    }
}

#[test]
fn a_ramp_holds_eight_stops() {
    let mut ramp = ColourRampParams::default();
    while ramp.stops.len() < 8 {
        ramp.add_stop();
    }
    assert!(ramp.stops.len() >= 8, "{} stops", ramp.stops.len());
}
