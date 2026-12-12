//! The Mask node: the cut, its soft edge, the inverted case, keyed motion and
//! the scene round trip.

use openember_core::Grid;
use openember_graph::params::MaskChannel;
use openember_graph::{
    Document, EmitterFields, EmitterParams, Graph, Interpolation, MaskShape, NodeKind, Pin,
    PinKind, PinRef, ShapeParams, Timeline, VolumeMaskParams, apply_masks, mask_factor,
    mask_fields, mask_keys, shape_keys,
};

const SIZE: u32 = 32;
const DOMAIN: f32 = 2.16;

fn grid() -> Grid {
    Grid {
        size: [SIZE; 3],
        cell_size: DOMAIN / SIZE as f32,
    }
}

/// A sphere mask that wipes the density inside it.
fn sphere_mask(size: f32, softness: f32, strength: f32, invert: bool) -> VolumeMaskParams {
    let mut mask = VolumeMaskParams {
        channel: MaskChannel::Density,
        strength,
        invert,
        shape: ShapeParams::sphere(size, [0.0, 0.0, 0.0]),
    };
    mask.set_softness(softness);
    mask
}

/// A document with one emitter and one mask linked to the Simulation.
fn document(mask: VolumeMaskParams) -> Document {
    let mut graph = Graph::default();
    let simulation = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("one simulation");
    let shape = ShapeParams::sphere(0.2, [0.0, -0.6, 0.0]);
    let emitter = graph
        .add_node(NodeKind::Emitter(EmitterParams {
            fuel: 1.0,
            temperature: 1.0,
            shape,
            ..EmitterParams::default()
        }))
        .expect("an emitter fits");
    let mask_node = graph
        .add_node(NodeKind::VolumeMask(mask))
        .expect("a mask fits");
    let render = graph
        .add_node(NodeKind::Render(Default::default()))
        .expect("a render fits");
    let link = |graph: &mut Graph, from, kind, to| {
        graph
            .add_link(
                PinRef::new(from, Pin::output(kind)),
                PinRef::new(to, Pin::input(kind)),
            )
            .expect("the link is allowed");
    };
    link(&mut graph, emitter, PinKind::Emitter, simulation);
    link(&mut graph, mask_node, PinKind::Mask, simulation);
    link(&mut graph, simulation, PinKind::Simulation, render);
    Document::new("mask_test", graph)
}

/// The factor of the only mask at a point in metres from the box centre.
fn factor(document: &Document, point: [f32; 3]) -> f32 {
    let compiled = document.compile().expect("the graph compiles");
    assert_eq!(compiled.masks.len(), 1, "one mask");
    mask_factor(&compiled.masks, 0, point)
}

#[test]
fn a_masked_region_keeps_smoke_out() {
    let document = document(sphere_mask(0.3, 0.0, 0.0, false));
    let inside = factor(&document, [0.0, 0.0, 0.0]);
    let outside = factor(&document, [0.9, 0.0, 0.0]);
    assert!(inside < 1e-6, "inside the cut {inside}");
    assert!((outside - 1.0).abs() < 1e-6, "outside the cut {outside}");

    // Density is scaled and temperature is left alone.
    let compiled = document.compile().expect("compiles");
    let grid = grid();
    let cells = (SIZE * SIZE * SIZE) as usize;
    let mut fields = EmitterFields {
        min: [0, 0, 0],
        size: [SIZE; 3],
        density: vec![1.0; cells],
        temperature: vec![1.0; cells],
        velocity: vec![[0.0; 3]; cells],
        weight: vec![0.0; cells],
    };
    apply_masks(&mut fields, grid, &compiled.masks);
    let middle = (SIZE / 2 + SIZE * (SIZE / 2 + SIZE * (SIZE / 2))) as usize;
    assert!(
        fields.density[middle] < 1e-6,
        "density {}",
        fields.density[middle]
    );
    assert!(
        (fields.temperature[middle] - 1.0).abs() < 1e-6,
        "temperature must not change: {}",
        fields.temperature[middle]
    );
}

#[test]
fn softness_makes_the_edge_gradual() {
    let document = document(sphere_mask(0.3, 0.2, 0.0, false));
    let centre = factor(&document, [0.0, 0.0, 0.0]);
    let edge = factor(&document, [0.28, 0.0, 0.0]);
    let deep = factor(&document, [0.15, 0.0, 0.0]);
    assert!(centre < 1e-6, "centre {centre}");
    assert!(edge > 1e-4, "the edge must keep some smoke: {edge}");
    assert!(edge < 0.999, "the edge must not be fully open: {edge}");
    assert!(
        edge > deep,
        "the edge keeps more than the middle: edge {edge} deep {deep}"
    );
}

