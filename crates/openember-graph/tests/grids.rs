//! The grids of the Simulation node: a file written before 0.7.0 gets one grid,
//! and a saved file keeps the grids it was given.

use openember_core::GridRole;
use openember_graph::{Document, GridSettings, NodeKind, Project, SimulationParams};

/// A document written before the grid list existed: one node, no `grids`.
const OLD: &str = r#"{
  "version": 3,
  "name": "old sim",
  "graph": {
    "nodes": [
      {"id": 1, "name": "Simulation", "type": "simulation", "grid_resolution": 64}
    ],
    "links": []
  }
}"#;

fn sim(document: &Document) -> &SimulationParams {
    document
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::Simulation(params) => Some(params),
            _ => None,
        })
        .expect("a Simulation node")
}

#[test]
fn an_old_document_gets_one_grid_on_its_simulation() {
    let document = Document::parse_json(OLD).expect("an old document loads");
    let params = sim(&document);
    assert_eq!(params.grid_resolution, 64, "the rest of the node is read");
    assert_eq!(params.grids, GridSettings::default());
    assert!(
        params.grids.specs().is_empty(),
        "an old file runs the main grid alone"
    );
    assert!(
        params
            .grid_plan(openember_core::Grid {
                size: [64, 64, 64],
                cell_size: 0.02
            })
            .extra
            .is_empty()
    );
}

#[test]
fn an_old_project_file_opens_with_one_grid() {
    // A project file names the format; the document inside is the old one.
    let text = format!(
        "{{\"format\":\"{}\",\"version\":3,\"document\":{OLD}}}",
        openember_graph::PROJECT_FORMAT
    );
    let project = Project::parse_json(&text).expect("an old project loads");
    assert_eq!(project.version, openember_graph::PROJECT_VERSION);
    assert!(sim(&project.document).grids.specs().is_empty());
}

#[test]
fn the_grids_of_the_simulation_survive_a_save() {
    let mut document = Document::parse_json(OLD).expect("an old document loads");
    let id = document.graph.nodes()[0].id;
    let node = document.graph.node_mut(id).expect("the node");
    let NodeKind::Simulation(params) = &mut node.kind else {
        panic!("the node is a Simulation");
    };
    params.grids.set_divisor(GridRole::Density, 2);
    params.grids.set_divisor(GridRole::Fuel, 4);
    params.grids.set_shown(GridRole::Fuel, false);
    let saved = document.to_json().expect("json");
    let back = Document::parse_json(&saved).expect("read back");
    let grids = sim(&back).grids;
    assert_eq!(grids.divisor(GridRole::Density), 2);
    assert_eq!(grids.divisor(GridRole::Fuel), 4);
    assert!(!grids.shown(GridRole::Fuel));
    assert!(grids.shown(GridRole::Density));
    // The plan of the saved file builds the two grids it asked for.
    let plan = sim(&back).grid_plan(openember_core::Grid {
        size: [64, 64, 64],
        cell_size: 0.02,
    });
    assert_eq!(plan.extra.len(), 2);
    assert_eq!(plan.all()[1].size, [32, 32, 32]);
    assert_eq!(plan.all()[2].size, [16, 16, 16]);
    assert!((plan.all()[1].cell_size - 0.04).abs() < 1.0e-6);
}

#[test]
fn a_fresh_document_starts_on_the_main_grid() {
    let document = Document::parse_json(OLD).expect("an old document loads");
    let text = document.to_json().expect("json");
    let back = Document::parse_json(&text).expect("read back");
    assert_eq!(sim(&back).grids.extra_count(), 0);
    assert_eq!(sim(&back).grid_summary(), "one grid");
}
