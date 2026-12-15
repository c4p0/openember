//! The 0.15.0 node set: round trip, old files and the four modulator kinds.

use openember_graph::params::ModulatorKind;
use openember_graph::{
    CameraLookAtParams, ColourParams, ColourSelectorParams, Direction, Document, Graph, NodeId,
    NodeKind, Pin, PinKind, PinRef, SpotLightParams, modulator_value,
};

fn graph() -> (Graph, NodeId) {
    let mut graph = Graph::default();
    graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("a simulation");
    let render = graph
        .add_node(NodeKind::Render(Default::default()))
        .expect("a render");
    (graph, render)
}

fn spot() -> SpotLightParams {
    SpotLightParams {
        active: true,
        color: [0.15, 0.35, 0.95],
        intensity: 3.25,
        position: [0.7, 0.5, -0.2],
        direction_mode: 1,
        azimuth: -118.0,
        elevation: 22.0,
        target: [0.1, -0.3, 0.4],
        cone_angle: 37.5,
        ..SpotLightParams::default()
    }
}

#[test]
fn every_new_node_and_row_round_trips_through_an_ember_document() {
    let (mut graph, render) = graph();
    let new_nodes = vec![
        NodeKind::SpotLight(spot()),
        NodeKind::CameraLookAt(CameraLookAtParams {
            active: true,
            position: [0.4, -0.2, 0.3],
            ..CameraLookAtParams::default()
        }),
    ];
    let mut ids = Vec::new();
    for kind in new_nodes {
        ids.push(graph.add_node(kind).expect("a new node"));
    }
    for id in ids {
        graph
            .add_link(
                PinRef::new(id, Pin::output(PinKind::Scene)),
                PinRef::new(render, Pin::input(PinKind::Scene)),
            )
            .expect("a scene link");
    }
    graph
        .add_node(NodeKind::Colour(ColourParams {
            color: [0.22, 0.66, 0.91],
            ..Default::default()
        }))
        .expect("a color node");
    let selector = graph
        .add_node(NodeKind::ColourSelector(ColourSelectorParams {
            position: 0.21,
            enabled: true,
        }))
        .expect("a selector");
    graph
        .add_link(
            PinRef::new(selector, Pin::output(PinKind::Colour)),
            PinRef::new(render, Pin::input(PinKind::Colour)),
        )
        .expect("a colour link");

    let document = Document::new("node_set_15", graph);
    let json = document.to_json().expect("saves");
    // The file extension the app uses is .ember, and the text is plain JSON.
    assert!(json.trim_start().starts_with('{'));
    let loaded = Document::parse_json(&json).expect("loads");
    assert_eq!(loaded, document);

    let spot_node = loaded
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::SpotLight(params) => Some(params.clone()),
            _ => None,
        })
        .expect("the spot light");
    assert_eq!(spot_node, spot());
    let selector_node = loaded
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::ColourSelector(params) if (params.position - 0.21).abs() < 1.0e-6 => {
                Some(params.clone())
            }
            _ => None,
        })
        .expect("the colour selector");
    assert!((selector_node.position - 0.21).abs() < 1.0e-6);
}

