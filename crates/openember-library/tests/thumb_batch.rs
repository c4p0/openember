//! The batch entry point: order, keys and the empty case.

use openember_graph::presets;
use openember_library::{ThumbnailRenderer, render_thumbnails};

#[test]
fn an_empty_batch_is_ok_and_calls_nothing() {
    let mut seen = 0;
    let result = render_thumbnails(&[], 320, |_key, _rgba| seen += 1);
    assert!(result.is_ok(), "empty batch must not fail");
    assert_eq!(seen, 0);
}

#[test]
fn a_batch_visits_every_item_in_order() {
    // The thumbnails need a device, so the test is opt-in: without
    // OPENEMBER_GPU_TESTS=1 the rest of the suite still covers the library.
    if std::env::var("OPENEMBER_GPU_TESTS").as_deref() != Ok("1") {
        println!("openember: GPU test skipped, set OPENEMBER_GPU_TESTS=1 to run it");
        return;
    }
    if ThumbnailRenderer::new().is_err() {
        return;
    }
    let names = ["candle", "box_jet"];
    let items: Vec<(String, openember_graph::Document)> = names
        .iter()
        .filter_map(|name| presets::graph_preset(name).map(|doc| (name.to_string(), doc)))
        .collect();
    if items.len() < 2 {
        return;
    }
    let mut seen: Vec<String> = Vec::new();
    let result = render_thumbnails(&items, 64, |key, rgba| {
        assert!(!rgba.is_empty(), "a thumbnail has pixels");
        seen.push(key.to_string());
    });
    assert!(result.is_ok());
    assert_eq!(seen, vec!["candle".to_string(), "box_jet".to_string()]);
}
