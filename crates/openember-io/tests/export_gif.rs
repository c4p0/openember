//! A looping GIF: header, loop extension, frame count and sidecar.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use openember_io::export::{ExportFailure, ExportSettings, Format, Frame, FrameSource, export};

struct Solids {
    width: u32,
    height: u32,
}

impl FrameSource for Solids {
    fn frame(&mut self, index: u32) -> Result<Frame, ExportFailure> {
        let level = (index * 40) as u8;
        let mut rgba8 = vec![0u8; self.width as usize * self.height as usize * 4];
        for chunk in rgba8.chunks_mut(4) {
            chunk[0] = level;
            chunk[1] = 60;
            chunk[2] = 200 - level;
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

fn settings(folder: &Path) -> ExportSettings {
    ExportSettings {
        name: "loop".to_string(),
        start: 1,
        end: 4,
        step: 1,
        width: 8,
        height: 8,
        fps: 30,
        format: Format::Gif,
        pattern: "{name}.{ext}".to_string(),
        folder: folder.to_path_buf(),
        ..Default::default()
    }
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("openember-gif-{}-{}", name, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

#[test]
fn a_gif_has_a_header_a_loop_flag_and_the_right_frame_count() {
    let folder = temp_dir("header");
    let settings = settings(&folder);
    let mut source = Solids {
        width: 8,
        height: 8,
    };
    let outcome =
        export(&settings, &mut source, &AtomicBool::new(false), &mut |_| {}).expect("export");

    let gif_path = folder.join("loop").join("loop.gif");
    assert!(gif_path.exists(), "the gif is written");
    let bytes = std::fs::read(&gif_path).expect("read gif");
    assert_eq!(&bytes[..6], b"GIF89a", "GIF89a header");
    assert_eq!(u16::from_le_bytes([bytes[6], bytes[7]]), 8, "logical width");
    assert_eq!(
        u16::from_le_bytes([bytes[8], bytes[9]]),
        8,
        "logical height"
    );

    let netscape = bytes
        .windows(11)
        .position(|window| window == b"NETSCAPE2.0")
        .expect("Netscape loop extension");
    let loop_count = u16::from_le_bytes([bytes[netscape + 14], bytes[netscape + 15]]);
    assert_eq!(loop_count, 0, "loops forever");

    let file = std::fs::File::open(&gif_path).expect("open");
    let mut decoder = gif::DecodeOptions::new();
    decoder.set_color_output(gif::ColorOutput::RGBA);
    let mut decoder = decoder.read_info(file).expect("decode");
    let mut frames = 0;
    while decoder.read_next_frame().expect("frame").is_some() {
        frames += 1;
    }
    assert_eq!(frames, 4, "four frames from start 1 to end 4");

    assert_eq!(outcome.files.len(), 2, "the gif and its sidecar");
    let sidecar: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(folder.join("loop").join("loop.json")).unwrap(),
    )
    .expect("sidecar json");
    assert_eq!(sidecar["frames"], 4);
    assert_eq!(sidecar["fps"], 30);
    assert_eq!(sidecar["loop_count"], 0);
    assert_eq!(sidecar["checksums"].as_array().unwrap().len(), 4);

    let manifest = openember_io::export::manifest::read(&outcome.manifest).expect("manifest");
    assert_eq!(manifest.format, "gif");
    assert_eq!(manifest.file_count, 2);
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn the_palette_is_256_colours_and_a_grey_stays_grey() {
    let palette = openember_io::export::gif::palette();
    assert_eq!(palette.len(), 256 * 3, "256 colours");
    let grey = openember_io::export::gif::index_of(128, 128, 128);
    assert!(grey >= 216, "a grey uses the ramp, not the cube");
}

#[test]
fn an_mp4_without_ffmpeg_reports_one_plain_error_and_writes_nothing() {
    let folder = temp_dir("mp4");
    let mut settings = settings(&folder);
    settings.format = Format::Mp4;
    std::fs::create_dir_all(folder.join("loop")).expect("run folder");
    let pixels = vec![0u8; 8 * 8 * 4];
    let result = openember_io::export::mp4::write(&settings, &[pixels], &folder.join("loop"));
    if openember_io::export::mp4::available() {
        assert!(result.is_ok(), "ffmpeg is present, so a file is written");
    } else {
        let error = result.expect_err("no ffmpeg means a clear error");
        assert_eq!(error.to_string(), openember_io::export::mp4::MISSING);
        assert_eq!(
            error.to_string(),
            "mp4 export needs ffmpeg; install it and try again"
        );
        assert!(
            std::fs::read_dir(folder.join("loop"))
                .expect("folder")
                .next()
                .is_none(),
            "no file is left behind"
        );
    }
    let _ = std::fs::remove_dir_all(&folder);
}
