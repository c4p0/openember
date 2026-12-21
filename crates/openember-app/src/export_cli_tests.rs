//! Tests of the export flags, through the real exporter and a fake source.

use super::*;
use openember_io::export::{ExportSettings, Format, Frame, FrameSource, Progress, export};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

struct Fake {
    width: u32,
    height: u32,
}

impl FrameSource for Fake {
    fn frame(&mut self, _index: u32) -> Result<Frame, openember_io::export::ExportFailure> {
        let pixels = (self.width * self.height * 4) as usize;
        Ok(Frame {
            width: self.width,
            height: self.height,
            rgba8: vec![200; pixels],
            ..Default::default()
        })
    }
}

fn request(kind: &str, flags: &[&str], folder: &std::path::Path) -> Request {
    let mut request = Request::defaults(kind).expect("a format");
    request.settings.folder = folder.to_path_buf();
    let args: Vec<String> = flags.iter().map(|flag| flag.to_string()).collect();
    apply_flags(&mut request, &args).expect("flags");
    request
}

fn run(settings: &ExportSettings) -> Vec<String> {
    let cancel = AtomicBool::new(false);
    let mut source = Fake {
        width: settings.width,
        height: settings.height,
    };
    let outcome = export(settings, &mut source, &cancel, &mut |_: Progress| {}).expect("run");
    let mut names: Vec<String> = outcome
        .files
        .iter()
        .filter_map(|path| path.file_name())
        .map(|name| name.to_string_lossy().to_string())
        .collect();
    names.sort();
    names
}

