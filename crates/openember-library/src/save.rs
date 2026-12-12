//! Saving the current scene as a preset, and naming a copy.

use std::path::{Path, PathBuf};

use openember_graph::document::Document;

/// A file name for a title: lower case, words joined by `_`.
pub fn slug(title: &str) -> String {
    let mut out = String::new();
    let mut last_was_sep = true;
    for ch in title.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_was_sep = false;
        } else if !last_was_sep {
            out.push('_');
            last_was_sep = true;
        }
    }
    let trimmed = out.trim_matches('_').to_string();
    if trimmed.is_empty() {
        "preset".to_string()
    } else {
        trimmed
    }
}

/// A copy title that no existing title uses: `Name copy`, then `Name copy 2`.
pub fn duplicate_title(title: &str, existing: &[String]) -> String {
    let taken = |candidate: &str| {
        existing
            .iter()
            .any(|entry| entry.eq_ignore_ascii_case(candidate))
    };
    let first = format!("{title} copy");
    if !taken(&first) {
        return first;
    }
    for index in 2..1000 {
        let candidate = format!("{title} copy {index}");
        if !taken(&candidate) {
            return candidate;
        }
    }
    format!("{title} copy {}", existing.len() + 1)
}

/// Writes a document into the preset folder as `<slug>.oeg`.
///
/// The title, the description and the tags go into the document, so the
/// library reads them back without a second file.
pub fn save_preset(
    folder: &Path,
    document: &Document,
    title: &str,
    description: &str,
    tags: &[String],
) -> Result<PathBuf, String> {
    let title = title.trim();
    if title.is_empty() {
        return Err("a preset needs a name".to_string());
    }
    std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
    let path = folder.join(format!("{}.oeg", slug(title)));
    if path.exists() {
        return Err(format!("a preset named {title} is already saved"));
    }
    let mut saved = document.clone();
    saved.name = title.to_string();
    saved.description = description.trim().to_string();
    saved.tags = tags.to_vec();
    let text = saved.to_json().map_err(|error| error.to_string())?;
    std::fs::write(&path, text).map_err(|error| error.to_string())?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slug_is_lower_case_words() {
        assert_eq!(slug("Fire Tornado"), "fire_tornado");
        assert_eq!(slug("  Two  Emitters! "), "two_emitters");
        assert_eq!(slug("***"), "preset");
    }

    #[test]
    fn a_duplicate_title_is_unique() {
        let existing = vec!["Candle".to_string(), "Candle copy".to_string()];
        assert_eq!(duplicate_title("Candle", &existing), "Candle copy 2");
        assert_eq!(duplicate_title("Candle", &[]), "Candle copy");
    }
}
