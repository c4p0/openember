//! Save, load and the document version.

use openember_graph::document::Document;
use openember_graph::presets;

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("openember-graph-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir.join("plume.oeg")
}

#[test]
fn save_then_load_gives_the_same_document() {
    let document = presets::plume_document();
    let path = scratch("roundtrip");
    document.save(&path).expect("save the document");
    let loaded = Document::load(&path).expect("load the document");

    assert_eq!(loaded, document);
    assert_eq!(loaded.version, openember_graph::document::DOCUMENT_VERSION);
    assert_eq!(loaded.name, "plume");
    assert_eq!(loaded.graph.nodes().len(), 5);
    assert_eq!(loaded.graph.links().len(), 4);
    assert!(path.extension().is_some_and(|ext| ext == "oeg"));

    let text = std::fs::read_to_string(&path).expect("read the file back");
    assert_eq!(text.trim_start().chars().next(), Some('{'));
    assert!(text.contains("\"version\": 3"));

    let _ = std::fs::remove_dir_all(path.parent().expect("parent folder"));
}

#[test]
fn a_newer_version_is_refused() {
    let text = r#"{"version": 4, "graph": {}}"#;
    assert!(Document::parse_json(text).is_err());
}