#[test]
fn a_sequence_writes_one_file_per_frame() {
    let root = std::env::temp_dir().join(format!("openember-cli-seq-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let request = request(
        "sequence",
        &[
            "--start",
            "1",
            "--end",
            "4",
            "--pattern",
            "shot_{frame:04}.png",
        ],
        &root,
    );
    assert_eq!(request.settings.format, Format::Png);
    let names = run(&request.settings);
    assert_eq!(
        names,
        vec![
            "shot_0001.png".to_string(),
            "shot_0002.png".into(),
            "shot_0003.png".into(),
            "shot_0004.png".into(),
        ]
    );
    let folder = request.settings.run_folder();
    assert_eq!(std::fs::read_dir(&folder).expect("folder").count(), 5);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_flipbook_writes_one_atlas_a_sidecar_and_a_manifest() {
    let root = std::env::temp_dir().join(format!("openember-cli-flip-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let request = request(
        "flipbook",
        &[
            "--start",
            "1",
            "--end",
            "4",
            "--columns",
            "2",
            "--rows",
            "2",
        ],
        &root,
    );
    assert_eq!(request.settings.format, Format::Flipbook);
    assert_eq!(request.settings.frames(), 4);
    let names = run(&request.settings);
    assert_eq!(
        names,
        vec![
            "plume_4x4_0001.json".to_string(),
            "plume_4x4_0001.png".into(),
        ],
        "one atlas and one sidecar"
    );
    let folder = request.settings.run_folder();
    assert!(folder.join("manifest.json").is_file());
    assert_eq!(std::fs::read_dir(&folder).expect("folder").count(), 3);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_short_flipbook_keeps_the_grid_and_says_the_count() {
    let root = std::env::temp_dir().join(format!("openember-cli-grid-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let request = request(
        "flipbook",
        &[
            "--start",
            "1",
            "--end",
            "3",
            "--columns",
            "2",
            "--rows",
            "2",
            "--size",
            "4x2",
        ],
        &root,
    );
    let names = run(&request.settings);
    assert_eq!(names.len(), 2);
    let folder = request.settings.run_folder();
    let bytes = std::fs::read(folder.join("plume_4x4_0001.png")).expect("atlas");
    let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    assert_eq!((width, height), (8, 4), "two cells across, two down");
    let sidecar = std::fs::read_to_string(folder.join("plume_4x4_0001.json")).expect("json");
    let packed: String = sidecar.chars().filter(|c| !c.is_whitespace()).collect();
    assert!(packed.contains("\"count\":3"), "{packed}");
    assert!(packed.contains("\"columns\":2"), "{packed}");
    assert!(packed.contains("\"rows\":2"), "{packed}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn an_out_path_is_used_exactly() {
    let mut request = Request::defaults("sequence").expect("a format");
    let args = vec![
        "--out".to_string(),
        "/tmp/openember-out/seq".to_string(),
        "--end".to_string(),
        "2".to_string(),
    ];
    apply_flags(&mut request, &args).expect("flags");
    assert_eq!(request.settings.folder, PathBuf::from("/tmp/openember-out"));
    assert_eq!(
        request.settings.run_folder(),
        PathBuf::from("/tmp/openember-out/seq")
    );

    let mut flip = Request::defaults("flipbook").expect("a format");
    let args = vec![
        "--out".to_string(),
        "/tmp/openember-out/atlas.png".to_string(),
    ];
    apply_flags(&mut flip, &args).expect("flags");
    assert_eq!(flip.settings.pattern, "{name}.{ext}");
    assert_eq!(flip.settings.folder, PathBuf::from("/tmp/openember-out"));
    assert_eq!(
        flip.settings.run_folder(),
        PathBuf::from("/tmp/openember-out/atlas")
    );
    assert_eq!(flip.settings.name, "atlas");
}

#[test]
fn a_bad_number_names_the_flag() {
    let mut request = Request::defaults("sequence").expect("a format");
    let args = vec!["--columns".to_string(), "four".to_string()];
    let error = apply_flags(&mut request, &args).expect_err("an error");
    assert!(error.contains("--columns"), "{error}");
}

#[test]
fn a_project_flag_loads_the_ember_document_and_keeps_the_run_flags() {
    let project = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/samples/campfire-night.ember");
    let mut request = Request::defaults("mp4").expect("a format");
    let args = vec![
        "--project".to_string(),
        project.display().to_string(),
        "--out".to_string(),
        "/tmp/openember-out/launch-clip.mp4".to_string(),
        "--start".to_string(),
        "0".to_string(),
        "--end".to_string(),
        "599".to_string(),
        "--fps".to_string(),
        "60".to_string(),
        "--size".to_string(),
        "1920x1080".to_string(),
    ];
    apply_flags(&mut request, &args).expect("flags");
    assert_eq!(request.document.name, "campfire-night");
    assert_eq!(request.settings.format, Format::Mp4);
    assert_eq!(request.settings.frames(), 600);
    assert_eq!(request.settings.fps, 60);
    assert_eq!(
        (request.settings.width, request.settings.height),
        (1920, 1080)
    );
    assert_eq!(request.settings.name, "launch-clip");
    assert_eq!(
        request.settings.run_folder(),
        std::path::Path::new("/tmp/openember-out/launch-clip")
    );
    let bad = Request::defaults("mp4").expect("a format");
    let mut bad = bad;
    assert!(
        apply_flags(
            &mut bad,
            &[
                "--project".to_string(),
                "/tmp/does-not-exist.ember".to_string()
            ]
        )
        .is_err()
    );
}

#[test]
fn an_mp4_without_ffmpeg_prints_one_plain_error() {
    let request = crate::export_run::Request::defaults("mp4").expect("mp4 defaults");
    let folder = std::env::temp_dir().join(format!("openember-mp4-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("temp dir");
    let mut request = request;
    request.settings.folder = folder.clone();
    let result = request.run();
    if openember_io::export::mp4::available() {
        assert!(result.is_ok(), "ffmpeg is present here");
    } else {
        let error = result.expect_err("no ffmpeg means a clear error");
        assert_eq!(error, openember_io::export::mp4::MISSING);
        assert_eq!(error, "mp4 export needs ffmpeg; install it and try again");
        let left: Vec<_> = std::fs::read_dir(&folder).expect("dir").collect();
        assert!(left.is_empty(), "no folder and no empty file is written");
    }
    let _ = std::fs::remove_dir_all(&folder);
}