#[test]
fn an_inverted_mask_keeps_only_the_outside() {
    let document = document(sphere_mask(0.3, 0.0, 0.0, true));
    let inside = factor(&document, [0.0, 0.0, 0.0]);
    let outside = factor(&document, [0.9, 0.0, 0.0]);
    assert!((inside - 1.0).abs() < 1e-6, "inside kept {inside}");
    assert!(outside < 1e-6, "outside removed {outside}");
}

#[test]
fn a_keyed_mask_moves_over_time() {
    let mut document = document(sphere_mask(0.25, 0.0, 0.0, false));
    document.timeline.set_key("mask.centre.0", 10, -0.5);
    document.timeline.set_key("mask.centre.0", 40, 0.5);
    document
        .timeline
        .set_interpolation("mask.centre.0", 10, Interpolation::Linear);

    let moved = |frame: f32| {
        let mut copy = document.clone();
        assert!(
            shape_keys::apply(&mut copy.graph, &copy.timeline, frame),
            "the key moves the mask at frame {frame}"
        );
        copy
    };

    let early = moved(10.0);
    assert!(factor(&early, [-0.5, 0.0, 0.0]) < 1e-6, "cut at the left");
    assert!(
        (factor(&early, [0.5, 0.0, 0.0]) - 1.0).abs() < 1e-6,
        "open at the right"
    );

    let late = moved(40.0);
    assert!(
        (factor(&late, [-0.5, 0.0, 0.0]) - 1.0).abs() < 1e-6,
        "open at the left"
    );
    assert!(factor(&late, [0.5, 0.0, 0.0]) < 1e-6, "cut at the right");

    // Between two keys the cut sits where the curve says.
    let mask = match document
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::VolumeMask(mask) => Some(mask.clone()),
            _ => None,
        }) {
        Some(mask) => mask,
        None => panic!("the document has a mask"),
    };
    let middle = mask_keys::animated(&mask, &document.timeline, 25.0);
    assert!(
        (middle.centre()[0]).abs() < 1e-5,
        "half way x {}",
        middle.centre()[0]
    );
}

#[test]
fn a_saved_scene_with_a_mask_reloads() {
    let mut mask = VolumeMaskParams {
        channel: MaskChannel::Density,
        strength: 0.25,
        invert: true,
        shape: ShapeParams::boxed([0.4, 0.4, 0.4], [0.1, -0.2, 0.0]),
    };
    mask.set_mask_shape(MaskShape::Box);
    mask.set_softness(0.1);
    let mut document = document(mask);
    document.timeline.set_key("mask.strength", 5, 0.25);
    document.timeline.set_key("mask.strength", 25, 0.75);

    let text = document.to_json().expect("the document writes");
    let back: Document = serde_json::from_str(&text).expect("the document reads");

    let reloaded = back
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::VolumeMask(mask) => Some(mask.clone()),
            _ => None,
        })
        .expect("the mask is still there");
    assert_eq!(reloaded.mask_shape(), MaskShape::Box);
    assert!(
        (reloaded.size() - 0.4).abs() < 1e-6,
        "size {}",
        reloaded.size()
    );
    assert!((reloaded.strength - 0.25).abs() < 1e-6, "strength");
    assert!(reloaded.invert, "inverted");
    assert!((reloaded.softness() - 0.1).abs() < 1e-6, "softness");
    assert!((reloaded.centre()[1] - -0.2).abs() < 1e-6, "centre y");

    let keys: Vec<_> = back
        .timeline
        .keys
        .iter()
        .filter(|key| key.path == "mask.strength")
        .collect();
    assert_eq!(keys.len(), 2, "both mask keys survive");
    assert!((keys[1].value - 0.75).abs() < 1e-6, "the second key value");

    // The reloaded mask still cuts: a box of 0.4 half-size at y −0.2.
    let compiled = back.compile().expect("the reloaded graph compiles");
    let inside = mask_factor(&compiled.masks, 0, [0.1, -0.2, 0.0]);
    assert!(
        (inside - 1.0).abs() < 1e-6,
        "inverted keeps the inside {inside}"
    );
    let outside = mask_factor(&compiled.masks, 0, [0.1, 0.6, 0.0]);
    assert!(outside < 0.3, "inverted cuts the outside {outside}");
}

/// The mask fields are the ones the timeline can drive, and a mask with no
/// keys keeps its own values.
#[test]
fn a_mask_without_keys_keeps_its_own_values() {
    let document = document(sphere_mask(0.3, 0.05, 0.5, false));
    let compiled = document.compile().expect("compiles");
    let fields = mask_fields(grid(), &compiled.masks);
    assert_eq!(fields.len(), 1, "one mask field");
    assert_eq!(fields[0].channels, 1, "density only");
    let mut timeline = Timeline::default();
    timeline.set_key("mask.size", 0, 0.2);
    let mask = match document
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::VolumeMask(mask) => Some(mask.clone()),
            _ => None,
        }) {
        Some(mask) => mask,
        None => panic!("the document has a mask"),
    };
    let animated = mask_keys::animated(&mask, &timeline, 0.0);
    assert!(
        (animated.size() - 0.2).abs() < 1e-6,
        "keyed size {}",
        animated.size()
    );
    assert!((animated.strength - 0.5).abs() < 1e-6, "strength untouched");
}

