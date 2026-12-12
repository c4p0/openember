use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use openember_core::{Grid, Volume};
use openember_io::{density_front, write_rgba_png, write_sheet_png};

fn decode(path: &Path) -> (u32, u32, Vec<u8>) {
    let file = File::open(path).expect("open PNG");
    let decoder = png::Decoder::new(BufReader::new(file));
    let mut reader = decoder.read_info().expect("read PNG header");
    let mut buffer = vec![0; reader.output_buffer_size().expect("buffer size")];
    let info = reader.next_frame(&mut buffer).expect("decode PNG");
    assert_eq!(info.color_type, png::ColorType::Rgba);
    assert_eq!(info.bit_depth, png::BitDepth::Eight);
    buffer.truncate(info.buffer_size());
    (info.width, info.height, buffer)
}

#[test]
fn front_view_has_density_alpha_and_clear_background() {
    let grid = Grid {
        size: [16; 3],
        cell_size: 0.1,
    };
    let mut volume = Volume {
        density: vec![0.0; grid.cell_count()],
        temperature: vec![0.0; grid.cell_count()],
        velocity: vec![[0.0; 3]; grid.cell_count()],
    };
    for z in 2..5 {
        for y in 10..13 {
            for x in 2..5 {
                let index = (x + 16 * (y + 16 * z)) as usize;
                volume.density[index] = 2.0;
            }
        }
    }
    let rgba = density_front(&grid, &volume, 16, 16).expect("view");
    let at = |x: usize, y: usize| &rgba[(x + y * 16) * 4..(x + y * 16) * 4 + 4];
    // The blob sits at x=3 and y=11, which is pixel row 15 - 11 = 4.
    assert!(at(3, 4)[3] > 200, "blob alpha: {:?}", at(3, 4));
    assert_eq!(at(14, 2)[3], 0, "clear air is transparent");
    assert_eq!(at(14, 2), [0, 0, 0, 0]);
}

#[test]
fn rgba_png_keeps_the_alpha_channel() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/io-test/alpha.png");
    let rgba = vec![255, 128, 0, 128, 0, 0, 255, 0];
    write_rgba_png(&path, 2, 1, &rgba).expect("write");
    let (width, height, decoded) = decode(&path);
    assert_eq!((width, height), (2, 1));
    assert_eq!(decoded, rgba);
}

#[test]
fn sheet_puts_tiles_in_a_4x4_grid_on_a_dark_background() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/io-test/sheet.png");
    let red = [255, 0, 0, 255].repeat(4);
    let blue = [0, 0, 255, 255].repeat(4);
    write_sheet_png(&path, &[red, blue], 2, 2).expect("sheet");
    let (width, height, decoded) = decode(&path);
    assert_eq!((width, height), (8, 8));
    let at = |x: usize, y: usize| &decoded[(x + y * 8) * 4..(x + y * 8) * 4 + 4];
    assert_eq!(at(1, 1), [255, 0, 0, 255], "first tile");
    assert_eq!(at(3, 1), [0, 0, 255, 255], "second tile");
    assert_eq!(at(6, 6), [18, 18, 22, 255], "empty part of the sheet");
}
