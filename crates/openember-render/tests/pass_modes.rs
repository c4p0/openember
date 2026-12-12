//! The isosurface and shaded passes against the beauty pass.

use openember_core::{Grid, Volume};
use openember_render::{LookSettings, Pass, RenderSettings, VolumeRenderer};

const SIZE: u32 = 16;

fn scene(gpu: &openember_gpu::HeadlessGpu, look: LookSettings, pass: Pass) -> Vec<u8> {
    let grid = Grid {
        size: [SIZE, SIZE, SIZE],
        cell_size: 0.1,
    };
    let cells = grid.cell_count();
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    let nx = SIZE as usize;
    for z in 0..nx {
        for y in 0..nx {
            for x in 0..nx {
                let index = (z * nx + y) * nx + x;
                let in_column = (5..11).contains(&x) && (5..11).contains(&z) && y >= 3;
                if in_column {
                    volume.density[index] = 0.5 + y as f32 * 0.05;
                    volume.temperature[index] = 3.5 - y as f32 * 0.1;
                }
            }
        }
    }
    let settings = RenderSettings {
        exposure: 0.0,
        white_point: 8.0,
        bloom: 0.0,
        bloom_threshold: 1.0,
        smoke_sigma: 5.0,
        emission: 1.0,
        fire_threshold: 1.0,
        zoom: 1.0,
        detail: 0.5,
        solid: 0,
    };
    let mut renderer =
        VolumeRenderer::new(&gpu.device, &gpu.queue, wgpu::TextureFormat::Rgba8UnormSrgb)
            .expect("renderer");
    renderer.set_look(look);
    renderer.set_pass(pass);
    renderer
        .set_volume(&gpu.device, &gpu.queue, grid, &volume)
        .expect("volume");
    openember_render::render_to_buffer(&gpu.device, &gpu.queue, &mut renderer, 64, 64, &settings, 1)
        .expect("pixels")
}

fn differing(left: &[u8], right: &[u8]) -> usize {
    let left = left.as_chunks::<4>().0;
    let right = right.as_chunks::<4>().0;
    left.iter().zip(right).filter(|(a, b)| a != b).count()
}

#[test]
fn the_isosurface_differs_from_beauty_at_the_same_frame() {
    let gpu = match openember_gpu::headless() {
        Ok(gpu) => gpu,
        Err(error) => {
            println!("SKIP: no GPU adapter: {error}");
            return;
        }
    };
    let beauty = scene(&gpu, LookSettings::fire(), Pass::Beauty);
    let surface = scene(&gpu, LookSettings::fire(), Pass::Isosurface);
    let changed = differing(&beauty, &surface);
    assert!(
        changed > 512,
        "isosurface should repaint most of the plume, changed {changed} of 4096"
    );
    // The frame stays opaque: the shell sits on the look background.
    let opaque = surface
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|pixel| pixel[3] == 255)
        .count();
    assert_eq!(opaque, 4096, "isosurface is an opaque look pass");
}

#[test]
fn the_isosurface_moves_with_its_threshold() {
    let gpu = match openember_gpu::headless() {
        Ok(gpu) => gpu,
        Err(error) => {
            println!("SKIP: no GPU adapter: {error}");
            return;
        }
    };
    let mut low = LookSettings::fire();
    low.iso_threshold = 0.45;
    let mut high = LookSettings::fire();
    high.iso_threshold = 1.10;
    let thin = scene(&gpu, low, Pass::Isosurface);
    let thick = scene(&gpu, high, Pass::Isosurface);
    assert!(
        differing(&thin, &thick) > 256,
        "a higher threshold finds a smaller shell"
    );
}

#[test]
fn the_shaded_pass_changes_the_volume() {
    let gpu = match openember_gpu::headless() {
        Ok(gpu) => gpu,
        Err(error) => {
            println!("SKIP: no GPU adapter: {error}");
            return;
        }
    };
    let mut look = LookSettings::fire();
    look.ramp = openember_render::smoke_ramp();
    let beauty = scene(&gpu, look, Pass::Beauty);
    let shaded = scene(&gpu, look, Pass::Shaded);
    let differ = differing(&beauty, &shaded);
    assert!(
        differ > 512,
        "shaded trades glow for shape, so it differs from beauty: {differ}"
    );
}
