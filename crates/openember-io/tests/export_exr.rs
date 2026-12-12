//! The float EXR writer round-trips and stays linear.

use std::path::PathBuf;

use openember_io::export::exr;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("openember-export-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn a_written_exr_reads_back_with_the_same_floats() {
    let folder = scratch("exr");
    let path = folder.join("frame_0000.exr");
    let (width, height) = (8u32, 4u32);
    let mut rgba = vec![0.0f32; width as usize * height as usize * 4];
    for (index, value) in rgba.iter_mut().enumerate() {
        // Values above one and small values stay exact: no tone map, no clamp.
        *value = match index % 4 {
            0 => index as f32 * 0.031_25,
            1 => index as f32 * 2.0,
            2 => 0.0,
            _ => 1.0,
        };
    }
    exr::write_exr_rgba(&path, width, height, &rgba).expect("write exr");
    let size = std::fs::metadata(&path).expect("file").len();
    assert!(size > 100, "the file has a header and scanlines");

    let (read_width, read_height, values) = exr::read_exr_rgba(&path).expect("read exr");
    assert_eq!((read_width, read_height), (width, height));
    assert_eq!(values.len(), rgba.len());
    for (index, (left, right)) in rgba.iter().zip(values.iter()).enumerate() {
        assert!(
            (left - right).abs() < 1.0e-6,
            "float {index} came back as {right}, expected {left}"
        );
    }
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn the_header_is_a_single_part_scanline_image() {
    let folder = scratch("exr-header");
    let path = folder.join("tiny.exr");
    exr::write_exr_rgba(&path, 2, 2, &[0.5; 16]).expect("write");
    let bytes = std::fs::read(&path).expect("read");
    assert_eq!(&bytes[0..4], &[0x76, 0x2f, 0x31, 0x01], "magic");
    assert_eq!(&bytes[4..8], &[0x02, 0x00, 0x00, 0x00], "version 2");
    let magic_at = bytes
        .windows(4)
        .position(|window| window == b"chli")
        .expect("a chlist attribute");
    assert!(magic_at > 8);
    assert!(bytes.windows(4).any(|window| window == b"box2"));
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn a_wrong_buffer_is_refused() {
    let folder = scratch("exr-bad");
    let path = folder.join("bad.exr");
    assert!(exr::write_exr_rgba(&path, 4, 4, &[0.0; 8]).is_err());
    assert!(!path.exists());
}
