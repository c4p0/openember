//! The shape's own scale and emit speed: a keyed scale must grow a mesh, and a
//! keyed speed must change how fast the gas leaves without changing direction.

use std::path::Path;

use openember_core::Grid;
use openember_graph::document::Document;
use openember_graph::presets;
use openember_graph::sample::emitter_fields;

/// The repo root, so `assets/meshes/...` resolves from a crate test.
fn root() -> &'static Path {
    Path::new("../..")
}

/// Sets one field on every Shape node of a document.
fn set_shapes(document: &mut Document, change: impl Fn(&mut openember_graph::params::ShapeParams)) {
    let ids: Vec<_> = document
        .graph
        .nodes()
        .iter()
        .filter(|node| matches!(node.kind, openember_graph::NodeKind::Shape(_)))
        .map(|node| node.id)
        .collect();
    for id in ids {
        if let Some(node) = document.graph.node_mut(id)
            && let openember_graph::NodeKind::Shape(shape) = &mut node.kind
        {
            change(shape);
        }
    }
}

/// The largest distance from the centroid of a point set.
fn spread(points: &[[f32; 3]]) -> f32 {
    let count = points.len().max(1) as f32;
    let mut centre = [0.0; 3];
    for point in points {
        for (slot, value) in centre.iter_mut().zip(point) {
            *slot += value / count;
        }
    }
    points
        .iter()
        .map(|point| {
            let d = [
                point[0] - centre[0],
                point[1] - centre[1],
                point[2] - centre[2],
            ];
            (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
        })
        .fold(0.0, f32::max)
}

/// The total upward velocity the emitters inject.
fn upward(document: &Document) -> f32 {
    let compiled = document.compile_with_root(root()).expect("compiles");
    let grid = Grid {
        size: [32; 3],
        cell_size: 2.0 / 32.0,
    };
    let fields = emitter_fields(grid, &compiled.emitters, 0.0);
    fields.velocity.iter().map(|v| v[1].max(0.0)).sum()
}

#[test]
fn a_keyed_scale_grows_a_mesh_shape() {
    let mut small = presets::funnel_flame_document();
    set_shapes(&mut small, |shape| shape.scale = 1.0);
    let mut large = presets::funnel_flame_document();
    set_shapes(&mut large, |shape| shape.scale = 2.0);

    let one = small.compile_with_root(root()).expect("compiles");
    let two = large.compile_with_root(root()).expect("compiles");
    let points = &one.emitters[0].samples;
    assert!(points.len() > 100, "the mesh gives {} points", points.len());
    let before = spread(points);
    let after = spread(&two.emitters[0].samples);
    let ratio = after / before;
    assert!(
        (ratio - 2.0).abs() < 0.05,
        "a scale of 2 must double the mesh spread: {before:.3} -> {after:.3}"
    );
}

#[test]
fn a_keyed_velocity_sets_the_emit_speed() {
    let mut stopped = presets::pulsing_jet_document();
    set_shapes(&mut stopped, |shape| shape.emit_velocity = 0.0);
    let mut normal = presets::pulsing_jet_document();
    set_shapes(&mut normal, |shape| shape.emit_velocity = 1.0);
    let mut fast = presets::pulsing_jet_document();
    set_shapes(&mut fast, |shape| shape.emit_velocity = 6.0);

    let none = upward(&stopped);
    let one = upward(&normal);
    let six = upward(&fast);
    assert!(none.abs() < 1.0e-6, "a speed of 0 stops the jet: {none}");
    assert!(one > 0.0, "the default speed still jets: {one}");
    assert!(
        six > one * 4.0,
        "a speed of 6 must jet much harder than 1: {one:.2} -> {six:.2}"
    );
}
