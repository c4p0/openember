//! Renders every library preset and tiles the stills into one image.
//!
//! `cargo run --release -p openember-library --example contact_sheet`

use std::path::Path;

use openember_graph::presets;
use openember_library::render_thumbnail;
use openember_library::sheet::contact_sheet;

fn main() -> Result<(), String> {
    let out = Path::new("assets/library/preview.png");
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    // `SHEET_ONLY=a,b` renders a few presets into a small sheet, for tuning.
    let only: Vec<String> = std::env::var("SHEET_ONLY")
        .map(|list| {
            list.split(',')
                .map(|name| name.trim().to_string())
                .collect()
        })
        .unwrap_or_default();
    let mut tiles = Vec::new();
    for meta in presets::catalogue() {
        if !only.is_empty() && !only.iter().any(|name| name == meta.name) {
            continue;
        }
        let document = presets::graph_preset(meta.name)
            .ok_or_else(|| format!("no document for {}", meta.name))?;
        let rgba = render_thumbnail(&document, 320)?;
        println!("{}: {} bytes", meta.title, rgba.len());
        tiles.push((meta.title.to_string(), rgba));
    }
    let out = if only.is_empty() {
        out.to_path_buf()
    } else {
        Path::new("assets/library/tune.png").to_path_buf()
    };
    let columns = if only.is_empty() { 6 } else { 3 };
    contact_sheet(&tiles, 320, 180, columns, &out)?;
    println!("wrote {} with {} tiles", out.display(), tiles.len());
    Ok(())
}
