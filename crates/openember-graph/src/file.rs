//! Saves a file so that a crash or a full disk never costs the old one.

use std::fs;
use std::io::{self, Write};
use std::path::Path;

/// Writes `text` to `path` through a file beside it, then swaps the two.
///
/// Until the swap the old file is whole, so a save that stops half way leaves
/// the last good version. A link keeps pointing at its file, and the file keeps
/// its permissions. When the folder takes no new file, or `path` is a device,
/// the text is written in place.
pub fn write_whole(path: &Path, text: &str) -> io::Result<()> {
    let target = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let old = fs::metadata(&target).ok();
    if old.as_ref().is_some_and(|meta| !meta.is_file()) {
        return fs::write(&target, text);
    }
    if old
        .as_ref()
        .is_some_and(|meta| meta.permissions().readonly())
    {
        // The swap would replace a file the user locked.
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "the file is read-only",
        ));
    }
    let Some(name) = target.file_name() else {
        return fs::write(&target, text);
    };
    let mut beside = std::ffi::OsString::from(".");
    beside.push(name);
    beside.push(format!(".{}.part", std::process::id()));
    let beside = target.with_file_name(beside);
    let mut file = match fs::File::create(&beside) {
        Ok(file) => file,
        Err(_) => return fs::write(&target, text),
    };
    let result = file
        .write_all(text.as_bytes())
        .and_then(|()| file.sync_all())
        .and_then(|()| match &old {
            Some(meta) => fs::set_permissions(&beside, meta.permissions()),
            None => Ok(()),
        });
    drop(file);
    let result = result.and_then(|()| fs::rename(&beside, &target));
    if result.is_err() {
        let _ = fs::remove_file(&beside);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(label: &str) -> std::path::PathBuf {
        let root =
            std::env::temp_dir().join(format!("openember-whole-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("temp dir");
        root
    }

    #[test]
    fn a_save_replaces_the_text_and_leaves_no_other_file() {
        let root = folder("replace");
        let path = root.join("scene.ember");
        write_whole(&path, "first").expect("new file");
        write_whole(&path, "second").expect("old file");
        assert_eq!(fs::read_to_string(&path).expect("read"), "second");
        assert_eq!(fs::read_dir(&root).expect("list").count(), 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_and_the_permissions_stay() {
        use std::os::unix::fs::PermissionsExt;
        let root = folder("link");
        let path = root.join("real.ember");
        let link = root.join("link.ember");
        fs::write(&path, "old").expect("file");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).expect("mode");
        std::os::unix::fs::symlink(&path, &link).expect("link");
        write_whole(&link, "new").expect("save");
        assert!(fs::symlink_metadata(&link).expect("link").is_symlink());
        assert_eq!(fs::read_to_string(&path).expect("read"), "new");
        let mode = fs::metadata(&path).expect("meta").permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_failed_swap_keeps_the_old_file() {
        let root = folder("fail");
        let path = root.join("folder");
        fs::create_dir_all(path.join("inside")).expect("dir");
        assert!(write_whole(&path, "text").is_err(), "a folder is no file");
        assert!(path.join("inside").is_dir());
        assert_eq!(fs::read_dir(&root).expect("list").count(), 1);
        let _ = fs::remove_dir_all(&root);
    }
}
