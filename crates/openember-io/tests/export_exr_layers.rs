//! A multi-layer EXR keeps every layer and its values.

use std::path::PathBuf;

use openember_io::export::exr::{self, Layer};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("openember-layers-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn every_layer_comes_back_with_its_values() {
    let folder = scratch("round-trip");
    let path = folder.join("frame_0000.exr");
    let (width, height) = (4u32, 3u32);
    let names = ["beauty", "density", "temperature", "velocity", "pressure"];
    let mut layers = Vec::new();
    for (index, name) in names.iter().enumerate() {
        let mut layer = Layer::new(name, width, height);
        for (slot, value) in layer.rgba.iter_mut().enumerate() {
            // Beauty carries light above one; the others stay small.
            *value = if index == 0 {
                slot as f32 * 3.0
            } else {
                index as f32 + slot as f32 * 0.5
            };
        }
        layers.push(layer);
    }
    exr::write_exr_layers(&path, width, height, &layers).expect("write");
    let (read_width, read_height, read) = exr::read_exr_layers(&path).expect("read");
    assert_eq!((read_width, read_height), (width, height));
    assert_eq!(read.len(), names.len());
    // The file keeps its channels in alphabetical order, so a layer comes back
    // by name, not by the order it was written in.
    for written in &layers {
        let back = read
            .iter()
            .find(|layer| layer.name == written.name)
            .unwrap_or_else(|| panic!("layer {} is missing", written.name));
        assert_eq!(written.rgba, back.rgba, "layer {}", written.name);
    }
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn a_layer_with_the_wrong_size_is_refused() {
    let folder = scratch("bad");
    let path = folder.join("bad.exr");
    let layers = [Layer {
        name: "beauty".to_string(),
        rgba: vec![0.0; 8],
    }];
    assert!(exr::write_exr_layers(&path, 4, 4, &layers).is_err());
    assert!(!path.exists());
}
