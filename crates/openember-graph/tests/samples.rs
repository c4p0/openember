//! The shipped sample scenes in `assets/samples/`: every file is a complete
//! `.ember` project with a graph, a camera, a frame range and, where it suits
//! the scene, real timeline keys.
//!
//! Run `cargo test -p openember-graph --test samples -- --ignored` after
//! changing a preset to regenerate the files. The other tests here check the
//! files that are committed.

use std::path::PathBuf;

use openember_graph::presets::{SAMPLE_SCENES, sample_document};
use openember_graph::{NodeKind, Project};

fn samples_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/samples")
}

/// Builds the project file for one sample: the document plus the project
/// envelope, with the orbit camera copied from the document camera.
fn sample_project(file: &str) -> Project {
    let meta = openember_graph::presets::sample(file).expect("the sample is in the list");
    let document = sample_document(meta).expect("the sample preset exists");
    let mut project = Project::new(document);
    project.render.yaw = project.document.camera.yaw;
    project.render.pitch = project.document.camera.pitch;
    project.render.zoom = project.document.camera.zoom;
    project.export.name = project.document.name.clone();
    project.export.start = project.document.timeline.start;
    project.export.end = project.document.timeline.end;
    project.export.fps = project.document.timeline.fps;
    project
}

#[test]
#[ignore]
fn regenerate_sample_projects() {
    let folder = samples_dir();
    std::fs::create_dir_all(&folder).expect("create assets/samples");
    for sample in &SAMPLE_SCENES {
        let project = sample_project(sample.file);
        let path = folder.join(sample.file);
        project.save(&path).expect("write the sample project");
        println!(
            "wrote {} ({} bytes)",
            path.display(),
            project.to_json().unwrap().len()
        );
    }
}

#[test]
fn every_sample_file_is_present_and_loads_as_a_project() {
    let folder = samples_dir();
    for sample in &SAMPLE_SCENES {
        let path = folder.join(sample.file);
        let project = Project::load(&path)
            .unwrap_or_else(|error| panic!("{} does not load: {error}", sample.file));
        assert_eq!(project.format, openember_graph::PROJECT_FORMAT);
        assert!(!project.document.name.is_empty());
        assert!(
            project.document.timeline.end > project.document.timeline.start,
            "{} needs a real frame range",
            sample.file
        );
        assert!(
            project.document.timeline.frame_count() >= 30,
            "{} is too short to judge",
            sample.file
        );
        // Every sample has a Simulation, a Render node and a camera aim that is
        // not the flat default.
        let has_sim = project
            .document
            .graph
            .nodes()
            .iter()
            .any(|node| matches!(node.kind, NodeKind::Simulation(_)));
        let has_render = project
            .document
            .graph
            .nodes()
            .iter()
            .any(|node| matches!(node.kind, NodeKind::Render(_)));
        assert!(has_sim, "{} has no Simulation node", sample.file);
        assert!(has_render, "{} has no Render node", sample.file);
        assert!(
            project.document.camera.yaw != 0.0 || project.document.camera.pitch != 0.0,
            "{} keeps the default flat camera",
            sample.file
        );
        // The graph compiles through the same path the app and CLI use.
        let compiled = project
            .document
            .compile()
            .unwrap_or_else(|error| panic!("{} does not compile: {error}", sample.file));
        assert!(compiled.params.turbulence >= 0.0);
        assert!(sample.frame >= project.document.timeline.start);
        assert!(sample.frame <= project.document.timeline.end);
    }
}

#[test]
fn the_breakdown_samples_really_carry_keys() {
    for (file, path) in [
        ("explosion-breakdown.ember", "sim.buoyancy"),
        ("explosion-breakdown.ember", "sim.turbulence"),
        ("explosion-breakdown.ember", "render.emission"),
        ("candle-study.ember", "render.exposure"),
        ("candle-study.ember", "sim.turbulence"),
    ] {
        let project = Project::load(&samples_dir().join(file)).expect("sample loads");
        let keys = project.document.timeline.keys_of(path);
        assert!(
            keys.len() >= 3,
            "{file} needs keyed {path}, found {}",
            keys.len()
        );
        let values: Vec<f32> = keys.iter().map(|key| key.value).collect();
        assert!(
            values
                .windows(2)
                .any(|pair| (pair[0] - pair[1]).abs() > 0.05),
            "{file} {path} keys never change value"
        );
        // The keyed value really moves between the first and last key.
        let early = keys.first().expect("a key").frame;
        let late = keys.last().expect("a key").frame;
        let a = project.document.timeline.value(path, early as f32);
        let b = project.document.timeline.value(path, late as f32);
        assert!(
            a.is_some() && b.is_some(),
            "{file} {path} has no timeline value"
        );
        assert!(
            (a.unwrap() - b.unwrap()).abs() > 0.05,
            "{file} {path} reads the same at both ends"
        );
    }
}

#[test]
fn the_sample_metadata_is_unique_and_described() {
    for (index, sample) in SAMPLE_SCENES.iter().enumerate() {
        assert!(sample.file.ends_with(".ember"));
        assert!(!sample.title.is_empty());
        assert!(sample.description.len() >= 12);
        assert!(openember_graph::presets::graph_preset(sample.preset).is_some());
        assert_eq!(openember_graph::presets::sample(sample.file), Some(sample));
        for other in &SAMPLE_SCENES[..index] {
            assert_ne!(sample.file, other.file);
            assert_ne!(sample.title, other.title);
        }
    }
    assert!(openember_graph::presets::sample("missing.ember").is_none());
}
