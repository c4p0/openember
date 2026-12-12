//! A mesh preset's card finds its mesh through the library's own compile path.

use std::path::PathBuf;

use openember_library::mesh_root;

fn temp_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("openember-mesh-root-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

#[test]
fn a_mesh_preset_card_finds_its_mesh() {
    let repo = mesh_root::repo_root();
    assert!(
        repo.join("assets/meshes/funnel.obj").is_file(),
        "repo root is {}",
        repo.display()
    );

    let compiled = mesh_root::compile_preset("funnel_flame", &repo).expect("the preset compiles");
    let emitter = compiled
        .emitters
        .iter()
        .find(|emitter| !emitter.samples.is_empty())
        .expect("a mesh emitter with samples");
    assert_eq!(
        emitter.shape.mesh_error, None,
        "mesh error: {:?}",
        emitter.shape.mesh_error
    );
    assert!(
        !emitter.samples.is_empty(),
        "the emitter reports a non-zero sample count"
    );

    // The same preset compiled against the wrong folder proves the root matters:
    // that is exactly the process-folder bug the library had.
    let wrong = temp_dir();
    let broken = mesh_root::compile_preset("funnel_flame", &wrong).expect("still compiles");
    let broken_emitter = broken.emitters.first().expect("an emitter");
    assert!(
        broken_emitter.shape.mesh_error.is_some(),
        "a temp root cannot find the mesh"
    );
    let _ = std::fs::remove_dir_all(&wrong);
}
