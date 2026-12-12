//! MP4 through `ffmpeg`, and the honest error when it is missing.
//!
//! The frames go to `ffmpeg`'s standard input as raw RGBA, so no temporary
//! image files are written. When `ffmpeg` is not on the `PATH` the run stops
//! with one plain message and writes nothing.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::{ExportFailure, ExportSettings, naming};

/// The message printed when `ffmpeg` is missing. It is one line, on purpose.
pub const MISSING: &str = "mp4 export needs ffmpeg; install it and try again";

/// True when `ffmpeg` can be started from the `PATH`.
pub fn available() -> bool {
    Command::new("ffmpeg")
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

/// Writes one H.264 file from every frame. Returns the file path.
pub fn write(
    settings: &ExportSettings,
    frames: &[Vec<u8>],
    folder: &Path,
) -> Result<PathBuf, ExportFailure> {
    if !available() {
        return Err(ExportFailure::Missing(MISSING.to_string()));
    }
    if frames.is_empty() {
        return Err(ExportFailure::Settings(
            "an MP4 needs at least one frame".to_string(),
        ));
    }
    let first = settings.start;
    let path = folder.join(naming::file_name(
        &settings.pattern,
        &settings.name,
        first,
        "mp4",
    ));
    let size = format!("{}x{}", settings.width, settings.height);
    let mut child = Command::new("ffmpeg")
        .args(["-y", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", &size])
        .args([
            "-r",
            &settings.fps.max(1).to_string(),
            "-i",
            "-",
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
        ])
        .arg(&path)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| ExportFailure::Settings(format!("cannot start ffmpeg: {error}")))?;

    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| ExportFailure::Settings("ffmpeg took no input".to_string()))?;
    for frame in frames {
        use std::io::Write;
        stdin
            .write_all(frame)
            .map_err(|error| ExportFailure::Settings(format!("ffmpeg stopped reading: {error}")))?;
    }
    drop(stdin);
    let output = child
        .wait_with_output()
        .map_err(|error| ExportFailure::Settings(format!("ffmpeg failed: {error}")))?;
    if !output.status.success() {
        let text = String::from_utf8_lossy(&output.stderr);
        let line = text.lines().last().unwrap_or("no output").to_string();
        return Err(ExportFailure::Settings(format!("ffmpeg failed: {line}")));
    }
    Ok(path)
}
