//! Converts an `xwd` window dump to a PNG, for window captures on a headless
//! X server.

use std::fs::File;
use std::io::{BufWriter, Read};

fn be32(bytes: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

fn main() {
    let mut args = std::env::args().skip(1);
    let input = args.next().expect("usage: xwd_to_png in.xwd out.png");
    let output = args.next().expect("usage: xwd_to_png in.xwd out.png");
    let mut bytes = Vec::new();
    File::open(&input)
        .expect("open xwd")
        .read_to_end(&mut bytes)
        .expect("read xwd");

    let header = be32(&bytes, 0) as usize;
    let width = be32(&bytes, 16) as usize;
    let height = be32(&bytes, 20) as usize;
    let bits = be32(&bytes, 44) as usize;
    let bytes_per_line = be32(&bytes, 48) as usize;
    let colors = be32(&bytes, 76) as usize;
    let pixel_start = header + colors * 12;
    let bytes_per_pixel = bits.div_ceil(8);
    println!(
        "xwd {width}x{height}, {bits} bits, {bytes_per_line} bytes a row, {} bytes of pixels",
        bytes.len().saturating_sub(pixel_start)
    );

    let mut rgba = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        let row = pixel_start + y * bytes_per_line;
        for x in 0..width {
            let at = row + x * bytes_per_pixel;
            if at + 2 >= bytes.len() {
                rgba.extend_from_slice(&[0, 0, 0, 255]);
                continue;
            }
            // Little-endian 32-bit TrueColor stores B, G, R, X.
            rgba.extend_from_slice(&[bytes[at + 2], bytes[at + 1], bytes[at], 255]);
        }
    }

    let file = File::create(&output).expect("create png");
    let mut encoder = png::Encoder::new(BufWriter::new(file), width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("png header");
    writer.write_image_data(&rgba).expect("png data");
    println!("wrote {output}");
}
