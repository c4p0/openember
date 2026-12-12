//! A contact sheet: every thumbnail in one image, with its title under it.

use std::path::Path;

use crate::text::draw_text;

/// One image of `tiles` in a grid, each with its title under it.
///
/// `tiles` holds the title and the RGBA8 pixels of each still.
pub fn contact_sheet(
    tiles: &[(String, Vec<u8>)],
    tile_w: u32,
    tile_h: u32,
    columns: u32,
    path: &Path,
) -> Result<(), String> {
    let label = 26u32;
    let pad = 10u32;
    let columns = columns.max(1);
    let rows = (tiles.len() as u32).div_ceil(columns);
    let width = columns * (tile_w + pad) + pad;
    let height = rows * (tile_h + label + pad) + pad;
    let mut sheet = vec![0u8; width as usize * height as usize * 4];
    for pixel in sheet.as_chunks_mut::<4>().0 {
        pixel.copy_from_slice(&[16, 17, 20, 255]);
    }
    for (index, (title, rgba)) in tiles.iter().enumerate() {
        let column = index as u32 % columns;
        let row = index as u32 / columns;
        let x = pad + column * (tile_w + pad);
        let y = pad + row * (tile_h + label + pad);
        blit(&mut sheet, width, rgba, tile_w, tile_h, x, y);
        let scale = 2;
        let text_width = title.chars().count() as u32 * 6 * scale;
        let text_x = x + tile_w.saturating_sub(text_width) / 2;
        draw_text(&mut sheet, width, title, text_x, y + tile_h + 8, scale);
    }
    openember_io::write_rgba_png(path, width, height, &sheet).map_err(|error| error.to_string())
}

/// Copies one tile into the sheet.
fn blit(sheet: &mut [u8], sheet_w: u32, tile: &[u8], tile_w: u32, tile_h: u32, x: u32, y: u32) {
    for row in 0..tile_h {
        let src = (row * tile_w * 4) as usize;
        let dst = (((y + row) * sheet_w + x) * 4) as usize;
        let len = (tile_w * 4) as usize;
        if src + len <= tile.len() && dst + len <= sheet.len() {
            sheet[dst..dst + len].copy_from_slice(&tile[src..src + len]);
        }
    }
}
