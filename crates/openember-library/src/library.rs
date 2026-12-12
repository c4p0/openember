//! The library: the shipped catalogue plus the preset folder.

use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use openember_graph::document::Document;
use openember_graph::presets;

use crate::meta::{Filter, PresetInfo};
use crate::save::duplicate_title;
use crate::search::{matches, sort};
use crate::settings::Settings;

/// The shipped catalogue plus the preset folder.
#[derive(Clone, Debug, Default)]
pub struct Library {
    /// Every preset, in no particular order.
    pub presets: Vec<PresetInfo>,
    /// The folder user presets are read from.
    pub folder: PathBuf,
}

impl Library {
    /// Reads the catalogue and every `.oeg` file in `folder`.
    pub fn load(folder: &Path, settings: &Settings) -> Self {
        let mut presets: Vec<PresetInfo> = presets::catalogue()
            .iter()
            .map(|meta| PresetInfo {
                id: meta.name.to_string(),
                title: meta.title.to_string(),
                description: meta.description.to_string(),
                tags: meta.tags.iter().map(|tag| tag.to_string()).collect(),
                resolution: meta.resolution,
                frames: meta.frames,
                builtin: true,
                path: None,
                favourite: settings.is_favourite(meta.name),
                uses: settings.uses_of(meta.name),
                modified: 0,
            })
            .collect();
        presets.extend(read_folder(folder, settings));
        Self {
            presets,
            folder: folder.to_path_buf(),
        }
    }

    /// The presets that pass the filter, in the chosen order.
    pub fn filtered(&self, filter: &Filter) -> Vec<PresetInfo> {
        let mut list: Vec<PresetInfo> = self
            .presets
            .iter()
            .filter(|preset| matches(preset, filter))
            .cloned()
            .collect();
        sort(&mut list, filter.sort);
        list
    }

    /// The document of one preset.
    pub fn document(&self, id: &str) -> Result<Document, String> {
        let saved = self
            .presets
            .iter()
            .find(|preset| preset.id == id)
            .and_then(|preset| preset.path.clone());
        if let Some(path) = saved {
            let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
            return Document::parse_json(&text).map_err(|error| error.to_string());
        }
        presets::graph_preset(id).ok_or_else(|| format!("unknown preset {id}"))
    }

    /// Every tag in the library, sorted, without repeats.
    pub fn all_tags(&self) -> Vec<String> {
        let mut tags: Vec<String> = self
            .presets
            .iter()
            .flat_map(|preset| preset.tags.iter().cloned())
            .collect();
        tags.sort();
        tags.dedup();
        tags
    }

    /// Every solver size in the library, sorted.
    pub fn all_sizes(&self) -> Vec<u32> {
        let mut sizes: Vec<u32> = self
            .presets
            .iter()
            .map(|preset| preset.resolution)
            .collect();
        sizes.sort_unstable();
        sizes.dedup();
        sizes
    }

    /// A title that no preset uses yet, for a copy.
    pub fn duplicate_title(&self, title: &str) -> String {
        let titles: Vec<String> = self
            .presets
            .iter()
            .map(|preset| preset.title.clone())
            .collect();
        duplicate_title(title, &titles)
    }

    /// True when a preset with this title is already in the library.
    pub fn has_title(&self, title: &str) -> bool {
        self.presets
            .iter()
            .any(|preset| preset.title.eq_ignore_ascii_case(title))
    }
}

/// Reads every `.oeg` file in a folder. A broken file is skipped.
fn read_folder(folder: &Path, settings: &Settings) -> Vec<PresetInfo> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("oeg") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(mut document) = Document::parse_json(&text) else {
            continue;
        };
        let id = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("preset")
            .to_string();
        let modified = entry
            .metadata()
            .ok()
            .and_then(|meta| meta.modified().ok())
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|age| age.as_secs())
            .unwrap_or(0);
        found.push(PresetInfo {
            id: id.clone(),
            title: document.name.clone(),
            description: document.description.clone(),
            tags: document.tags.clone(),
            resolution: {
                let root = crate::mesh_root::root_for(Some(path.as_path()));
                crate::mesh_root::compile(&mut document, &root)
                    .map(|compiled| compiled.resolution)
                    .unwrap_or(128)
            },
            frames: document.timeline.frame_count(),
            builtin: false,
            path: Some(path),
            favourite: settings.is_favourite(&id),
            uses: settings.uses_of(&id),
            modified,
        });
    }
    found
}
