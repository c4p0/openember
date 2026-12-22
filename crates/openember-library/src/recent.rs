//! The recent store: the projects and presets the Project manager lists.
//!
//! It lives in its own small file beside the settings file, so a project that
//! is opened often never fills the settings file and a broken store never stops
//! the app. An entry keeps the path, the title, what kind of file it is, its
//! size in bytes and when it was last opened.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::settings::data_folder;

/// How many recent items are kept.
pub const RECENTS_LIMIT: usize = 12;

/// One recently opened project or preset.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecentItem {
    /// File on disk.
    pub path: PathBuf,
    /// Title shown on the card.
    pub title: String,
    /// `project` or `preset`.
    pub kind: String,
    /// Size of the file when it was opened, in bytes.
    pub size_bytes: u64,
    /// Seconds since the epoch.
    pub opened_at: u64,
}

impl RecentItem {
    /// True when the file is not on disk any more.
    pub fn is_missing(&self) -> bool {
        !self.path.exists()
    }

    /// The size as one short line: `820 B`, `1.2 MB`.
    pub fn size_text(&self) -> String {
        size_text(self.size_bytes)
    }

    /// When it was opened, in words.
    pub fn opened_text(&self) -> String {
        opened_text(self.opened_at)
    }
}

/// The recent list, newest first.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Recents {
    /// Newest first.
    pub items: Vec<RecentItem>,
}

/// The recent store file, beside the settings file.
pub fn recents_path() -> PathBuf {
    data_folder().join("recents.json")
}

impl Recents {
    /// Reads the store, or gives an empty list when it is missing or broken.
    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Writes the store, making its folder first.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|error| error.to_string())?;
        openember_graph::file::write_whole(path, &text).map_err(|error| error.to_string())
    }

    /// Puts one open at the top, without a repeat, and keeps the last
    /// [`RECENTS_LIMIT`]. The size is read from disk when the file is there.
    pub fn touch(&mut self, path: &Path, title: &str, kind: &str) {
        self.items.retain(|entry| entry.path != path);
        let size_bytes = fs::metadata(path).map(|meta| meta.len()).unwrap_or(0);
        self.items.insert(
            0,
            RecentItem {
                path: path.to_path_buf(),
                title: title.to_string(),
                kind: kind.to_string(),
                size_bytes,
                opened_at: now_seconds(),
            },
        );
        self.items.truncate(RECENTS_LIMIT);
    }

    /// Takes one entry out. True when it was there.
    pub fn remove(&mut self, path: &Path) -> bool {
        let before = self.items.len();
        self.items.retain(|entry| entry.path != path);
        self.items.len() != before
    }

    /// True when the entry at `index` points at a file that is gone.
    pub fn is_missing(&self, index: usize) -> bool {
        self.items
            .get(index)
            .map(RecentItem::is_missing)
            .unwrap_or(false)
    }

    /// When the entry at `index` was opened, in words.
    pub fn opened_text(&self, index: usize) -> String {
        self.items
            .get(index)
            .map(RecentItem::opened_text)
            .unwrap_or_default()
    }

    /// The entries of one kind, newest first.
    pub fn of_kind(&self, kind: &str) -> Vec<&RecentItem> {
        self.items
            .iter()
            .filter(|entry| entry.kind == kind)
            .collect()
    }
}

/// Seconds since the epoch, or zero when the clock is before it.
fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|span| span.as_secs())
        .unwrap_or(0)
}

/// A size in short words: `820 B`, `1.2 MB`.
pub fn size_text(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let kilo = bytes as f64 / 1024.0;
    if kilo < 1024.0 {
        return format!("{kilo:.1} kB");
    }
    let mega = kilo / 1024.0;
    if mega < 1024.0 {
        return format!("{mega:.1} MB");
    }
    format!("{:.2} GB", mega / 1024.0)
}

/// When a moment was, in words: `just now`, `4 min ago`, `2 h ago`, `3 d ago`,
/// then the date.
pub fn opened_text(opened_at: u64) -> String {
    let now = now_seconds();
    let ago = now.saturating_sub(opened_at);
    match ago {
        0..=59 => "just now".to_string(),
        60..=3599 => format!("{} min ago", ago / 60),
        3600..=86_399 => format!("{} h ago", ago / 3600),
        86_400..=2_591_999 => format!("{} d ago", ago / 86_400),
        _ => date_text(opened_at),
    }
}

