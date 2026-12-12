//! Names the cache file of a thumbnail, and renders one still on its own.

use std::path::PathBuf;

use openember_graph::document::Document;

use crate::thumb_batch::ThumbnailRenderer;

/// Frames after the timeline start that the still is taken on.
pub const THUMB_OFFSET: u32 = 5;

/// A key for the thumbnail cache: FNV-1a 64 over the scene JSON.
///
/// Any change to the scene, a parameter, a node or a key, gives a new key, so
/// a stale picture is never shown.
pub fn thumbnail_key(document: &Document) -> String {
    let text = document.to_json().unwrap_or_default();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// The cache folder: `$XDG_CACHE_HOME/openember/thumbs` or `~/.cache/...`.
pub fn cache_folder() -> PathBuf {
    if let Some(dir) = std::env::var_os("XDG_CACHE_HOME") {
        return PathBuf::from(dir).join("openember/thumbs");
    }
    let home = std::env::var_os("HOME").unwrap_or_default();
    PathBuf::from(home).join(".cache/openember/thumbs")
}

/// The cache file for a key.
pub fn thumbnail_path(key: &str) -> PathBuf {
    cache_folder().join(format!("{key}.png"))
}

/// Renders one preset at `width` wide, 16:9, at the timeline start plus
/// [`THUMB_OFFSET`], and returns RGBA8 pixels.
///
/// This makes its own device. For more than one scene use
/// [`crate::thumb_batch::render_thumbnails`], which shares one.
pub fn render_thumbnail(document: &Document, width: u32) -> Result<Vec<u8>, String> {
    ThumbnailRenderer::new()?.render(document, width)
}
