//! Prints the range of an EXR written by `--export exr`.
//!
//! The beauty pass is saved in linear light with no tone map, so a flame leaves
//! values well above one. This prints the maximum and the mean of the colour
//! channels, and the count of samples above one, which a display-referred file
//! could never have.
//!
//! `cargo run --release -p openember-io --example exr_stats -- path/to/file.exr`

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = match std::env::args().nth(1) {
        Some(path) => std::path::PathBuf::from(path),
        None => {
            eprintln!("usage: exr_stats <file.exr>");
            return Ok(());
        }
    };
    let (width, height, values) = openember_io::export::exr::read_exr_rgba(&path)?;
    let mut max = f32::MIN;
    let mut sum = 0.0f64;
    let mut count = 0usize;
    let mut above = 0usize;
    for pixel in values.as_chunks::<4>().0 {
        for &value in &pixel[..3] {
            max = max.max(value);
            sum += f64::from(value);
            count += 1;
            if value > 1.0 {
                above += 1;
            }
        }
    }
    println!("{}", path.display());
    println!("size {width}x{height}");
    println!("max {max:.4}");
    println!("mean {:.4}", sum / count.max(1) as f64);
    println!("samples above 1.0: {above} of {count}");
    Ok(())
}