#[test]
fn an_old_file_without_the_new_rows_loads_at_the_0_14_0_values() {
    // A 0.14.0 file has no for these keys: an empty object is what a node of
    // 0.14.0 looks like once its new rows are missing.
    let spot: NodeKind = serde_json::from_str(r#"{"type":"spot_light"}"#).expect("old spot");
    let NodeKind::SpotLight(params) = spot else {
        panic!("wrong kind");
    };
    assert_eq!(params, SpotLightParams::default());
    assert!(params.active);
    assert_eq!(params.direction_mode, 0, "0.14.0 has no angle mode");
    assert_eq!(params.cone_angle, SpotLightParams::default().cone_angle);

    let colour: NodeKind = serde_json::from_str(r#"{"type":"colour"}"#).expect("old colour node");
    let NodeKind::Colour(colour) = colour else {
        panic!("wrong kind");
    };
    assert_eq!(colour, ColourParams::default());

    let selector: NodeKind =
        serde_json::from_str(r#"{"type":"colour_selector"}"#).expect("old selector");
    let NodeKind::ColourSelector(selector) = selector else {
        panic!("wrong kind");
    };
    assert!((selector.position - 0.5).abs() < 1.0e-6);

    let look_at: NodeKind =
        serde_json::from_str(r#"{"type":"camera_look_at"}"#).expect("old look at");
    let NodeKind::CameraLookAt(look_at) = look_at else {
        panic!("wrong kind");
    };
    assert_eq!(look_at, CameraLookAtParams::default());

    for tag in ["mod_constant", "mod_cycle", "mod_combine", "mod_adsr"] {
        let kind: NodeKind =
            serde_json::from_str(&format!(r#"{{"type":"{tag}"}}"#)).expect("old modulator");
        let params = kind.modulator_params().expect("modulator params");
        let defaults = openember_graph::params::ModulatorParams::default();
        assert_eq!(params.value, defaults.value, "{tag} keeps the 0.14.0 value");
        assert_eq!(
            params.attack, defaults.attack,
            "{tag} keeps the 0.14.0 attack"
        );
        assert_eq!(
            params.period, defaults.period,
            "{tag} keeps the 0.14.0 period"
        );
    }
}

#[test]
fn the_catalogue_has_the_new_nodes_with_embergen_names() {
    let catalogue = NodeKind::catalogue();
    for (label, matches) in [
        (
            "Spot Light",
            catalogue
                .iter()
                .any(|k| matches!(k, NodeKind::SpotLight(_))),
        ),
        (
            "Color",
            catalogue.iter().any(|k| matches!(k, NodeKind::Colour(_))),
        ),
        (
            "Color: Selector",
            catalogue
                .iter()
                .any(|k| matches!(k, NodeKind::ColourSelector(_))),
        ),
        (
            "Camera: Look At",
            catalogue
                .iter()
                .any(|k| matches!(k, NodeKind::CameraLookAt(_))),
        ),
        (
            "Modulator: Constant",
            catalogue
                .iter()
                .any(|k| matches!(k, NodeKind::ModConstant(_))),
        ),
        (
            "Modulator: Cycle",
            catalogue.iter().any(|k| matches!(k, NodeKind::ModCycle(_))),
        ),
        (
            "Modulator: Combine",
            catalogue
                .iter()
                .any(|k| matches!(k, NodeKind::ModCombine(_))),
        ),
        (
            "Modulator: ADSR",
            catalogue.iter().any(|k| matches!(k, NodeKind::ModAdsr(_))),
        ),
    ] {
        assert!(matches, "{label} is in the add menu");
        assert!(
            catalogue.iter().any(|kind| kind.label() == label),
            "{label} keeps its EmberGen name"
        );
    }
}

#[test]
fn the_four_modulator_nodes_hold_their_kind_and_value() {
    let mut graph = Graph::default();
    let constant = graph
        .add_node(NodeKind::ModConstant(
            openember_graph::params::ModulatorParams::constant(3.0),
        ))
        .expect("constant");
    assert!((modulator_value(&graph, constant, 10.0, 60.0) - 3.0).abs() < 1.0e-6);

    let cycle = graph
        .add_node(NodeKind::ModCycle(
            openember_graph::params::ModulatorParams {
                kind: ModulatorKind::Oscillator,
                period: 20.0,
                value: 1.0,
                ..Default::default()
            },
        ))
        .expect("cycle");
    let quarter = modulator_value(&graph, cycle, 5.0, 60.0);
    assert!(
        (quarter + 0.5).abs() < 1.0e-5,
        "quarter of a cycle: {quarter}"
    );

    let combine = graph
        .add_node(NodeKind::ModCombine(
            openember_graph::params::ModulatorParams {
                kind: ModulatorKind::Constant,
                blend: openember_graph::params::BlendKind::Add,
                weight: 2.0,
                value: 1.0,
                ..Default::default()
            },
        ))
        .expect("combine");
    assert!((modulator_value(&graph, combine, 0.0, 60.0) - 3.0).abs() < 1.0e-6);

    let adsr = graph
        .add_node(NodeKind::ModAdsr(
            openember_graph::params::ModulatorParams {
                kind: ModulatorKind::Constant,
                attack: 10.0,
                decay: 10.0,
                sustain: 0.5,
                release: 10.0,
                ..Default::default()
            },
        ))
        .expect("adsr");
    assert!((modulator_value(&graph, adsr, 5.0, 60.0) - 0.5).abs() < 1.0e-5);
}

#[test]
fn the_dedicated_modulator_kinds_expose_the_pins_they_use() {
    let mut graph = Graph::default();
    let a = graph
        .add_node(NodeKind::ModConstant(Default::default()))
        .expect("a constant");
    let b = graph
        .add_node(NodeKind::ModCycle(Default::default()))
        .expect("a cycle");
    let combine = graph
        .add_node(NodeKind::ModCombine(Default::default()))
        .expect("a combine");
    assert!(
        graph
            .add_link(
                PinRef::new(a, Pin::output(PinKind::Modulator)),
                PinRef::new(combine, Pin::input(PinKind::Modulator)),
            )
            .is_ok()
    );
    assert!(
        graph
            .add_link(
                PinRef::new(b, Pin::output(PinKind::Modulator)),
                PinRef::new(combine, Pin::input(PinKind::Modulator)),
            )
            .is_ok()
    );
    assert!(
        NodeKind::ModConstant(Default::default())
            .inputs()
            .is_empty()
    );
    assert_eq!(
        NodeKind::ModCombine(Default::default()).inputs(),
        &[PinKind::Modulator]
    );
    assert_eq!(
        NodeKind::ModAdsr(Default::default()).outputs(),
        &[PinKind::Modulator]
    );
    let _ = Direction::Input;
}