/// A mask on `heat` drains the temperature inside the shape and leaves the
/// density alone, so a fire can be hollow.
#[test]
fn a_heat_mask_drops_temperature_inside_and_keeps_it_outside() {
    let mut mask = sphere_mask(0.3, 0.0, 0.0, false);
    mask.channel = MaskChannel::Heat;
    let document = document(mask);
    let compiled = document.compile().expect("compiles");
    let grid = grid();
    let cells = (SIZE * SIZE * SIZE) as usize;
    let mut fields = EmitterFields {
        min: [0, 0, 0],
        size: [SIZE; 3],
        density: vec![1.0; cells],
        temperature: vec![1.0; cells],
        velocity: vec![[0.0; 3]; cells],
        weight: vec![0.0; cells],
    };
    apply_masks(&mut fields, grid, &compiled.masks);
    let middle = (SIZE / 2 + SIZE * (SIZE / 2 + SIZE * (SIZE / 2))) as usize;
    let corner = 0usize;
    assert!(
        fields.temperature[middle] < 1e-6,
        "heat inside {}",
        fields.temperature[middle]
    );
    assert!(
        (fields.temperature[corner] - 1.0).abs() < 1e-6,
        "heat outside {}",
        fields.temperature[corner]
    );
    assert!(
        (fields.density[middle] - 1.0).abs() < 1e-6,
        "density must not change: {}",
        fields.density[middle]
    );
    // The solver mask pass carries the heat bit only.
    let fields = mask_fields(grid, &compiled.masks);
    assert_eq!(fields[0].channels, 2, "heat only");
}

/// The `Cuts` choice is saved with the scene, and a keyed cut survives too.
#[test]
fn a_cuts_value_reloads_with_the_scene() {
    let mut mask = sphere_mask(0.3, 0.0, 0.0, false);
    mask.channel = MaskChannel::Both;
    let mut document = document(mask);
    document
        .timeline
        .set_key(mask_keys::CUTS, 10, MaskChannel::Velocity.cuts_code());

    let text = document.to_json().expect("the document writes");
    let back: Document = serde_json::from_str(&text).expect("the document reads");
    let reloaded = back
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::VolumeMask(mask) => Some(mask.clone()),
            _ => None,
        })
        .expect("the mask is still there");
    assert_eq!(reloaded.channel, MaskChannel::Both, "the cut survives");
    let keys: Vec<_> = back
        .timeline
        .keys
        .iter()
        .filter(|key| key.path == mask_keys::CUTS)
        .collect();
    assert_eq!(keys.len(), 1, "the cut key survives");
    assert_eq!(
        MaskChannel::from_cuts_code(keys[0].value),
        MaskChannel::Velocity
    );

    // An old scene that stored `temperature` still loads as heat.
    let old = text.replace("\"channel\": \"both\"", "\"channel\": \"temperature\"");
    assert_ne!(old, text, "the old name was written into the copy");
    let old: Document = serde_json::from_str(&old).expect("the old name reads");
    let old_mask = old
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::VolumeMask(mask) => Some(mask.clone()),
            _ => None,
        })
        .expect("the mask is still there");
    assert_eq!(old_mask.channel, MaskChannel::Heat, "old name maps to heat");
}

/// The `Keep` row is the factor that survives inside: keep 0 removes
/// everything, keep 1 cuts nothing, and the summary uses the same word.
#[test]
fn the_keep_row_matches_the_cut() {
    let removed = document(sphere_mask(0.3, 0.0, 0.0, false));
    assert!(factor(&removed, [0.0, 0.0, 0.0]) < 1e-6, "keep 0 removes");
    let kept = document(sphere_mask(0.3, 0.0, 1.0, false));
    assert!(
        (factor(&kept, [0.0, 0.0, 0.0]) - 1.0).abs() < 1e-6,
        "keep 1 cuts nothing"
    );
    let half = document(sphere_mask(0.3, 0.0, 0.5, false));
    let inside = factor(&half, [0.0, 0.0, 0.0]);
    assert!(
        (inside - 0.5).abs() < 1e-6,
        "keep 0.5 leaves half: {inside}"
    );
    let summary = sphere_mask(0.3, 0.0, 0.25, false).summary();
    assert!(
        summary.contains("keep 0.25"),
        "the summary says keep: {summary}"
    );
    assert!(
        !summary.contains("strength"),
        "the summary does not say strength: {summary}"
    );
}
