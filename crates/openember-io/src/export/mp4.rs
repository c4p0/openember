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
    available_with_path(std::env::var_os("PATH").as_deref())
}

/// Checks a chosen `PATH`, so a test can prove the missing case without
/// changing the process environment.
pub(crate) fn available_with_path(path: Option<&std::ffi::OsStr>) -> bool {
    let mut command = Command::new("ffmpeg");
    command
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(path) = path {
        command.env("PATH", path);
    }
    command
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
    write_program("ffmpeg", settings, frames, folder)
}

/// Writes the file through a chosen `ffmpeg` program name or path. The tests
/// use a small stand-in script, so the frame pipe and output naming are
/// checked on a machine without a real `ffmpeg`.
pub(crate) fn write_program(
    program: &str,
    settings: &ExportSettings,
    frames: &[Vec<u8>],
    folder: &Path,
) -> Result<PathBuf, ExportFailure> {
    if frames.is_empty() {
        return Err(ExportFailure::Settings(
            "an MP4 needs at least one frame".to_string(),
        ));
    }
    std::fs::create_dir_all(folder).map_err(|source| ExportFailure::Write {
        path: folder.to_path_buf(),
        source,
    })?;
    let first = settings.start;
    let path = folder.join(naming::file_name(
        &settings.pattern,
        &settings.name,
        first,
        "mp4",
    ));
    let size = format!("{}x{}", settings.width, settings.height);
    let mut child = Command::new(program)
        .args(["-loglevel", "error", "-nostats"])
        .args(["-y", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", &size])
        .args([
            "-r",
            &settings.fps.max(1).to_string(),
            "-i",
            "-",
            "-c:v",
            "libx264",
            // 4:2:0 video needs even sides, so an odd frame gets one more line.
            "-vf",
            "pad=ceil(iw/2)*2:ceil(ih/2)*2",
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
    // The messages are read while the frames are written: a full message pipe
    // would stop ffmpeg, and then this loop with it.
    let (written, output) = std::thread::scope(|scope| {
        let writer = scope.spawn(move || {
            use std::io::Write;
            frames.iter().try_for_each(|frame| stdin.write_all(frame))
        });
        let output = child.wait_with_output();
        (writer.join(), output)
    });
    let output =
        output.map_err(|error| ExportFailure::Settings(format!("ffmpeg failed: {error}")))?;
    if !output.status.success() {
        let text = String::from_utf8_lossy(&output.stderr);
        let line = text.lines().last().unwrap_or("no output").to_string();
        return Err(ExportFailure::Settings(format!("ffmpeg failed: {line}")));
    }
    match written {
        Ok(Ok(())) => {}
        Ok(Err(error)) => {
            return Err(ExportFailure::Settings(format!(
                "ffmpeg stopped reading: {error}"
            )));
        }
        Err(_) => {
            return Err(ExportFailure::Settings(
                "the ffmpeg writer stopped".to_string(),
            ));
        }
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_path_has_no_ffmpeg_and_the_message_is_one_line() {
        let empty =
            std::env::temp_dir().join(format!("openember-no-ffmpeg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&empty);
        std::fs::create_dir_all(&empty).expect("temp dir");
        assert!(!available_with_path(Some(empty.as_os_str())));
        assert_eq!(MISSING, "mp4 export needs ffmpeg; install it and try again");
        assert!(!MISSING.contains('\n'));
        let _ = std::fs::remove_dir_all(&empty);
    }

    #[cfg(unix)]
    #[test]
    fn a_stand_in_ffmpeg_receives_the_frames_and_names_one_file() {
        use std::os::unix::fs::PermissionsExt;
        let root =
            std::env::temp_dir().join(format!("openember-fake-ffmpeg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("temp dir");
        let script = root.join("ffmpeg");
        std::fs::write(
            &script,
            "#!/bin/sh\nout=\"\"\nfor arg in \"$@\"; do out=\"$arg\"; done\ncat > /dev/null\nprintf 'fake-mp4' > \"$out\"\nexit 0\n",
        )
        .expect("script");
        let mut permissions = std::fs::metadata(&script).expect("meta").permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(&script, permissions).expect("chmod");
        let settings = ExportSettings {
            name: "clip".to_string(),
            width: 2,
            height: 2,
            fps: 60,
            pattern: "{name}.{ext}".to_string(),
            ..ExportSettings::default()
        };
        let frames = vec![vec![128u8; 2 * 2 * 4], vec![64u8; 2 * 2 * 4]];
        let path = write_program(
            script.to_str().expect("utf8"),
            &settings,
            &frames,
            &root.join("clip"),
        )
        .expect("stand-in ffmpeg");
        assert_eq!(path.file_name().unwrap(), "clip.mp4");
        assert_eq!(std::fs::read(&path).expect("output"), b"fake-mp4");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn a_program_that_fills_its_message_pipe_does_not_stop_the_run() {
        use std::os::unix::fs::PermissionsExt;
        let root =
            std::env::temp_dir().join(format!("openember-loud-ffmpeg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("temp dir");
        let script = root.join("ffmpeg");
        // More messages than a pipe holds, before the first frame is read.
        std::fs::write(
            &script,
            "#!/bin/sh\nhead -c 300000 /dev/zero | tr '\\0' 'x' >&2\ncat > /dev/null\necho >&2\necho 'the reason' >&2\nexit 1\n",
        )
        .expect("script");
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).expect("chmod");
        let settings = ExportSettings {
            width: 256,
            height: 256,
            ..ExportSettings::default()
        };
        let frames = vec![vec![0u8; 256 * 256 * 4]; 2];
        let (sender, receiver) = std::sync::mpsc::channel();
        let folder = root.join("clip");
        std::thread::spawn(move || {
            let result = write_program(script.to_str().expect("utf8"), &settings, &frames, &folder);
            let _ = sender.send(result.map_err(|error| error.to_string()));
        });
        let result = receiver
            .recv_timeout(std::time::Duration::from_secs(20))
            .expect("the run stopped on a full message pipe");
        let error = result.expect_err("the program failed");
        assert!(error.contains("the reason"), "{error}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
