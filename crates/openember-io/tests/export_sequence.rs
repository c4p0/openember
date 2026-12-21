//! A PNG sequence: names, count and the manifest.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use openember_io::export::{ExportFailure, ExportSettings, Format, Frame, FrameSource, export};
use openember_io::export::{manifest, naming};

struct Gradient {
    width: u32,
    height: u32,
}

impl FrameSource for Gradient {
    fn frame(&mut self, index: u32) -> Result<Frame, ExportFailure> {
        let mut rgba8 = vec![0u8; self.width as usize * self.height as usize * 4];
        for (pixel, chunk) in rgba8.chunks_mut(4).enumerate() {
            chunk[0] = index as u8;
            chunk[1] = (pixel % self.width as usize) as u8;
            chunk[2] = 40;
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

fn settings(folder: PathBuf) -> ExportSettings {
    ExportSettings {
        name: "plume".to_string(),
        start: 0,
        end: 7,
        step: 1,
        width: 64,
        height: 32,
        format: Format::Png,
        folder,
        ..ExportSettings::default()
    }
}

#[test]
fn a_sequence_writes_one_file_per_frame_and_a_manifest() {
    let folder = scratch("sequence");
    let settings = settings(folder.clone());
    let mut source = Gradient {
        width: settings.width,
        height: settings.height,
    };
    let cancel = AtomicBool::new(false);
    let outcome = export(&settings, &mut source, &cancel, &mut |_| {}).expect("export");

    assert!(!outcome.cancelled);
    assert_eq!(outcome.files.len(), 8);
    assert_eq!(outcome.files.len(), settings.frames() as usize);
    for (index, path) in outcome.files.iter().enumerate() {
        let expected = naming::file_name(&settings.pattern, &settings.name, index as u32, "png");
        assert_eq!(path.file_name().unwrap().to_string_lossy(), expected);
        assert!(path.exists(), "{expected} exists");
        assert!(
            std::fs::metadata(path).unwrap().len() > 0,
            "{expected} is not empty"
        );
    }

    let manifest = manifest::read(&outcome.manifest).expect("manifest");
    assert_eq!(manifest.files.len(), 8);
    assert_eq!(manifest.frames, 8);
    assert_eq!(manifest.format, "png");
    assert_eq!(manifest.start, 0);
    assert_eq!(manifest.end, 7);
    assert!(!manifest.cancelled);
    let frames: Vec<u32> = manifest
        .files
        .iter()
        .filter_map(|file| file.frame)
        .collect();
    assert_eq!(frames, vec![0, 1, 2, 3, 4, 5, 6, 7]);
    for file in &manifest.files {
        assert_eq!(file.checksum.len(), 16);
        assert!(file.checksum.chars().all(|c| c.is_ascii_hexdigit()));
        assert!(file.bytes > 0);
        assert!(file.path.starts_with("plume"), "{}", file.path);
    }
    // Two files with different pixels have different checksums.
    assert_ne!(manifest.files[0].checksum, manifest.files[1].checksum);
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn a_step_skips_frames_by_their_number() {
    let folder = scratch("step");
    let settings = ExportSettings {
        step: 2,
        end: 7,
        format: Format::Png,
        folder: folder.clone(),
        ..settings(folder.clone())
    };
    assert_eq!(settings.frame_numbers(), vec![0, 2, 4, 6]);
    assert_eq!(settings.frames(), 4);
    let mut source = Gradient {
        width: settings.width,
        height: settings.height,
    };
    let cancel = AtomicBool::new(false);
    let mut seen = Vec::new();
    let outcome = export(&settings, &mut source, &cancel, &mut |progress| {
        seen.push(progress.current);
    })
    .expect("export");
    assert_eq!(seen, vec![0, 2, 4, 6]);
    assert_eq!(outcome.files.len(), 4);
    let manifest = manifest::read(&outcome.manifest).expect("manifest");
    assert_eq!(manifest.step, 2);
    assert_eq!(manifest.frames, 4);
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn bad_settings_are_refused_before_any_file() {
    let folder = scratch("bad");
    let mut bad = settings(folder.clone());
    bad.end = 2;
    bad.start = 9;
    assert!(bad.validate().is_err());
    let mut bad = settings(folder.clone());
    bad.pattern = "  ".to_string();
    assert!(bad.validate().is_err());
    let mut source = Gradient {
        width: 8,
        height: 8,
    };
    let cancel = AtomicBool::new(false);
    assert!(export(&bad, &mut source, &cancel, &mut |_| {}).is_err());
    assert!(!folder.exists(), "nothing was created");
}

#[test]
fn the_manifest_names_the_isosurface_pass() {
    let folder = std::env::temp_dir().join(format!("openember-iso-{}", std::process::id()));
    let settings = ExportSettings {
        pass: "isosurface".to_string(),
        ..settings(folder.clone())
    };
    let cancel = AtomicBool::new(false);
    let mut source = Gradient {
        width: settings.width,
        height: settings.height,
    };
    let outcome = export(&settings, &mut source, &cancel, &mut |_| {}).expect("export");
    let manifest = manifest::read(&outcome.manifest).expect("manifest");
    assert_eq!(manifest.pass, "isosurface");
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn a_png_sequence_reports_each_frame_for_the_progress_bar() {
    let folder = scratch("progress");
    let settings = ExportSettings {
        end: 2,
        format: Format::Png,
        folder: folder.clone(),
        ..settings(folder.clone())
    };
    let mut source = Gradient {
        width: settings.width,
        height: settings.height,
    };
    let cancel = AtomicBool::new(false);
    let mut seen: Vec<(u32, u32, u32, bool)> = Vec::new();
    let outcome = export(&settings, &mut source, &cancel, &mut |progress| {
        seen.push((
            progress.done,
            progress.total,
            progress.current,
            progress.remaining.is_some(),
        ));
    })
    .expect("export");
    assert_eq!(seen.len(), 3, "one progress event per PNG frame");
    assert_eq!(seen[0], (1, 3, 0, true));
    assert_eq!(seen[1], (2, 3, 1, true));
    assert_eq!(seen[2], (3, 3, 2, true));
    assert_eq!(seen.last().expect("last").0, 3);
    assert_eq!(outcome.files.len(), 3);
    let _ = std::fs::remove_dir_all(folder);
}
