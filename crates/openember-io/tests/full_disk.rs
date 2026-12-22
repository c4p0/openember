//! A write that does not reach the disk is an error, not a short file.
#![cfg(target_os = "linux")]

use std::path::Path;

/// `/dev/full` takes a file open and refuses every byte, like a full disk.
#[test]
fn a_png_on_a_full_disk_is_an_error() {
    let full = Path::new("/dev/full");
    if !full.exists() {
        return;
    }
    let error = openember_io::write_rgba_png(full, 2, 2, &[0; 16]).expect_err("nothing was saved");
    println!("{error}");
}
