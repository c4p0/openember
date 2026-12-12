//! A VDB sequence writes one real OpenVDB file per frame.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use openember_core::{Grid, Volume};
use openember_io::export::{ExportFailure, ExportSettings, Format, Frame, FrameSource, export};

const GRID: Grid = Grid {
    size: [8, 8, 8],
    cell_size: 0.1,
};

struct Clouds {
    frame: u32,
}

impl FrameSource for Clouds {
    fn frame(&mut self, index: u32) -> Result<Frame, ExportFailure> {
        self.frame = index;
        let cells = GRID.cell_count();
        let volume = Volume {
            density: vec![0.5 + index as f32 * 0.1; cells],
            temperature: vec![1.0; cells],
            velocity: vec![[0.0, 0.0, 0.0]; cells],
        };
        Ok(Frame {
            width: 8,
            height: 8,
            volume: Some(volume),
            grid: Some(GRID),
            ..Frame::default()
        })
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("openember-export-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn every_frame_becomes_a_vdb_file() {
    let folder = scratch("vdb");
    let settings = ExportSettings {
        start: 0,
        end: 1,
        width: 8,
        height: 8,
        format: Format::Vdb,
        folder: folder.clone(),
        ..ExportSettings::default()
    };
    let mut source = Clouds { frame: 0 };
    let cancel = AtomicBool::new(false);
    let outcome = export(&settings, &mut source, &cancel, &mut |_| {}).expect("export");
    assert_eq!(outcome.files.len(), 2);
    for path in &outcome.files {
        let bytes = std::fs::read(path).expect("read vdb");
        assert_eq!(&bytes[0..4], &[0x20, 0x42, 0x44, 0x56], "VDB magic");
        assert!(bytes.len() > 1000, "a tree is inside");
        assert_eq!(path.extension().unwrap(), "vdb");
    }
    // The two frames hold different density, so the files differ.
    let first = std::fs::read(&outcome.files[0]).expect("first");
    let second = std::fs::read(&outcome.files[1]).expect("second");
    assert_ne!(first, second);
    let _ = std::fs::remove_dir_all(folder);
}