/// The day of a moment as `YYYY-MM-DD`, from the seconds since the epoch.
fn date_text(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64;
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

/// The calendar day of a count of days since 1970-01-01.
///
/// This is the usual civil-from-days arithmetic, so a date needs no calendar
/// crate.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = if m <= 2 { y + 1 } else { y };
    (year, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of its own for one test, so two tests never share a file.
    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("openember-recents-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("a folder");
        dir
    }

    #[test]
    fn a_touched_file_goes_to_the_front_when_it_is_touched_again() {
        let dir = temp_dir("touch");
        let first = dir.join("first.ember");
        let second = dir.join("second.ember");
        fs::write(&first, b"one").expect("write");
        fs::write(&second, b"two two").expect("write");
        let mut recents = Recents::default();
        recents.touch(&first, "first", "project");
        recents.touch(&second, "second", "project");
        assert_eq!(recents.items[0].title, "second", "newest first");
        recents.touch(&first, "first", "project");
        assert_eq!(recents.items.len(), 2, "no repeat");
        assert_eq!(recents.items[0].title, "first");
        assert_eq!(recents.items[0].size_bytes, 3, "the size comes from disk");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn the_list_stops_at_the_limit() {
        let dir = temp_dir("limit");
        let mut recents = Recents::default();
        for index in 0..(RECENTS_LIMIT + 4) {
            let path = dir.join(format!("scene-{index}.ember"));
            fs::write(&path, b"x").expect("write");
            recents.touch(&path, &format!("scene {index}"), "project");
        }
        assert_eq!(recents.items.len(), RECENTS_LIMIT);
        assert_eq!(
            recents.items[0].title,
            format!("scene {}", RECENTS_LIMIT + 3),
            "the newest is kept"
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_path_that_is_gone_is_marked_and_can_be_removed() {
        let dir = temp_dir("missing");
        let path = dir.join("gone.ember");
        fs::write(&path, b"x").expect("write");
        let mut recents = Recents::default();
        recents.touch(&path, "gone", "project");
        assert!(!recents.is_missing(0), "the file is there");
        fs::remove_file(&path).expect("delete");
        assert!(recents.is_missing(0), "the file is gone");
        assert!(recents.remove(&path));
        assert!(recents.items.is_empty());
        assert!(!recents.remove(&path), "there is nothing left to remove");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn the_store_round_trips_through_its_file() {
        let dir = temp_dir("store");
        let path = dir.join("recents.json");
        let scene = dir.join("fire.ember");
        fs::write(&scene, b"{}").expect("write");
        let mut recents = Recents::default();
        recents.touch(&scene, "fire", "project");
        recents.save(&path).expect("save");
        let back = Recents::load(&path);
        assert_eq!(back, recents);
        assert_eq!(back.of_kind("project").len(), 1);
        assert!(back.of_kind("preset").is_empty());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_missing_store_reads_as_an_empty_list() {
        let recents = Recents::load(Path::new("/no/such/folder/recents.json"));
        assert!(recents.items.is_empty());
    }

    #[test]
    fn the_time_reads_in_words() {
        let now = now_seconds();
        assert_eq!(opened_text(now), "just now");
        assert_eq!(opened_text(now.saturating_sub(240)), "4 min ago");
        assert_eq!(opened_text(now.saturating_sub(7200)), "2 h ago");
        assert_eq!(opened_text(now.saturating_sub(3 * 86_400)), "3 d ago");
        let mut recents = Recents::default();
        recents.touch(Path::new("/tmp/does-not-matter.ember"), "t", "project");
        assert_eq!(recents.opened_text(0), "just now");
        assert_eq!(recents.opened_text(7), "");
        // 2000-01-01 is 10957 days after the epoch.
        assert_eq!(date_text(10_957 * 86_400), "2000-01-01");
    }

    #[test]
    fn a_size_reads_in_short_words() {
        assert_eq!(size_text(820), "820 B");
        assert_eq!(size_text(1024), "1.0 kB");
        assert_eq!(size_text(1_310_720), "1.2 MB");
        assert_eq!(size_text(2_147_483_648), "2.00 GB");
    }
}
