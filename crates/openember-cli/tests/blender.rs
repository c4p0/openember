//! The Blender bridge acceptance test: a small `.ember` project becomes a VDB
//! sequence, a Blender Python script and a manifest, all through one command.
//! It runs on the deterministic CPU fallback so it passes headless on every CI
//! system.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use openember_graph::{NodeKind, Project, presets::plume_document};
use serde_json::Value;

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_openember-cli")
}

fn run(cwd: &Path, args: &[&str]) -> Output {
    let output = Command::new(binary())
        .args(args)
        .current_dir(cwd)
        .env("OPENEMBER_CPU", "1")
        .output()
        .expect("spawn openember-cli");
    println!(
        "$ openember-cli {}\nexit {}\n{}",
        args.join(" "),
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&output.stdout)
    );
    if !output.stderr.is_empty() {
        println!("stderr: {}", String::from_utf8_lossy(&output.stderr));
    }
    output
}

fn temp_root(label: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("openember-blender-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp dir");
    root
}

/// A tiny project: plume graph at 16^3 with frame rate 24 and window 0..1.
fn write_project(root: &Path) -> PathBuf {
    let mut document = plume_document();
    assert!(document.graph.set_resolution(16), "16^3 is a valid grid");
    let sim = document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Simulation(_)))
        .map(|node| node.id);
    if let Some(node) = sim.and_then(|id| document.graph.node_mut(id))
        && let NodeKind::Simulation(params) = &mut node.kind
    {
        params.frame_rate = 24.0;
    }
    let render = document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Render(_)))
        .map(|node| node.id);
    if let Some(node) = render.and_then(|id| document.graph.node_mut(id))
        && let NodeKind::Render(params) = &mut node.kind
    {
        params.render_resolution = 16;
    }
    let mut project = Project::new(document);
    project.preferences.frame_rate = 24;
    project.export.name = "bridge".to_string();
    project.export.start = 0;
    project.export.end = 1;
    let path = root.join("small.ember");
    project.save(&path).expect("save small project");
    path
}

#[test]
fn one_command_writes_vdb_frames_script_and_manifest() {
    let root = temp_root("export");
    write_project(&root);
    let out = root.join("package");
    let output = run(
        &root,
        &[
            "blender",
            "small.ember",
            "--out",
            "package",
            "--frame",
            "0-1",
            "--res",
            "16",
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(0));
    let value: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    assert_eq!(value["version"], 1);
    assert_eq!(value["command"], "blender");
    assert_eq!(value["ok"], true);
    assert_eq!(value["frame_count"], 2);
    assert_eq!(value["frames"], serde_json::json!([0, 1]));
    assert_eq!(value["frame_rate"], 24);
    assert_eq!(value["grid"], 16);
    assert_eq!(value["backend"], "cpu");
    assert!(value["vdb_bytes"].as_u64().unwrap_or(0) > 0);

    // The VDB sequence is in vdb/ and every file starts with the VDB magic.
    let files = value["vdb_files"].as_array().expect("vdb_files");
    assert_eq!(files.len(), 2);
    for (index, entry) in files.iter().enumerate() {
        assert_eq!(entry["frame"], index);
        let file = entry["file"].as_str().expect("file");
        let path = out.join(file);
        let bytes = std::fs::read(&path).unwrap_or_else(|_| panic!("missing {}", path.display()));
        assert!(
            bytes.starts_with(&[0x20, 0x42, 0x44, 0x56]),
            "not a VDB: {}",
            path.display()
        );
        assert_eq!(entry["bytes"], bytes.len() as u64);
    }

    // The script exists, carries the real values and is valid Python.
    let script_path = out.join("openember_to_blender.py");
    let script = std::fs::read_to_string(&script_path).expect("script");
    for needle in [
        "import bpy",
        "ShaderNodeVolumePrincipled",
        "ShaderNodeBlackbody",
        "Principled Volume",
        "VDB_FRAMES = [0, 1]",
        "use_sequence_detection=True",
        "FRAME_RATE = 24",
        "GRID_SIZE = 16",
        "bridge_0000.vdb",
        "\"CYCLES\"",
        "AgX",
        "OpenEmber Volume",
        "OpenEmber bridge ready",
    ] {
        assert!(script.contains(needle), "script misses {needle:?}");
    }
    if let Ok(check) = Command::new("python3")
        .args(["-m", "py_compile"])
        .arg(&script_path)
        .output()
    {
        assert!(
            check.status.success(),
            "generated script is not valid Python: {}",
            String::from_utf8_lossy(&check.stderr)
        );
    }

    // The manifest records the same package in one JSON object.
    let manifest: Value =
        serde_json::from_slice(&std::fs::read(out.join("blender_bridge.json")).expect("manifest"))
            .expect("manifest JSON");
    assert_eq!(manifest["format"], "openember-blender-bridge");
    assert_eq!(manifest["version"], 1);
    assert_eq!(manifest["frames"], serde_json::json!([0, 1]));
    assert_eq!(manifest["frame_count"], 2);
    assert_eq!(manifest["frame_rate"], 24);
    assert_eq!(manifest["grid"], serde_json::json!([16, 16, 16]));
    assert_eq!(manifest["script"], "openember_to_blender.py");
    assert_eq!(manifest["vdb_folder"], "vdb");
    assert_eq!(manifest["vdb_files"].as_array().map(Vec::len), Some(2));
}

#[test]
fn the_bridge_uses_the_project_window_when_no_frame_flag_is_given() {
    let root = temp_root("window");
    write_project(&root);
    let output = run(&root, &["blender", "small.ember", "--out", "pkg", "--json"]);
    assert_eq!(output.status.code(), Some(0));
    let value: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    assert_eq!(value["ok"], true);
    assert_eq!(value["frames"], serde_json::json!([0, 1]));
    // No --res: the project Render node render_resolution (16) is used.
    assert_eq!(value["grid"], 16);
}

#[test]
fn bad_input_fails_with_a_stable_code_and_no_package() {
    let root = temp_root("errors");
    write_project(&root);
    let missing = run(&root, &["blender", "gone.ember", "--json"]);
    assert_eq!(missing.status.code(), Some(1));
    let value: Value = serde_json::from_slice(&missing.stdout).expect("JSON");
    assert_eq!(value["ok"], false);
    assert_eq!(value["error"]["code"], "io");

    let bad_res = run(&root, &["blender", "small.ember", "--res", "0", "--json"]);
    assert_eq!(bad_res.status.code(), Some(1));
    let value: Value = serde_json::from_slice(&bad_res.stdout).expect("JSON");
    assert_eq!(value["error"]["code"], "usage");
    assert!(!root.join("blender_bridge").exists());

    let bad_frame = run(
        &root,
        &[
            "blender",
            "small.ember",
            "--frame",
            "9-1",
            "--res",
            "16",
            "--json",
        ],
    );
    assert_eq!(bad_frame.status.code(), Some(1));
    let value: Value = serde_json::from_slice(&bad_frame.stdout).expect("JSON");
    assert_eq!(value["error"]["code"], "usage");
}
