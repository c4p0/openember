//! A flipbook atlas: cell order, size and sidecar.

use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use openember_io::export::manifest;
use openember_io::export::{ExportFailure, ExportSettings, Format, Frame, FrameSource, export};

/// Sixteen clearly different colours.
const COLORS: [[u8; 3]; 16] = [
    [255, 0, 0],
    [0, 255, 0],
    [0, 0, 255],
    [255, 255, 0],
    [255, 0, 255],
    [0, 255, 255],
    [128, 0, 0],
    [0, 128, 0],
    [0, 0, 128],
    [128, 128, 0],
    [128, 0, 128],
    [0, 128, 128],
    [60, 60, 60],
    [200, 100, 50],
    [50, 100, 200],
    [250, 250, 250],
];

struct Solids {
    width: u32,
    height: u32,
}

impl FrameSource for Solids {
    fn frame(&mut self, index: u32) -> Result<Frame, ExportFailure> {
        let color = COLORS[index as usize % COLORS.len()];
        let mut rgba8 = vec![0u8; self.width as usize * self.height as usize * 4];
        for chunk in rgba8.chunks_mut(4) {
            chunk[0] = color[0];
            chunk[1] = color[1];
            chunk[2] = color[2];
            chunk[3] = 255;
        }
        Ok(Frame {
            width: self.width,
            height: self.height,
            rgba8,
            ..Frame::default()
        })
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("openember-export-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn decode(path: &PathBuf) -> (u32, u32, Vec<u8>) {
    let decoder = png::Decoder::new(BufReader::new(File::open(path).expect("open png")));
    let mut reader = decoder.read_info().expect("png header");
    let mut buffer = vec![0u8; reader.output_buffer_size().expect("png size")];
    let info = reader.next_frame(&mut buffer).expect("png frame");
    buffer.truncate(info.buffer_size());
    (info.width, info.height, buffer)
}

#[test]
fn an_atlas_holds_every_frame_in_order() {
    let folder = scratch("flipbook");
    let settings = ExportSettings {
        start: 0,
        end: 15,
        width: 32,
        height: 24,
        format: Format::Flipbook,
        columns: 4,
        rows: 4,
        folder: folder.clone(),
        ..ExportSettings::default()
    };
    assert_eq!(settings.frames(), 16);
    let mut source = Solids {
        width: settings.width,
        height: settings.height,
    };
    let cancel = AtomicBool::new(false);
    let outcome = export(&settings, &mut source, &cancel, &mut |_| {}).expect("export");
    assert_eq!(outcome.files.len(), 2, "the atlas and its sidecar");

    let atlas_path = outcome
        .files
        .iter()
        .find(|path| path.extension().is_some_and(|ext| ext == "png"))
        .expect("atlas");
    let (width, height, pixels) = decode(atlas_path);
    assert_eq!((width, height), (128, 96), "4x4 cells of 32x24");

    // Every cell centre holds the colour of its frame.
    for (index, color) in COLORS.iter().enumerate() {
        let column = index % 4;
        let row = index / 4;
        let x = column * 32 + 16;
        let y = row * 24 + 12;
        let offset = (y * 128 + x) * 4;
        assert_eq!(
            &pixels[offset..offset + 3],
            color,
            "cell {index} colour at {x},{y}"
        );
        assert_eq!(pixels[offset + 3], 255);
    }

    let sidecar = outcome
        .files
        .iter()
        .find(|path| path.extension().is_some_and(|ext| ext == "json"))
        .expect("sidecar");
    let text = std::fs::read_to_string(sidecar).expect("read sidecar");
    let value: serde_json::Value = serde_json::from_str(&text).expect("sidecar json");
    assert_eq!(value["count"], 16);
    assert_eq!(value["columns"], 4);
    assert_eq!(value["rows"], 4);
    assert_eq!(value["frame_width"], 32);
    assert_eq!(value["frame_height"], 24);
    assert_eq!(value["start"], 0);
    assert_eq!(value["end"], 15);
    assert_eq!(value["step"], 1);

    let manifest = manifest::read(&outcome.manifest).expect("manifest");
    assert_eq!(manifest.file_count, 2);
    assert_eq!(manifest.format, "flipbook");
    assert_eq!(manifest.columns, 4);
    assert_eq!(manifest.rows, 4);
    // Both the atlas and its sidecar are listed with a checksum.
    assert_eq!(manifest.files.len(), 2);
    for file in &manifest.files {
        assert_eq!(file.checksum.len(), 16);
        assert!(file.bytes > 0);
    }
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn a_partly_filled_grid_leaves_the_rest_transparent() {
    let folder = scratch("flipbook-half");
    let settings = ExportSettings {
        start: 0,
        end: 4,
        width: 16,
        height: 8,
        format: Format::Flipbook,
        columns: 2,
        rows: 3,
        folder: folder.clone(),
        ..ExportSettings::default()
    };
    assert_eq!(settings.frames(), 5, "five cells of six are filled");
    let mut source = Solids {
        width: settings.width,
        height: settings.height,
    };
    let cancel = AtomicBool::new(false);
    let outcome = export(&settings, &mut source, &cancel, &mut |_| {}).expect("export");
    let atlas = outcome
        .files
        .iter()
        .find(|path| path.extension().is_some_and(|ext| ext == "png"))
        .expect("atlas");
    let (width, height, pixels) = decode(atlas);
    assert_eq!((width, height), (32, 24), "2x3 cells of 16x8");

    // Five frames fill rows 0 and 1 and the first cell of row 2. The last cell
    // of the bottom row is transparent, not black.
    let empty = ((2 * 8 + 4) * 32 + (16 + 8)) * 4;
    assert_eq!(&pixels[empty..empty + 4], &[0, 0, 0, 0], "empty cell");
    let filled = ((2 * 8 + 4) * 32 + 8) * 4;
    assert_eq!(pixels[filled + 3], 255, "frame 4 keeps its cell");

    let sidecar = outcome
        .files
        .iter()
        .find(|path| path.extension().is_some_and(|ext| ext == "json"))
        .expect("sidecar");
    let text = std::fs::read_to_string(sidecar).expect("read sidecar");
    let value: serde_json::Value = serde_json::from_str(&text).expect("sidecar json");
    assert_eq!(value["count"], 5, "the sidecar keeps the real frame count");
    assert_eq!(value["columns"], 2);
    assert_eq!(value["rows"], 3);
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn frames_that_do_not_fit_the_grid_are_refused() {
    let folder = scratch("flipbook-small");
    let settings = ExportSettings {
        start: 0,
        end: 20,
        format: Format::Flipbook,
        columns: 2,
        rows: 2,
        folder: folder.clone(),
        ..ExportSettings::default()
    };
    assert!(settings.validate().is_err());
    let _ = std::fs::remove_dir_all(folder);
}
