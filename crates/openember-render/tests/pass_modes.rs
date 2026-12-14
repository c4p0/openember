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
                // A short, hot column: the heat curve needs a temperature
                // well above the fire threshold before the shell turns to fire.
                let in_column = (4..12).contains(&x) && (4..12).contains(&z) && (2..9).contains(&y);
                if in_column {
                    // Lumpy on purpose: a smooth column has no folds, and the
                    // fold shading follows the density gradient.
                    let lump = 1.0 + 0.45 * (x as f32 * 1.7).sin() * (z as f32 * 1.3).cos();
                    volume.density[index] = (0.45 + y as f32 * 0.06) * lump;
                    // Cool at the base, hot at the tips, so the ramp shades the
                    // body from orange through yellow instead of one flat sheet.
                    volume.temperature[index] = (2.0 + (y as f32 - 2.0) * 1.4) * lump;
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

/// The same column, with a dense slab hanging above it so the key light is
/// blocked: the self-shadow march must darken the shell under the slab.
fn scene_with_overhang(gpu: &openember_gpu::HeadlessGpu, look: LookSettings) -> Vec<u8> {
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
                // A short, hot column: the heat curve needs a temperature
                // well above the fire threshold before the shell turns to fire.
                let in_column = (6..10).contains(&x) && (6..10).contains(&z) && (3..8).contains(&y);
                if in_column {
                    // Lumpy on purpose: a smooth column has no folds, and the
                    // fold shading follows the density gradient.
                    let lump = 1.0 + 0.45 * (x as f32 * 1.7).sin() * (z as f32 * 1.3).cos();
                    volume.density[index] = (0.45 + y as f32 * 0.06) * lump;
                    // Cool at the base, hot at the tips, so the ramp shades the
                    // body from orange through yellow instead of one flat sheet.
                    volume.temperature[index] = (2.0 + (y as f32 - 2.0) * 1.4) * lump;
                }
                // A slab just above the column, toward the key light.
                if (4..12).contains(&x) && (4..12).contains(&z) && (12..14).contains(&y) {
                    volume.density[index] = 1.4;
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
    renderer.set_pass(Pass::Isosurface);
    renderer
        .set_volume(&gpu.device, &gpu.queue, grid, &volume)
        .expect("volume");
    openember_render::render_to_buffer(&gpu.device, &gpu.queue, &mut renderer, 64, 64, &settings, 1)
        .expect("pixels")
}

/// Mean luminance of the lower half of a frame, where the column sits.
fn lower_luminance(pixels: &[u8]) -> f32 {
    let rows = pixels.as_chunks::<4>().0;
    let half = rows.len() / 2;
    let sum: f32 = rows[half..]
        .iter()
        .map(|p| 0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32)
        .sum();
    sum / (rows.len() - half) as f32
}

fn differing(left: &[u8], right: &[u8]) -> usize {
    let left = left.as_chunks::<4>().0;
    let right = right.as_chunks::<4>().0;
    left.iter().zip(right).filter(|(a, b)| a != b).count()
}

#[test]
fn the_isosurface_differs_from_beauty_at_the_same_frame() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    openember_gpu::test_support::ensure_adapter();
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
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    openember_gpu::test_support::ensure_adapter();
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
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    openember_gpu::test_support::ensure_adapter();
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

#[test]
fn self_shadowing_darkens_the_hidden_side() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    openember_gpu::test_support::ensure_adapter();
    let gpu = match openember_gpu::headless() {
        Ok(gpu) => gpu,
        Err(error) => {
            println!("SKIP: no GPU adapter: {error}");
            return;
        }
    };
    let open = scene(&gpu, LookSettings::fire(), Pass::Isosurface);
    let blocked = scene_with_overhang(&gpu, LookSettings::fire());
    let lit = lower_luminance(&open);
    let shadowed = lower_luminance(&blocked);
    assert!(
        shadowed < lit * 0.92,
        "the slab above the column must darken it: {lit:.1} -> {shadowed:.1}"
    );
}

/// The flame body must keep a warm hue and show shading inside it: a flat
/// orange sheet would have almost no luminance spread and no dark folds.
#[test]
fn the_flame_body_is_shaded_and_stays_warm() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    openember_gpu::test_support::ensure_adapter();
    let gpu = match openember_gpu::headless() {
        Ok(gpu) => gpu,
        Err(error) => {
            println!("SKIP: no GPU adapter: {error}");
            return;
        }
    };
    let pixels = scene(&gpu, LookSettings::fire(), Pass::Isosurface);
    let mut warm = 0usize;
    let mut sum = 0.0f64;
    let mut squares = 0.0f64;
    let mut red = 0.0f64;
    let mut blue = 0.0f64;
    for pixel in pixels.as_chunks::<4>().0 {
        let (r, g, b) = (pixel[0] as f64, pixel[1] as f64, pixel[2] as f64);
        if r > 70.0 && r > b * 1.5 {
            let luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            warm += 1;
            sum += luminance;
            squares += luminance * luminance;
            red += r;
            blue += b;
        }
    }
    assert!(warm > 200, "the test scene must show a flame, got {warm}");
    let mean = sum / warm as f64;
    let deviation = (squares / warm as f64 - mean * mean).max(0.0).sqrt();
    assert!(
        deviation > 6.0,
        "the flame body must be shaded, luminance spread {deviation:.2}"
    );
    assert!(
        red > blue * 2.0,
        "the flame must stay warm, red {:.0} against blue {:.0}",
        red / warm as f64,
        blue / warm as f64
    );
}
