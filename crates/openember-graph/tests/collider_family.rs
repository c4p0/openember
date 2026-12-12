//! The Colliders family: a primitive mesh collider, the cylinder collider, the
//! Shape input, the preview rows, and the regions a force is cut to.

use openember_core::Grid;
use openember_graph::params::{ColliderKind, ColliderParams, ShapeKind, ShapeParams};
use openember_graph::{Document, Graph, NodeKind, Pin, PinKind, PinRef};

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

/// A graph with one Simulation and one collider node made from `params`.
fn scene(kind: NodeKind) -> (Document, openember_graph::NodeId) {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("one simulation");
    let collider = graph.add_node(kind).expect("a collider");
    link(&mut graph, collider, PinKind::Collider, sim);
    (Document::new("colliders", graph), collider)
}

/// True when the cell at a point in metres is solid.
fn solid_at(solid: &[f32], point: [f32; 3]) -> bool {
    let cell = DOMAIN / SIZE as f32;
    let half = SIZE as f32 * 0.5;
    let index = |value: f32| (value / cell + half).floor().clamp(0.0, SIZE as f32 - 1.0) as usize;
    let (x, y, z) = (index(point[0]), index(point[1]), index(point[2]));
    solid[x + SIZE as usize * (y + SIZE as usize * z)] > 0.5
}

#[test]
fn a_mesh_collider_can_take_a_primitive_shape() {
    let params =
        ColliderParams::primitive(ShapeParams::sphere(0.4, [0.0, 0.0, 0.0]), [0.0, 0.0, 0.0]);
    let (document, _) = scene(NodeKind::Collider(params));
    let compiled = document.compile().expect("the document compiles");
    let solid = &openember_graph::colliders::voxelise(grid(), &compiled.colliders, None)
        .expect("the collider voxelises")[0];
    assert!(solid_at(solid, [0.0, 0.0, 0.0]), "the middle is solid");
    assert!(
        !solid_at(solid, [0.8, 0.0, 0.0]),
        "outside the sphere is free"
    );
}

#[test]
fn the_cylinder_collider_is_its_own_node_and_follows_its_axis() {
    let params = ColliderParams::cylinder_along(0.3, 0.9, [1.0, 0.0, 0.0], [0.0, 0.0, 0.0]);
    let (document, node) = scene(NodeKind::CylinderCollider(params));
    assert!(
        document
            .graph
            .node(node)
            .is_some_and(|node| matches!(node.kind, NodeKind::CylinderCollider(_))),
        "the node keeps its own kind"
    );
    let compiled = document.compile().expect("the document compiles");
    let solid = &openember_graph::colliders::voxelise(grid(), &compiled.colliders, None)
        .expect("the collider voxelises")[0];
    // Along x it is long, across it is thin.
    assert!(solid_at(solid, [0.35, 0.0, 0.0]), "the axis is solid");
    assert!(
        !solid_at(solid, [0.0, 0.35, 0.0]),
        "across the axis is free"
    );
}

#[test]
fn a_shape_link_drives_the_collider() {
    let (mut document, collider) = scene(NodeKind::Collider(ColliderParams::default()));
    let shape = document
        .graph
        .add_node(NodeKind::Shape(ShapeParams::sphere(0.25, [0.0, 0.3, 0.0])))
        .expect("a shape");
    link(&mut document.graph, shape, PinKind::Shape, collider);
    let compiled = document.compile().expect("the document compiles");
    let params = &compiled.colliders[0];
    assert_eq!(params.kind, ColliderKind::Mesh, "the shape drives it");
    assert_eq!(params.shape.kind, ShapeKind::Sphere);
    assert!((params.shape.position[1] - 0.3).abs() < 1.0e-5);
}

#[test]
fn the_preview_rows_survive_a_saved_scene() {
    let mut params = ColliderParams::cylinder_along(0.2, 0.6, [0.0, 0.0, 1.0], [0.0, 0.0, 0.0]);
    params.thickness = 0.05;
    params.gravity = 1.4;
    params.bounce = 0.6;
    params.friction = 0.3;
    params.preview = false;
    params.colour = [0.1, 0.8, 0.4];
    let (document, node) = scene(NodeKind::CylinderCollider(params.clone()));
    let json = document.to_json().expect("the scene writes");
    let back = Document::parse_json(&json).expect("the scene reads");
    let node = back.graph.node(node).expect("the node is back");
    let NodeKind::CylinderCollider(read) = &node.kind else {
        panic!("the node came back as another kind");
    };
    assert_eq!(read, &params);
}

#[test]
fn an_old_collider_keeps_its_numbers_and_gets_the_new_defaults() {
    let old = r#"{
        "kind": "sphere",
        "size": [0.4, 0.4, 0.4],
        "radius": 0.3,
        "position": [0.0, 0.1, 0.0],
        "rotation": [0.0, 0.0, 0.0],
        "bounce": 0.2,
        "friction": 0.4,
        "kill_on_contact": false,
        "normal": [0.0, 1.0, 0.0],
        "one_way": false,
        "open": false,
        "side": 0,
        "mesh": null,
        "inside": false,
        "mesh_scale": 1.0
    }"#;
    let read: ColliderParams = serde_json::from_str(old).expect("the old collider reads");
    assert_eq!(read.kind, ColliderKind::Sphere);
    assert!((read.radius - 0.3).abs() < 1.0e-6);
    assert!((read.bounce - 0.2).abs() < 1.0e-6);
    assert!(read.preview, "the preview is on by default");
    assert_eq!(read.thickness, 0.0, "no wall unless it is asked for");
    assert_eq!(read.gravity, 0.0);
}

#[test]
fn a_force_cut_by_a_cylinder_shape_is_a_cylinder_region() {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("one simulation");
    let force = graph
        .add_node(NodeKind::Force(Default::default()))
        .expect("a force");
    link(&mut graph, force, PinKind::Force, sim);
    let shape = graph
        .add_node(NodeKind::Shape(ShapeParams::cylinder(
            0.3,
            0.9,
            true,
            [0.0, 0.0, 0.0],
        )))
        .expect("a cylinder shape");
    link(&mut graph, shape, PinKind::Shape, force);
    let compiled = Document::new("force", graph)
        .compile()
        .expect("the document compiles");
    let region = compiled.forces[0].region;
    assert_eq!(region.kind, 3, "a cylinder shape gives a cylinder region");
    assert!((region.size[0] - 0.6).abs() < 1.0e-4, "radius is the width");
    assert!(
        (region.size[1] - 0.9).abs() < 1.0e-4,
        "height is the height"
    );
}

#[test]
fn a_force_cut_by_a_sphere_shape_is_a_sphere_region() {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("one simulation");
    let force = graph
        .add_node(NodeKind::Force(Default::default()))
        .expect("a force");
    link(&mut graph, force, PinKind::Force, sim);
    let shape = graph
        .add_node(NodeKind::Shape(ShapeParams::sphere(0.3, [0.0, 0.0, 0.0])))
        .expect("a sphere shape");
    link(&mut graph, shape, PinKind::Shape, force);
    let compiled = Document::new("force", graph)
        .compile()
        .expect("the document compiles");
    assert_eq!(compiled.forces[0].region.kind, 2);
}

#[test]
fn the_cylinder_collider_is_in_the_add_node_list() {
    assert!(
        NodeKind::catalogue()
            .iter()
            .any(|kind| matches!(kind, NodeKind::CylinderCollider(_))),
        "the add-node list offers the cylinder collider"
    );
}
