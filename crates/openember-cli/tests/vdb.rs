//! The `vdb` command: write a volume JSON file to OpenVDB, read it back,
//! decode both fields, and reject bad input with stable error codes.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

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

fn json(output: &Output) -> Value {
    let text = String::from_utf8_lossy(&output.stdout);
    serde_json::from_str(&text).unwrap_or_else(|error| {
        panic!(
            "stdout is not JSON ({error}): {text}\nstderr: {}",
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

fn temp_root(label: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("openember-vdb-cli-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp dir");
    root
}

/// A tiny exact volume: values chosen so JSON and float round-trips are exact.
fn volume(size: [u32; 3], cell_size: f32) -> Value {
    let cells = (size[0] * size[1] * size[2]) as usize;
    let mut density = vec![0.0f32; cells];
    let mut temperature = vec![0.0f32; cells];
    let index = (1 + size[0] * (1 + size[1] * 2)) as usize;
    density[index] = 1.25;
    density[index + 1] = 0.5;
    temperature[index] = 4.0;
    temperature[index + 1] = 2.5;
    json!({
        "size": size,
        "cell_size": cell_size,
        "density": density,
        "temperature": temperature,
    })
}

#[test]
fn vdb_write_then_read_round_trips_both_fields() {
    let root = temp_root("roundtrip");
    let source = volume([4, 4, 4], 0.25);
    let input = root.join("volume.json");
    std::fs::write(&input, serde_json::to_string(&source).unwrap()).expect("write input");

    let out = root.join("plume.vdb");
    let written = run(
        &root,
        &[
            "vdb",
            "write",
            input.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(written.status.success(), "write failed: {written:?}");
    let value = json(&written);
    assert_eq!(value["ok"], true);
    assert_eq!(value["command"], "vdb");
    assert_eq!(value["grid"]["size"], json!([4, 4, 4]));
    assert_eq!(value["grid"]["cell_size"], 0.25);
    assert_eq!(value["grids"], json!(["density", "temperature"]));
    assert_eq!(value["density"]["max"], 1.25);
    assert_eq!(value["density"]["nonzero"], 2);
    assert_eq!(value["temperature"]["max"], 4.0);
    assert!(value["bytes"].as_u64().unwrap() > 100);

    let decoded_path = root.join("decoded.json");
    let read = run(
        &root,
        &[
            "vdb",
            "read",
            out.to_str().unwrap(),
            "--out",
            decoded_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(read.status.success(), "read failed: {read:?}");
    let value = json(&read);
    assert_eq!(value["ok"], true);
    assert_eq!(value["command"], "vdb");
    assert_eq!(value["grid"]["size"], json!([4, 4, 4]));
    assert_eq!(value["grid"]["cell_size"], 0.25);
    let grids = value["grids"].as_array().expect("grids");
    assert_eq!(grids.len(), 2);
    assert_eq!(grids[0]["name"], "density");
    assert_eq!(grids[0]["class"], "fog volume");
    assert_eq!(grids[0]["type"], "Tree_float_5_4_3");
    assert_eq!(grids[0]["background"], 0.0);
    assert_eq!(grids[1]["name"], "temperature");
    assert_eq!(value["density"]["max"], 1.25);
    assert_eq!(value["density"]["nonzero"], 2);
    assert_eq!(value["temperature"]["max"], 4.0);
    assert_eq!(value["other_grids"], json!([]));
    assert_eq!(value["out"], json!(decoded_path));

    let decoded: Value =
        serde_json::from_str(&std::fs::read_to_string(&decoded_path).unwrap()).unwrap();
    assert_eq!(decoded, source, "density and temperature survive exactly");

    // Writing the decoded JSON again produces a VDB that reads the same.
    let copy = root.join("copy.vdb");
    let second = run(
        &root,
        &[
            "vdb",
            "write",
            decoded_path.to_str().unwrap(),
            "--out",
            copy.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(second.status.success(), "second write failed: {second:?}");
    let reread = run(&root, &["vdb", "read", copy.to_str().unwrap(), "--json"]);
    assert!(reread.status.success(), "reread failed: {reread:?}");
    let reread = json(&reread);
    assert_eq!(reread["density"]["min"], 0.0);
    assert_eq!(reread["density"]["max"], 1.25);
    assert_eq!(reread["density"]["nonzero"], 2);
    assert_eq!(reread["temperature"]["max"], 4.0);
    assert_eq!(reread["bytes"], value["bytes"]);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn vdb_read_prints_a_plain_text_line() {
    let root = temp_root("text");
    let input = root.join("volume.json");
    std::fs::write(
        &input,
        serde_json::to_string(&volume([4, 4, 4], 0.25)).unwrap(),
    )
    .unwrap();
    let out = root.join("plume.vdb");
    let written = run(
        &root,
        &[
            "vdb",
            "write",
            input.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ],
    );
    assert!(written.status.success(), "write failed: {written:?}");
    let text = String::from_utf8_lossy(&written.stdout);
    assert!(text.contains("4x4x4"), "{text}");
    assert!(text.contains("density"), "{text}");
    let read = run(&root, &["vdb", "read", out.to_str().unwrap()]);
    assert!(read.status.success(), "read failed: {read:?}");
    let text = String::from_utf8_lossy(&read.stdout);
    assert!(text.contains("4x4x4 cells"), "{text}");
    assert!(text.contains("density (fog volume"), "{text}");
    assert!(text.contains("temperature (fog volume"), "{text}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn vdb_errors_have_stable_codes() {
    let root = temp_root("errors");
    let missing = root.join("missing.vdb");
    let out = run(&root, &["vdb", "read", missing.to_str().unwrap(), "--json"]);
    assert!(!out.status.success());
    assert_eq!(json(&out)["error"]["code"], "io");

    let bad = root.join("bad.json");
    std::fs::write(&bad, "{not json").unwrap();
    let target = root.join("target.vdb");
    let out = run(
        &root,
        &[
            "vdb",
            "write",
            bad.to_str().unwrap(),
            "--out",
            target.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(!out.status.success());
    assert_eq!(json(&out)["error"]["code"], "vdb");
    assert!(
        json(&out)["error"]["message"]
            .as_str()
            .unwrap()
            .contains("invalid")
    );

    let wrong_size = root.join("wrong-size.json");
    std::fs::write(
        &wrong_size,
        json!({"size":[2,2,2],"cell_size":0.1,"density":[1.0],"temperature":[1.0]}).to_string(),
    )
    .unwrap();
    let out = run(
        &root,
        &[
            "vdb",
            "write",
            wrong_size.to_str().unwrap(),
            "--out",
            target.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(!out.status.success());
    assert_eq!(json(&out)["error"]["code"], "vdb");
    assert!(
        json(&out)["error"]["message"]
            .as_str()
            .unwrap()
            .contains("needs 8")
    );

    let out = run(
        &root,
        &["vdb", "write", wrong_size.to_str().unwrap(), "--json"],
    );
    assert!(!out.status.success());
    assert_eq!(json(&out)["error"]["code"], "usage");

    let out = run(
        &root,
        &["vdb", "convert", missing.to_str().unwrap(), "--json"],
    );
    assert!(!out.status.success());
    assert_eq!(json(&out)["error"]["code"], "usage");

    let not_vdb = root.join("not-vdb.txt");
    std::fs::write(&not_vdb, "hello").unwrap();
    let out = run(&root, &["vdb", "read", not_vdb.to_str().unwrap(), "--json"]);
    assert!(!out.status.success());
    assert_eq!(json(&out)["error"]["code"], "vdb");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn vdb_write_velocity_and_compression_round_trips() {
    let root = temp_root("velocity-compression");
    let size = [4u32, 4, 4];
    let cells = 64usize;
    let mut density = vec![0.0f32; cells];
    let mut temperature = vec![0.0f32; cells];
    let mut velocity = vec![[0.0f32; 3]; cells];
    density[21] = 1.25;
    temperature[21] = 4.0;
    velocity[21] = [0.5, -1.5, 2.25];
    velocity[22] = [-0.25, 0.75, 0.0];
    let source = json!({
        "size": size,
        "cell_size": 0.25,
        "density": density,
        "temperature": temperature,
        "velocity": velocity,
    });
    let input = root.join("volume.json");
    std::fs::write(&input, serde_json::to_string(&source).unwrap()).expect("write input");

    for name in ["zip", "blosc"] {
        let out = root.join(format!("plume-{name}.vdb"));
        let written = run(
            &root,
            &[
                "vdb",
                "write",
                input.to_str().unwrap(),
                "--out",
                out.to_str().unwrap(),
                "--compression",
                name,
                "--json",
            ],
        );
        assert!(written.status.success(), "write {name} failed: {written:?}");
        let value = json(&written);
        assert_eq!(value["ok"], true);
        assert_eq!(value["compression"], name);
        assert_eq!(
            value["grids"],
            json!(["density", "temperature", "velocity"])
        );
        assert_eq!(value["velocity"]["nonzero"], 2);
        assert_eq!(value["velocity"]["cells"], 64);

        let decoded_path = root.join(format!("decoded-{name}.json"));
        let read = run(
            &root,
            &[
                "vdb",
                "read",
                out.to_str().unwrap(),
                "--out",
                decoded_path.to_str().unwrap(),
                "--json",
            ],
        );
        assert!(read.status.success(), "read {name} failed: {read:?}");
        let value = json(&read);
        assert_eq!(value["grids"].as_array().expect("grids").len(), 3);
        assert_eq!(value["grids"][2]["name"], "velocity");
        assert_eq!(value["grids"][2]["type"], "Tree_vec3s_5_4_3");
        assert_eq!(value["velocity"]["nonzero"], 2);
        assert_eq!(value["velocity"]["min"], json!([-0.25, -1.5, 0.0]));
        assert_eq!(value["velocity"]["max"], json!([0.5, 0.75, 2.25]));
        assert!((value["velocity"]["max_speed"].as_f64().unwrap() - 2.75).abs() < 1.0e-3);
        assert_eq!(value["level_set"], Value::Null);
        let decoded: Value =
            serde_json::from_str(&std::fs::read_to_string(&decoded_path).unwrap()).unwrap();
        assert_eq!(
            decoded, source,
            "density, temperature and velocity survive exactly"
        );
    }

    let out = root.join("bad.vdb");
    let out_arg = out.to_str().unwrap();
    let bad = run(
        &root,
        &[
            "vdb",
            "write",
            input.to_str().unwrap(),
            "--out",
            out_arg,
            "--compression",
            "lz4",
            "--json",
        ],
    );
    assert!(!bad.status.success());
    assert_eq!(json(&bad)["error"]["code"], "usage");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn vdb_read_decodes_the_level_set_sample() {
    let root = temp_root("levelset");
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/levelset.vdb");
    let out = run(&root, &["vdb", "read", sample.to_str().unwrap(), "--json"]);
    assert!(out.status.success(), "read level set failed: {out:?}");
    let value = json(&out);
    assert_eq!(value["ok"], true);
    assert_eq!(value["grid"]["size"], json!([32, 32, 32]));
    assert_eq!(value["grids"][0]["name"], "levelset");
    assert_eq!(value["grids"][0]["class"], "level set");
    assert_eq!(value["temperature"], Value::Null);
    assert_eq!(value["velocity"], Value::Null);
    assert_eq!(value["level_set"], Value::Null);
    assert!(value["density"]["min"].as_f64().unwrap() < 0.0);
    assert!(value["density"]["max"].as_f64().unwrap() > 0.0);
    assert!(value["other_grids"].as_array().unwrap().is_empty());

    let text = run(&root, &["vdb", "read", sample.to_str().unwrap()]);
    assert!(text.status.success());
    let text = String::from_utf8_lossy(&text.stdout);
    assert!(text.contains("levelset (level set"), "{text}");
    let _ = std::fs::remove_dir_all(&root);
}
