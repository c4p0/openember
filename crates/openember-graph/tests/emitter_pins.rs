//! The Emitter's own Force and Mask pins: each acts on that emitter alone, and
//! both survive a saved scene.

use openember_core::Grid;
use openember_graph::params::{
    EmitterParams, ForceKind, ForceParams, MaskChannel, ShapeParams, VolumeMaskParams,
};
use openember_graph::{Document, Graph, NodeKind, Pin, PinKind, PinRef, emitter_fields};

const SIZE: u32 = 32;
const DOMAIN: f32 = 2.16;

fn grid() -> Grid {
    Grid {
        size: [SIZE; 3],
        cell_size: DOMAIN / SIZE as f32,
    }
}

fn link(
    graph: &mut Graph,
    from: openember_graph::NodeId,
    kind: PinKind,
    to: openember_graph::NodeId,
) {
    graph
        .add_link(
            PinRef::new(from, Pin::output(kind)),
            PinRef::new(to, Pin::input(kind)),
        )
        .expect("the link is valid");
}

/// A graph with one emitter at the bottom middle, and a Simulation.
fn scene() -> (Document, openember_graph::NodeId, openember_graph::NodeId) {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("one simulation");
    let emitter = graph
        .add_node(NodeKind::Emitter(EmitterParams {
            fuel: 4.0,
            temperature: 1.0,
            velocity_rate: 0.0,
            shape: ShapeParams::sphere(0.3, [0.0, 0.0, 0.0]),
            ..EmitterParams::default()
        }))
        .expect("an emitter");
    link(&mut graph, emitter, PinKind::Emitter, sim);
    (Document::new("emitter pins", graph), sim, emitter)
}

/// Density at a point in metres, from the emitter block.
fn density_at(fields: &openember_graph::EmitterFields, grid: Grid, point: [f32; 3]) -> f32 {
    let half = [
        grid.size[0] as f32 * 0.5,
        grid.size[1] as f32 * 0.5,
        grid.size[2] as f32 * 0.5,
    ];
    let cell = [
        (point[0] / grid.cell_size + half[0]).floor().max(0.0) as u32,
        (point[1] / grid.cell_size + half[1]).floor().max(0.0) as u32,
        (point[2] / grid.cell_size + half[2]).floor().max(0.0) as u32,
    ];
    if cell[0] < fields.min[0]
        || cell[1] < fields.min[1]
        || cell[2] < fields.min[2]
        || cell[0] >= fields.min[0] + fields.size[0]
        || cell[1] >= fields.min[1] + fields.size[1]
        || cell[2] >= fields.min[2] + fields.size[2]
    {
        return 0.0;
    }
    let x = cell[0] - fields.min[0];
    let y = cell[1] - fields.min[1];
    let z = cell[2] - fields.min[2];
    let index =
        x as usize + fields.size[0] as usize * (y as usize + fields.size[1] as usize * z as usize);
    fields.density[index]
}

#[test]
fn an_emitter_mask_cuts_only_its_own_source() {
    let grid = grid();
    let (mut document, _, emitter) = scene();
    // A mask that keeps nothing inside a box covering the upper half.
    let mut mask = VolumeMaskParams {
        channel: MaskChannel::Density,
        strength: 0.0,
        invert: false,
        shape: ShapeParams::boxed([1.2, 0.6, 1.2], [0.0, 0.9, 0.0]),
    };
    mask.set_softness(0.0);
    let mask_node = document
        .graph
        .add_node(NodeKind::VolumeMask(mask))
        .expect("a mask");
    link(&mut document.graph, mask_node, PinKind::Mask, emitter);
    let compiled = document.compile().expect("the document compiles");
    assert_eq!(
        compiled.emitters[0].masks.len(),
        1,
        "the mask is on the emitter"
    );
    let fields = emitter_fields(grid, &compiled.emitters, 0.0);
    // The emitter shape is a 0.3 m ball at the middle, so the mask does not
    // reach it: the source still injects.
    let middle = density_at(&fields, grid, [0.0, 0.0, 0.0]);
    assert!(middle > 0.0, "the source still injects, got {middle}");
    // Move the box down over the source and the same emitter stops injecting.
    if let Some(node) = document.graph.node_mut(mask_node)
        && let NodeKind::VolumeMask(params) = &mut node.kind
    {
        params.shape.position = [0.0, 0.0, 0.0];
    }
    let compiled = document.compile().expect("the document compiles");
    let fields = emitter_fields(grid, &compiled.emitters, 0.0);
    let after = density_at(&fields, grid, [0.0, 0.0, 0.0]);
    assert_eq!(after, 0.0, "mask at the source still injects {after}");
}

#[test]
fn an_emitter_force_is_compiled_onto_its_own_source() {
    let grid = grid();
    let (mut document, _, emitter) = scene();
    let force = document
        .graph
        .add_node(NodeKind::Force(ForceParams {
            kind: ForceKind::Wind,
            strength: 4.0,
            direction: [1.0, 0.0, 0.0],
            ..ForceParams::default()
        }))
        .expect("a force");
    link(&mut document.graph, force, PinKind::Force, emitter);
    let compiled = document.compile().expect("the document compiles");
    assert_eq!(compiled.emitters[0].forces.len(), 1);
    assert!(
        document.compile().expect("compiles").forces.is_empty(),
        "the force is not on the Simulation"
    );
    let fields = emitter_fields(grid, &compiled.emitters, 0.0);
    let half = [SIZE as f32 * 0.5; 3];
    let cell = [
        (0.0 / grid.cell_size + half[0]) as u32,
        (0.0 / grid.cell_size + half[1]) as u32,
        (0.0 / grid.cell_size + half[2]) as u32,
    ];
    let x = cell[0] - fields.min[0];
    let y = cell[1] - fields.min[1];
    let z = cell[2] - fields.min[2];
    let index =
        x as usize + fields.size[0] as usize * (y as usize + fields.size[1] as usize * z as usize);
    // The force is not baked into the injected speed: it runs in the solver
    // over this emitter's region, so it reads the same as on the Simulation.
    assert!(
        fields.velocity[index][0].abs() < 1.0e-4,
        "the injected gas starts unpushed, got {:?}",
        fields.velocity[index]
    );
}

#[test]
fn the_two_pins_survive_a_saved_scene() {
    let (mut document, _, emitter) = scene();
    let mask_node = document
        .graph
        .add_node(NodeKind::VolumeMask(VolumeMaskParams::default()))
        .expect("a mask");
    let force = document
        .graph
        .add_node(NodeKind::Force(ForceParams::default()))
        .expect("a force");
    link(&mut document.graph, mask_node, PinKind::Mask, emitter);
    link(&mut document.graph, force, PinKind::Force, emitter);
    let json = document.to_json().expect("the scene writes");
    let back = Document::parse_json(&json).expect("the scene reads");
    let compiled = back.compile().expect("it compiles");
    assert_eq!(compiled.emitters[0].masks.len(), 1);
    assert_eq!(compiled.emitters[0].forces.len(), 1);
}
