//! The `emitters` command: list blend weights, edit them, save, reload, and
//! reject bad names and weights. No simulation runs, so it is fast everywhere.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use openember_graph::params::ParticleParams;
use openember_graph::{
    Document, EmitterParams, Graph, NodeKind, Pin, PinKind, PinRef, Project, SimulationParams,
};
use serde_json::Value;

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_openember-cli")
}

fn run(cwd: &Path, args: &[&str]) -> Output {
    Command::new(binary())
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("spawn openember-cli")
}

fn temp_root(label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "openember-emitters-cli-{label}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp dir");
    root
}

/// A project with a Flame emitter, an Embers particle emitter and a Simulation.
fn write_project(root: &Path) -> PathBuf {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(SimulationParams::default()))
        .expect("sim");
    let flame = graph
        .add_node(NodeKind::Emitter(EmitterParams {
            fuel: 4.0,
            temperature: 2.0,
            weight: 1.0,
            ..EmitterParams::default()
        }))
        .expect("emitter");
    graph.set_name(flame, "Flame");
    let embers = graph
        .add_node(NodeKind::ParticleEmitter(ParticleParams {
            fuel: 0.5,
            heat: 1.5,
            weight: 1.0,
            ..ParticleParams::default()
        }))
        .expect("particles");
    graph.set_name(embers, "Embers");
    for node in [flame, embers] {
        graph
            .add_link(
                PinRef::new(node, Pin::output(PinKind::Emitter)),
                PinRef::new(sim, Pin::input(PinKind::Emitter)),
            )
            .expect("link");
    }
    let project = Project::new(Document::new("blend", graph));
    let path = root.join("blend.ember");
    project.save(&path).expect("save");
    path
}

