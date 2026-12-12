//! Cancel stops the run and keeps the files already written.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use openember_io::export::manifest;
use openember_io::export::{ExportFailure, ExportSettings, Format, Frame, FrameSource, export};

struct CancelAfter {
    width: u32,
    height: u32,
    flag: Arc<AtomicBool>,
    after: u32,
    rendered: u32,
}

impl FrameSource for CancelAfter {
    fn frame(&mut self, index: u32) -> Result<Frame, ExportFailure> {
        if index >= self.after {
            self.flag.store(true, Ordering::Relaxed);
        }
        self.rendered += 1;
        let mut rgba8 = vec![0u8; self.width as usize * self.height as usize * 4];
        for chunk in rgba8.chunks_mut(4) {
            chunk[0] = index as u8;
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

#[test]
fn a_cancelled_run_keeps_the_frames_it_wrote() {
    let folder = scratch("cancel");
    let settings = ExportSettings {
        start: 0,
        end: 9,
        width: 32,
        height: 16,
        format: Format::Png,
        folder: folder.clone(),
        ..ExportSettings::default()
    };
    let flag = Arc::new(AtomicBool::new(false));
    let mut source = CancelAfter {
        width: settings.width,
        height: settings.height,
        flag: flag.clone(),
        after: 3,
        rendered: 0,
    };
    let outcome = export(&settings, &mut source, &flag, &mut |_| {}).expect("export");

    assert!(outcome.cancelled, "the run reports the cancel");
    assert_eq!(source.rendered, 4, "frames 0 to 3 were rendered");
    assert_eq!(outcome.files.len(), 4, "four files stay on disk");
    for path in &outcome.files {
        assert!(path.exists());
    }
    // Frame 4 and later were never asked for.
    assert!(!folder.join("plume_0004.png").exists());
    assert!(!folder.join("plume_0009.png").exists());

    let manifest = manifest::read(&outcome.manifest).expect("the manifest is written");
    assert!(manifest.cancelled);
    assert_eq!(manifest.files.len(), 4);
    assert_eq!(manifest.frames, 10);
    let _ = std::fs::remove_dir_all(folder);
}
