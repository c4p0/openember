//! File names from a pattern with tokens.

/// Pattern used when the caller gives none.
pub const DEFAULT_PATTERN: &str = "{name}_{frame:04}.{ext}";

/// Builds one file name.
///
/// Known tokens are `{name}`, `{frame}`, `{frame:04}` (the width after the
/// colon pads with zeros) and `{ext}`. Every other character is copied as it is,
/// so a pattern without a frame token writes the same file again for each frame.
pub fn file_name(pattern: &str, name: &str, frame: u32, ext: &str) -> String {
    let mut out = String::with_capacity(pattern.len() + 16);
    let mut rest = pattern;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let after = &rest[start..];
        let Some(end) = after.find('}') else {
            // An unclosed brace is literal text.
            out.push_str(after);
            return finish(out, ext);
        };
        let token = &after[1..end];
        match token {
            "name" => out.push_str(name),
            "frame" => out.push_str(&frame.to_string()),
            "ext" => out.push_str(ext),
            _ => match token.strip_prefix("frame:") {
                Some(width) => match width.parse::<usize>() {
                    Ok(width) => out.push_str(&padded(frame, width)),
                    Err(_) => out.push_str(&after[..end + 1]),
                },
                None => out.push_str(&after[..end + 1]),
            },
        }
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    finish(out, ext)
}

/// Widest zero padding of a frame number. A longer one is no file name, and the
/// formatter panics above 65535.
const MAX_PADDING: usize = 32;

/// A frame number with zeros in front, up to `width` digits.
pub fn padded(frame: u32, width: usize) -> String {
    let width = width.min(MAX_PADDING);
    format!("{frame:0width$}")
}

/// True when `name` joined to a folder stays in that folder: it has no root and
/// no `..` in it. A sub-folder is fine.
pub fn stays_inside(name: &str) -> bool {
    use std::path::{Component, Path};
    let mut parts = Path::new(name).components().peekable();
    parts.peek().is_some()
        && parts.all(|part| matches!(part, Component::Normal(_) | Component::CurDir))
}

/// Appends the extension when the pattern has no `{ext}` token.
fn finish(mut out: String, ext: &str) -> String {
    if !ext.is_empty() && !out.ends_with(&format!(".{ext}")) {
        out.push('.');
        out.push_str(ext);
    }
    out
}

/// The same name with another extension, for the flipbook sidecar.
pub fn with_extension(name: &str, ext: &str) -> String {
    match name.rsplit_once('.') {
        Some((stem, _)) => format!("{stem}.{ext}"),
        None => format!("{name}.{ext}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_padding_is_cut_and_never_a_panic() {
        let name = file_name("a_{frame:0100000}.{ext}", "x", 7, "png");
        assert_eq!(name.len(), "a_.png".len() + MAX_PADDING);
        assert_eq!(padded(7, 4), "0007");
    }

    #[test]
    fn only_a_name_below_the_folder_stays_inside() {
        for name in ["a.png", "sub/a.png", "./a.png", "a..b.png"] {
            assert!(stays_inside(name), "{name}");
        }
        for name in ["", "..", "../a.png", "sub/../../a.png", "/tmp/a.png"] {
            assert!(!stays_inside(name), "{name}");
        }
    }
}