fn json(output: &Output) -> Value {
    let text = String::from_utf8_lossy(&output.stdout);
    serde_json::from_str(&text).unwrap_or_else(|error| {
        panic!(
            "stdout is not JSON ({error}): {text}\nstderr: {}",
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

#[test]
fn emitters_lists_each_weight_as_json_and_text() {
    let root = temp_root("list");
    let path = write_project(&root);
    let text = run(&root, &["emitters", path.to_str().unwrap()]);
    assert!(text.status.success(), "exit {:?}", text.status.code());
    let body = String::from_utf8_lossy(&text.stdout);
    assert!(body.contains("Flame"), "{body}");
    assert!(body.contains("Embers"), "{body}");
    assert!(body.contains("weight 1.00"), "{body}");

    let output = run(&root, &["emitters", path.to_str().unwrap(), "--json"]);
    assert!(output.status.success(), "exit {:?}", output.status.code());
    let value = json(&output);
    assert_eq!(value["ok"], true);
    assert_eq!(value["command"], "emitters");
    assert_eq!(value["changed"], false);
    let rows = value["emitters"].as_array().expect("emitters array");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["name"], "Flame");
    assert_eq!(rows[0]["type"], "emitter");
    assert_eq!(rows[0]["weight"], 1.0);
    assert_eq!(rows[0]["fuel"], 4.0);
    assert_eq!(rows[0]["temperature"], 2.0);
    assert_eq!(rows[1]["name"], "Embers");
    assert_eq!(rows[1]["type"], "particle_emitter");
    assert_eq!(rows[1]["weight"], 1.0);
    assert_eq!(rows[1]["fuel"], 0.5);
    assert_eq!(rows[1]["temperature"], 1.5);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn setting_a_weight_updates_the_project_in_place() {
    let root = temp_root("set");
    let path = write_project(&root);
    let output = run(
        &root,
        &[
            "emitters",
            path.to_str().unwrap(),
            "Flame=0.25",
            "Embers=0.75",
            "--json",
        ],
    );
    assert!(output.status.success(), "exit {:?}", output.status.code());
    let value = json(&output);
    assert_eq!(value["changed"], true);
    assert_eq!(value["saved"], path.to_str().unwrap());
    let rows = value["emitters"].as_array().expect("emitters array");
    assert_eq!(rows[0]["weight"], 0.25);
    assert_eq!(rows[1]["weight"], 0.75);

    // The saved .ember file carries the new weights through load and compile.
    let project = Project::load(&path).expect("load");
    let weights: Vec<(&str, f32)> = project
        .document
        .graph
        .nodes()
        .iter()
        .filter_map(|node| match &node.kind {
            NodeKind::Emitter(params) => Some((node.name.as_str(), params.weight)),
            NodeKind::ParticleEmitter(params) => Some((node.name.as_str(), params.weight)),
            _ => None,
        })
        .collect();
    assert_eq!(weights, vec![("Flame", 0.25), ("Embers", 0.75)]);
    let compiled = project.document.compile().expect("compile");
    let compiled_weights: Vec<f32> = compiled.emitters.iter().map(|e| e.weight).collect();
    assert_eq!(compiled_weights, vec![0.25, 0.75]);

    // A node id works too, and a second run lists the saved weights.
    let flame_id = project
        .document
        .graph
        .nodes()
        .iter()
        .find(|node| node.name == "Flame")
        .expect("flame")
        .id
        .0
        .to_string();
    let by_id = format!("{flame_id}=0.5");
    let output = run(
        &root,
        &["emitters", path.to_str().unwrap(), &by_id, "--json"],
    );
    assert!(output.status.success(), "exit {:?}", output.status.code());
    let value = json(&output);
    assert_eq!(value["emitters"][0]["weight"], 0.5);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn out_writes_a_copy_and_leaves_the_original() {
    let root = temp_root("out");
    let path = write_project(&root);
    let out = root.join("copy.ember");
    let output = run(
        &root,
        &[
            "emitters",
            path.to_str().unwrap(),
            "Flame=0.4",
            "--out",
            out.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(output.status.success(), "exit {:?}", output.status.code());
    let value = json(&output);
    assert_eq!(value["saved"], out.to_str().unwrap());
    let original = Project::load(&path).expect("original");
    let weight = |project: &Project| {
        project
            .document
            .graph
            .nodes()
            .iter()
            .find_map(|node| match &node.kind {
                NodeKind::Emitter(params) if node.name == "Flame" => Some(params.weight),
                _ => None,
            })
            .expect("flame")
    };
    assert_eq!(weight(&original), 1.0, "the original is unchanged");
    let copy = Project::load(&out).expect("copy");
    assert_eq!(weight(&copy), 0.4, "the copy carries the edit");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn unknown_names_and_bad_weights_are_rejected() {
    let root = temp_root("errors");
    let path = write_project(&root);
    let unknown = run(
        &root,
        &["emitters", path.to_str().unwrap(), "Nope=0.5", "--json"],
    );
    assert!(!unknown.status.success(), "unknown name must fail");
    let value = json(&unknown);
    assert_eq!(value["ok"], false);
    assert_eq!(value["error"]["code"], "emitter");
    assert!(
        value["error"]["message"].as_str().unwrap().contains("Nope"),
        "{value}"
    );

    for bad in ["Flame=1.5", "Flame=-0.1", "Flame=abc", "Flame"] {
        let output = run(&root, &["emitters", path.to_str().unwrap(), bad, "--json"]);
        assert!(!output.status.success(), "{bad} must fail");
        let value = json(&output);
        assert_eq!(value["ok"], false, "{bad}: {value}");
        assert_eq!(value["error"]["code"], "usage", "{bad}: {value}");
    }
    // Nothing was saved by the failed runs.
    let project = Project::load(&path).expect("load");
    let flame = project
        .document
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::Emitter(params) if node.name == "Flame" => Some(params.weight),
            _ => None,
        })
        .expect("flame");
    assert_eq!(flame, 1.0);
    let _ = std::fs::remove_dir_all(&root);
}
